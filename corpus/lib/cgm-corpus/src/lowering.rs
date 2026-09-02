//! CGM-owned primitive lowering into provider-neutral vector paths.
//!
//! This module is intentionally narrow. It lowers only source forms whose
//! topology and coordinate meaning are already demonstrated by the selected
//! corpus. CGM attributes and provenance remain attached to the adapter record;
//! `VectorPath` itself stays free of CGM concepts.

use std::f64::consts::TAU;

use ui_tools::{VectorContour, VectorPath};

use crate::{
    CgmArcClosure, CgmError, CgmInteriorStyle, CgmPicture, CgmPictureControlState,
    CgmPresentationState, CgmPrimitive, CgmPrimitiveKind, CgmRealVdcExtent, CgmRealVdcPoint,
    CgmResult, CgmVdcExtent,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CgmPrimitiveTopology {
    Open,
    Closed,
}

/// Whether a CGM source primitive carries fill intent after source-state
/// interpretation.
///
/// This is deliberately not a renderer paint. In particular, direct and
/// indexed CGM colours remain source bytes in [`CgmPresentationState`] until
/// the corpus establishes colour extent, palette, and default policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CgmFillIntent {
    NotApplicable,
    SourceSolid,
    SourceOther,
    Unspecified,
}

/// The edge intent for a closed CGM primitive.
///
/// An explicit source visibility value is meaningful even before edge width
/// and colour can be converted into provider-neutral stroke parameters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CgmEdgeIntent {
    NotApplicable,
    SourceVisible,
    SourceHidden,
    Unspecified,
}

/// Whether an open CGM primitive carries line-stroke intent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CgmStrokeIntent {
    NotApplicable,
    SourceDefined,
    Unspecified,
}

/// Source-format presentation intent attached to a provider-neutral path.
///
/// The path remains free of CGM concepts. This adjacent adapter record makes
/// fill, edge, and open-line decisions inspectable without asking a renderer
/// to infer them from raw CGM attributes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CgmPrimitivePresentation {
    pub fill: CgmFillIntent,
    pub edge: CgmEdgeIntent,
    pub stroke: CgmStrokeIntent,
}

const CURVE_FLATTENING_SEGMENTS: usize = 32;

/// A provider-neutral path with the CGM-only evidence that produced it.
#[derive(Clone, Debug, PartialEq)]
pub struct CgmVectorPrimitive {
    pub source_element: usize,
    pub source_offset: usize,
    pub attribute_count: usize,
    pub state: CgmPresentationState,
    pub controls: CgmPictureControlState,
    pub topology: CgmPrimitiveTopology,
    pub presentation: CgmPrimitivePresentation,
    pub path: VectorPath,
}

/// Lowers every currently admitted primitive in a single picture.
pub fn lower_picture_primitives(picture: &CgmPicture) -> CgmResult<Vec<CgmVectorPrimitive>> {
    if let Some(extent) = picture.descriptor.vdc_extent {
        return picture
            .primitives
            .iter()
            // Marker records remain visible in the source inspection but have no
            // admitted provider-neutral realization. They must not prevent the
            // independent path records in the same picture from lowering.
            .filter(|primitive| !matches!(&primitive.kind, CgmPrimitiveKind::Polymarker { .. }))
            .map(|primitive| lower_primitive(primitive, extent))
            .collect();
    }
    if let Some(extent) = &picture.descriptor.real_vdc_extent {
        return picture
            .primitives
            .iter()
            .map(|primitive| lower_real_primitive(primitive, extent))
            .collect();
    }
    Err(CgmError::MissingVdcExtent {
        picture: picture.name.clone(),
    })
}

/// Lowers one CGM primitive through the currently admitted geometry profile.
pub fn lower_primitive(
    primitive: &CgmPrimitive,
    extent: CgmVdcExtent,
) -> CgmResult<CgmVectorPrimitive> {
    if let CgmPrimitiveKind::DisjointPolyline { segments } = &primitive.kind {
        let contours = segments
            .iter()
            .map(|segment| {
                Ok(VectorContour::new(
                    normalize_points(segment, extent, primitive.source_offset)?,
                    false,
                ))
            })
            .collect::<CgmResult<Vec<_>>>()?;
        let topology = CgmPrimitiveTopology::Open;
        return Ok(CgmVectorPrimitive {
            source_element: primitive.source_element,
            source_offset: primitive.source_offset,
            attribute_count: primitive.attribute_count,
            state: primitive.state.clone(),
            controls: primitive.controls.clone(),
            topology,
            presentation: presentation_intent(&primitive.state, topology),
            path: VectorPath::new(contours),
        });
    }
    if let CgmPrimitiveKind::PolyBezier { continuity, points } = &primitive.kind {
        let normalized = normalize_points(points, extent, primitive.source_offset)?;
        return lower_normalized_polybezier(primitive, *continuity, &normalized);
    }

    let (points, closed, topology) = match &primitive.kind {
        CgmPrimitiveKind::DisjointPolyline { .. } => {
            unreachable!("disjoint polylines return through the multi-contour lowering path")
        }
        CgmPrimitiveKind::Polymarker { .. } => {
            return Err(CgmError::UnsupportedPrimitiveLowering {
                offset: primitive.source_offset,
                kind: "polymarker symbol realization",
            })
        }
        CgmPrimitiveKind::Polyline { points } => (
            normalize_points(points, extent, primitive.source_offset)?,
            false,
            CgmPrimitiveTopology::Open,
        ),
        CgmPrimitiveKind::RealPolyline { .. }
        | CgmPrimitiveKind::RealPolygon { .. }
        | CgmPrimitiveKind::RealRectangle { .. }
        | CgmPrimitiveKind::RealCircle { .. }
        | CgmPrimitiveKind::RealEllipse { .. }
        | CgmPrimitiveKind::RealCircularArc { .. }
        | CgmPrimitiveKind::RealEllipticalArc { .. }
        | CgmPrimitiveKind::RealPolyBezier { .. } => {
            return Err(CgmError::UnsupportedPrimitiveLowering {
                offset: primitive.source_offset,
                kind: "real VDC primitive requires a real VDC extent",
            })
        }
        CgmPrimitiveKind::Polygon { points } => (
            normalize_points(points, extent, primitive.source_offset)?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::PolygonSet { .. } => {
            return Err(CgmError::UnsupportedPrimitiveLowering {
                offset: primitive.source_offset,
                kind: "polygon-set point/flag topology",
            })
        }
        CgmPrimitiveKind::PolyBezier { .. } => {
            return Err(CgmError::UnsupportedPrimitiveLowering {
                offset: primitive.source_offset,
                kind: "polybezier continuity and cubic topology",
            })
        }
        CgmPrimitiveKind::Rectangle { first, second } => (
            normalize_points(
                &[
                    *first,
                    [second[0], first[1]],
                    *second,
                    [first[0], second[1]],
                ],
                extent,
                primitive.source_offset,
            )?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::Circle { center, radius } => (
            normalize_circle(*center, *radius, extent, primitive.source_offset)?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::Ellipse {
            center,
            first_axis,
            second_axis,
        } => (
            normalize_ellipse(
                *center,
                *first_axis,
                *second_axis,
                extent,
                primitive.source_offset,
            )?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::CircularArc {
            center,
            start_vector,
            end_vector,
            radius,
        } => (
            normalize_circular_arc(
                *center,
                *start_vector,
                *end_vector,
                *radius,
                extent,
                primitive.source_offset,
            )?,
            false,
            CgmPrimitiveTopology::Open,
        ),
        CgmPrimitiveKind::CircularArcClose {
            center,
            start_vector,
            end_vector,
            radius,
            closure,
        } => (
            normalize_closed_circular_arc(
                *center,
                *start_vector,
                *end_vector,
                *radius,
                *closure,
                extent,
                primitive.source_offset,
            )?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::CircularArcThreePoint {
            start,
            intermediate,
            end,
        } => (
            normalize_circular_arc_three_point(
                [*start, *intermediate, *end],
                extent,
                primitive.source_offset,
            )?,
            false,
            CgmPrimitiveTopology::Open,
        ),
        CgmPrimitiveKind::CircularArcThreePointClose {
            start,
            intermediate,
            end,
            closure,
        } => (
            normalize_closed_circular_arc_three_point(
                [*start, *intermediate, *end],
                *closure,
                extent,
                primitive.source_offset,
            )?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::EllipticalArc {
            center,
            first_axis,
            second_axis,
            start_vector,
            end_vector,
        } => (
            normalize_elliptical_arc(
                *center,
                *first_axis,
                *second_axis,
                *start_vector,
                *end_vector,
                extent,
                primitive.source_offset,
            )?,
            false,
            CgmPrimitiveTopology::Open,
        ),
        CgmPrimitiveKind::EllipticalArcClose {
            center,
            first_axis,
            second_axis,
            start_vector,
            end_vector,
            closure,
        } => (
            normalize_closed_elliptical_arc(
                *center,
                [*first_axis, *second_axis],
                *start_vector,
                *end_vector,
                *closure,
                extent,
                primitive.source_offset,
            )?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
    };

    Ok(CgmVectorPrimitive {
        source_element: primitive.source_element,
        source_offset: primitive.source_offset,
        attribute_count: primitive.attribute_count,
        state: primitive.state.clone(),
        controls: primitive.controls.clone(),
        topology,
        presentation: presentation_intent(&primitive.state, topology),
        path: VectorPath::new(vec![VectorContour::new(points, closed)]),
    })
}

fn lower_real_primitive(
    primitive: &CgmPrimitive,
    extent: &CgmRealVdcExtent,
) -> CgmResult<CgmVectorPrimitive> {
    if let CgmPrimitiveKind::RealPolyBezier { continuity, points } = &primitive.kind {
        let normalized = normalize_real_points(points, extent, primitive.source_offset)?;
        return lower_normalized_polybezier(primitive, *continuity, &normalized);
    }
    let (points, closed, topology) = match &primitive.kind {
        CgmPrimitiveKind::RealPolyline { points } => (
            normalize_real_points(points, extent, primitive.source_offset)?,
            false,
            CgmPrimitiveTopology::Open,
        ),
        CgmPrimitiveKind::RealPolygon { points } => (
            normalize_real_points(points, extent, primitive.source_offset)?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::RealRectangle { first, second } => {
            let corners = [
                first.clone(),
                [second[0].clone(), first[1].clone()],
                second.clone(),
                [first[0].clone(), second[1].clone()],
            ];
            (
                normalize_real_points(&corners, extent, primitive.source_offset)?,
                true,
                CgmPrimitiveTopology::Closed,
            )
        }
        CgmPrimitiveKind::RealCircle { center, radius } => (
            normalize_real_circle(center, radius.value(), extent, primitive.source_offset)?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::RealEllipse {
            center,
            first_axis,
            second_axis,
        } => (
            normalize_real_ellipse(
                center,
                first_axis,
                second_axis,
                extent,
                primitive.source_offset,
            )?,
            true,
            CgmPrimitiveTopology::Closed,
        ),
        CgmPrimitiveKind::RealCircularArc {
            center,
            start_vector,
            end_vector,
            radius,
        } => (
            normalize_real_circular_arc(
                center,
                start_vector,
                end_vector,
                radius.value(),
                extent,
                primitive.source_offset,
            )?,
            false,
            CgmPrimitiveTopology::Open,
        ),
        CgmPrimitiveKind::RealEllipticalArc {
            center,
            first_axis,
            second_axis,
            start_vector,
            end_vector,
        } => (
            normalize_real_elliptical_arc(
                center,
                first_axis,
                second_axis,
                start_vector,
                end_vector,
                extent,
                primitive.source_offset,
            )?,
            false,
            CgmPrimitiveTopology::Open,
        ),
        CgmPrimitiveKind::RealPolyBezier { .. } => unreachable!("polybezier returns above"),
        _ => {
            return Err(CgmError::UnsupportedPrimitiveLowering {
                offset: primitive.source_offset,
                kind: "integer VDC primitive cannot use a real VDC extent",
            })
        }
    };
    Ok(CgmVectorPrimitive {
        source_element: primitive.source_element,
        source_offset: primitive.source_offset,
        attribute_count: primitive.attribute_count,
        state: primitive.state.clone(),
        controls: primitive.controls.clone(),
        topology,
        presentation: presentation_intent(&primitive.state, topology),
        path: VectorPath::new(vec![VectorContour::new(points, closed)]),
    })
}

fn lower_normalized_polybezier(
    primitive: &CgmPrimitive,
    continuity: u16,
    points: &[[f32; 2]],
) -> CgmResult<CgmVectorPrimitive> {
    let contours = match continuity {
        1 => points
            .chunks_exact(4)
            .map(|segment| VectorContour::new(flatten_cubic(segment), false))
            .collect(),
        2 => {
            let mut flattened = Vec::new();
            for (index, segment) in points.windows(4).step_by(3).enumerate() {
                let samples = flatten_cubic(segment);
                flattened.extend(samples.into_iter().skip(usize::from(index > 0)));
            }
            vec![VectorContour::new(flattened, false)]
        }
        _ => {
            return Err(CgmError::UnsupportedPrimitiveLowering {
                offset: primitive.source_offset,
                kind: "polybezier continuity outside 1 (discontinuous) or 2 (continuous)",
            })
        }
    };
    let topology = CgmPrimitiveTopology::Open;
    Ok(CgmVectorPrimitive {
        source_element: primitive.source_element,
        source_offset: primitive.source_offset,
        attribute_count: primitive.attribute_count,
        state: primitive.state.clone(),
        controls: primitive.controls.clone(),
        topology,
        presentation: presentation_intent(&primitive.state, topology),
        path: VectorPath::new(contours),
    })
}

fn flatten_cubic(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    debug_assert_eq!(points.len(), 4);
    (0..=CURVE_FLATTENING_SEGMENTS)
        .map(|step| {
            let t = step as f64 / CURVE_FLATTENING_SEGMENTS as f64;
            let one_minus_t = 1.0 - t;
            let weights = [
                one_minus_t.powi(3),
                3.0 * one_minus_t.powi(2) * t,
                3.0 * one_minus_t * t.powi(2),
                t.powi(3),
            ];
            [
                points
                    .iter()
                    .zip(weights)
                    .map(|(point, weight)| f64::from(point[0]) * weight)
                    .sum::<f64>() as f32,
                points
                    .iter()
                    .zip(weights)
                    .map(|(point, weight)| f64::from(point[1]) * weight)
                    .sum::<f64>() as f32,
            ]
        })
        .collect()
}

fn real_point(point: &CgmRealVdcPoint) -> [f64; 2] {
    [point[0].value(), point[1].value()]
}

fn normalize_real_circle(
    center: &CgmRealVdcPoint,
    radius: f64,
    extent: &CgmRealVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    if radius <= 0.0 || !radius.is_finite() {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "real circle radius must be finite and positive before flattening".to_owned(),
        });
    }
    let center = real_point(center);
    (0..CURVE_FLATTENING_SEGMENTS)
        .map(|step| {
            let angle = step as f64 * TAU / CURVE_FLATTENING_SEGMENTS as f64;
            normalize_real_source_point(
                [
                    center[0] + radius * angle.cos(),
                    center[1] + radius * angle.sin(),
                ],
                extent,
                source_offset,
            )
        })
        .collect()
}

fn normalize_real_ellipse(
    center: &CgmRealVdcPoint,
    first_axis: &CgmRealVdcPoint,
    second_axis: &CgmRealVdcPoint,
    extent: &CgmRealVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let center = real_point(center);
    let first_endpoint = real_point(first_axis);
    let second_endpoint = real_point(second_axis);
    let first = [first_endpoint[0] - center[0], first_endpoint[1] - center[1]];
    let second = [
        second_endpoint[0] - center[0],
        second_endpoint[1] - center[1],
    ];
    if first == [0.0, 0.0] || second == [0.0, 0.0] {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "real ellipse conjugate diameters must not collapse at the center".to_owned(),
        });
    }
    (0..CURVE_FLATTENING_SEGMENTS)
        .map(|step| {
            let angle = step as f64 * TAU / CURVE_FLATTENING_SEGMENTS as f64;
            normalize_real_source_point(
                [
                    center[0] + first[0] * angle.cos() + second[0] * angle.sin(),
                    center[1] + first[1] * angle.cos() + second[1] * angle.sin(),
                ],
                extent,
                source_offset,
            )
        })
        .collect()
}

fn normalize_real_circular_arc(
    center: &CgmRealVdcPoint,
    start: &CgmRealVdcPoint,
    end: &CgmRealVdcPoint,
    radius: f64,
    extent: &CgmRealVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    if radius <= 0.0 || !radius.is_finite() {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "real circular arc radius must be finite and positive before flattening"
                .to_owned(),
        });
    }
    let center = real_point(center);
    let start_angle = real_vector_angle(real_point(start), source_offset, "real arc start vector")?;
    let end_angle = real_vector_angle(real_point(end), source_offset, "real arc end vector")?;
    let sweep = counter_clockwise_sweep(start_angle, end_angle);
    normalize_real_arc_samples(extent, source_offset, |fraction| {
        let angle = start_angle + sweep * fraction;
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ]
    })
}

fn normalize_real_elliptical_arc(
    center: &CgmRealVdcPoint,
    first_axis: &CgmRealVdcPoint,
    second_axis: &CgmRealVdcPoint,
    start: &CgmRealVdcPoint,
    end: &CgmRealVdcPoint,
    extent: &CgmRealVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let center = real_point(center);
    let first_endpoint = real_point(first_axis);
    let second_endpoint = real_point(second_axis);
    let first = [first_endpoint[0] - center[0], first_endpoint[1] - center[1]];
    let second = [
        second_endpoint[0] - center[0],
        second_endpoint[1] - center[1],
    ];
    let start_coefficients =
        solve_conjugate_coefficients(first, second, real_point(start), source_offset)?;
    let end_coefficients =
        solve_conjugate_coefficients(first, second, real_point(end), source_offset)?;
    let start_angle = start_coefficients[1].atan2(start_coefficients[0]);
    let end_angle = end_coefficients[1].atan2(end_coefficients[0]);
    let sweep = counter_clockwise_sweep(start_angle, end_angle);
    normalize_real_arc_samples(extent, source_offset, |fraction| {
        let angle = start_angle + sweep * fraction;
        [
            center[0] + first[0] * angle.cos() + second[0] * angle.sin(),
            center[1] + first[1] * angle.cos() + second[1] * angle.sin(),
        ]
    })
}

fn real_vector_angle(vector: [f64; 2], source_offset: usize, name: &str) -> CgmResult<f64> {
    if vector == [0.0, 0.0] || !vector.iter().all(|value| value.is_finite()) {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: format!("{name} must be finite and nonzero"),
        });
    }
    Ok(vector[1].atan2(vector[0]))
}

fn normalize_real_arc_samples(
    extent: &CgmRealVdcExtent,
    source_offset: usize,
    sample: impl Fn(f64) -> [f64; 2],
) -> CgmResult<Vec<[f32; 2]>> {
    (0..=CURVE_FLATTENING_SEGMENTS)
        .map(|step| {
            normalize_real_source_point(
                sample(step as f64 / CURVE_FLATTENING_SEGMENTS as f64),
                extent,
                source_offset,
            )
        })
        .collect()
}

fn normalize_real_source_point(
    point: [f64; 2],
    extent: &CgmRealVdcExtent,
    source_offset: usize,
) -> CgmResult<[f32; 2]> {
    let first = [extent.first[0].value(), extent.first[1].value()];
    let delta = [
        extent.second[0].value() - first[0],
        extent.second[1].value() - first[1],
    ];
    if delta[0] == 0.0 || delta[1] == 0.0 || !delta.iter().all(|value| value.is_finite()) {
        return Err(CgmError::InvalidVdcExtent {
            offset: source_offset,
            reason: "cannot normalize against a degenerate real VDC extent".to_owned(),
        });
    }
    let normalized = [
        ((point[0] - first[0]) / delta[0]) as f32,
        ((point[1] - first[1]) / delta[1]) as f32,
    ];
    if point.iter().all(|value| value.is_finite())
        && normalized.iter().all(|value| value.is_finite())
    {
        Ok(normalized)
    } else {
        Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "real curve normalization produced non-finite coordinates".to_owned(),
        })
    }
}

fn presentation_intent(
    state: &CgmPresentationState,
    topology: CgmPrimitiveTopology,
) -> CgmPrimitivePresentation {
    match topology {
        CgmPrimitiveTopology::Open => CgmPrimitivePresentation {
            fill: CgmFillIntent::NotApplicable,
            edge: CgmEdgeIntent::NotApplicable,
            stroke: if state.line_type.is_some()
                || state.line_width.is_some()
                || state.line_color.is_some()
                || state.line_cap.is_some()
                || state.line_join.is_some()
            {
                CgmStrokeIntent::SourceDefined
            } else {
                CgmStrokeIntent::Unspecified
            },
        },
        CgmPrimitiveTopology::Closed => CgmPrimitivePresentation {
            fill: match state.interior_style {
                Some(CgmInteriorStyle::Solid) => CgmFillIntent::SourceSolid,
                Some(CgmInteriorStyle::Other(_)) => CgmFillIntent::SourceOther,
                None if state.fill_color.is_some() => CgmFillIntent::SourceOther,
                None => CgmFillIntent::Unspecified,
            },
            edge: match state.edge_visible {
                Some(true) => CgmEdgeIntent::SourceVisible,
                Some(false) => CgmEdgeIntent::SourceHidden,
                None => CgmEdgeIntent::Unspecified,
            },
            stroke: CgmStrokeIntent::NotApplicable,
        },
    }
}

/// Flattens a CGM circle in source VDC space before normalizing each sample.
///
/// This preserves a potentially non-square source extent: an admitted circle
/// can become an ellipse in normalized presentation coordinates, which is a
/// coordinate mapping outcome rather than an implicit renderer correction.
fn normalize_circle(
    center: [i32; 2],
    radius: i32,
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    if radius <= 0 {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "circle radius must be positive before flattening".to_owned(),
        });
    }
    (0..CURVE_FLATTENING_SEGMENTS)
        .map(|step| {
            let angle = step as f64 * TAU / CURVE_FLATTENING_SEGMENTS as f64;
            normalize_source_point(
                [
                    f64::from(center[0]) + f64::from(radius) * angle.cos(),
                    f64::from(center[1]) + f64::from(radius) * angle.sin(),
                ],
                extent,
                source_offset,
            )
        })
        .collect()
}

/// Flattens a CGM ellipse using its two source conjugate-diameter endpoints.
///
/// CGM stores the endpoints rather than pre-subtracted axis vectors. The
/// source-space vectors are therefore `first_axis - center` and
/// `second_axis - center`; samples are normalized only after this source
/// semantic is resolved.
fn normalize_ellipse(
    center: [i32; 2],
    first_axis: [i32; 2],
    second_axis: [i32; 2],
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let first = source_vector(first_axis, center);
    let second = source_vector(second_axis, center);
    if first == [0.0, 0.0] || second == [0.0, 0.0] {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "ellipse conjugate diameters must not collapse at the center".to_owned(),
        });
    }
    (0..CURVE_FLATTENING_SEGMENTS)
        .map(|step| {
            let angle = step as f64 * TAU / CURVE_FLATTENING_SEGMENTS as f64;
            normalize_source_point(
                [
                    f64::from(center[0]) + first[0] * angle.cos() + second[0] * angle.sin(),
                    f64::from(center[1]) + first[1] * angle.cos() + second[1] * angle.sin(),
                ],
                extent,
                source_offset,
            )
        })
        .collect()
}

/// Flattens an admitted open CGM circular arc. The input vectors are source
/// VDC offsets from `center`; CGM's circular-arc primitive sweeps
/// counter-clockwise from start to end.
fn normalize_circular_arc(
    center: [i32; 2],
    start: [i32; 2],
    end: [i32; 2],
    radius: i32,
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    if radius <= 0 {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "circular arc radius must be positive before flattening".to_owned(),
        });
    }
    let start_angle = vector_angle(start, source_offset, "circular arc start vector")?;
    let end_angle = vector_angle(end, source_offset, "circular arc end vector")?;
    let sweep = counter_clockwise_sweep(start_angle, end_angle);

    normalize_arc_samples(extent, source_offset, |fraction| {
        let angle = start_angle + sweep * fraction;
        [
            f64::from(center[0]) + f64::from(radius) * angle.cos(),
            f64::from(center[1]) + f64::from(radius) * angle.sin(),
        ]
    })
}

/// Flattens one CGM CIRCULAR ARC 3 POINT primitive. The intermediate source
/// point chooses the clockwise or counter-clockwise start-to-end sweep.
fn normalize_circular_arc_three_point(
    points: [[i32; 2]; 3],
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let (center, radius, start_angle, sweep) =
        circular_three_point_arc_parameters(points, source_offset)?;
    normalize_arc_samples(extent, source_offset, |fraction| {
        let angle = start_angle + sweep * fraction;
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ]
    })
}

fn circular_three_point_arc_parameters(
    points: [[i32; 2]; 3],
    source_offset: usize,
) -> CgmResult<([f64; 2], f64, f64, f64)> {
    let [start, intermediate, end] = points;
    let [x1, y1] = [f64::from(start[0]), f64::from(start[1])];
    let [x2, y2] = [f64::from(intermediate[0]), f64::from(intermediate[1])];
    let [x3, y3] = [f64::from(end[0]), f64::from(end[1])];
    let denominator = 2.0 * (x1 * (y2 - y3) + x2 * (y3 - y1) + x3 * (y1 - y2));
    if denominator.abs() <= f64::EPSILON {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "circular three-point arc points must not be collinear".to_owned(),
        });
    }
    let start_squared = x1 * x1 + y1 * y1;
    let intermediate_squared = x2 * x2 + y2 * y2;
    let end_squared = x3 * x3 + y3 * y3;
    let center = [
        (start_squared * (y2 - y3) + intermediate_squared * (y3 - y1) + end_squared * (y1 - y2))
            / denominator,
        (start_squared * (x3 - x2) + intermediate_squared * (x1 - x3) + end_squared * (x2 - x1))
            / denominator,
    ];
    let start_angle = (y1 - center[1]).atan2(x1 - center[0]);
    let intermediate_angle = (y2 - center[1]).atan2(x2 - center[0]);
    let end_angle = (y3 - center[1]).atan2(x3 - center[0]);
    let ccw_sweep = counter_clockwise_sweep(start_angle, end_angle);
    let ccw_to_intermediate = counter_clockwise_sweep(start_angle, intermediate_angle);
    let sweep = if ccw_to_intermediate <= ccw_sweep + f64::EPSILON {
        ccw_sweep
    } else {
        -counter_clockwise_sweep(end_angle, start_angle)
    };
    let radius = (x1 - center[0]).hypot(y1 - center[1]);
    Ok((center, radius, start_angle, sweep))
}

fn normalize_closed_circular_arc_three_point(
    points: [[i32; 2]; 3],
    closure: CgmArcClosure,
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let (center, _radius, _start_angle, _sweep) =
        circular_three_point_arc_parameters(points, source_offset)?;
    let mut flattened = normalize_circular_arc_three_point(points, extent, source_offset)?;
    if closure == CgmArcClosure::Pie {
        flattened.push(normalize_source_point(center, extent, source_offset)?);
    }
    Ok(flattened)
}

/// Flattens an admitted open CGM elliptical arc. Start and end vectors are
/// expressed in the ellipse's conjugate-diameter basis, not as a renderer
/// transform. Resolving that source meaning remains in this adapter.
fn normalize_elliptical_arc(
    center: [i32; 2],
    first_axis: [i32; 2],
    second_axis: [i32; 2],
    start: [i32; 2],
    end: [i32; 2],
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let first = source_vector(first_axis, center);
    let second = source_vector(second_axis, center);
    let start_coefficients = solve_conjugate_coefficients(
        first,
        second,
        [f64::from(start[0]), f64::from(start[1])],
        source_offset,
    )?;
    let end_coefficients = solve_conjugate_coefficients(
        first,
        second,
        [f64::from(end[0]), f64::from(end[1])],
        source_offset,
    )?;
    let start_angle = start_coefficients[1].atan2(start_coefficients[0]);
    let end_angle = end_coefficients[1].atan2(end_coefficients[0]);
    let sweep = counter_clockwise_sweep(start_angle, end_angle);

    normalize_arc_samples(extent, source_offset, |fraction| {
        let angle = start_angle + sweep * fraction;
        [
            f64::from(center[0]) + first[0] * angle.cos() + second[0] * angle.sin(),
            f64::from(center[1]) + first[1] * angle.cos() + second[1] * angle.sin(),
        ]
    })
}

fn normalize_closed_circular_arc(
    center: [i32; 2],
    start_vector: [i32; 2],
    end_vector: [i32; 2],
    radius: i32,
    closure: CgmArcClosure,
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let mut points = normalize_circular_arc(
        center,
        start_vector,
        end_vector,
        radius,
        extent,
        source_offset,
    )?;
    if closure == CgmArcClosure::Pie {
        points.extend(normalize_points(&[center], extent, source_offset)?);
    }
    Ok(points)
}

fn normalize_closed_elliptical_arc(
    center: [i32; 2],
    axes: [[i32; 2]; 2],
    start_vector: [i32; 2],
    end_vector: [i32; 2],
    closure: CgmArcClosure,
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let mut points = normalize_elliptical_arc(
        center,
        axes[0],
        axes[1],
        start_vector,
        end_vector,
        extent,
        source_offset,
    )?;
    if closure == CgmArcClosure::Pie {
        points.extend(normalize_points(&[center], extent, source_offset)?);
    }
    Ok(points)
}

fn normalize_arc_samples(
    extent: CgmVdcExtent,
    source_offset: usize,
    sample: impl Fn(f64) -> [f64; 2],
) -> CgmResult<Vec<[f32; 2]>> {
    (0..=CURVE_FLATTENING_SEGMENTS)
        .map(|step| {
            let source = sample(step as f64 / CURVE_FLATTENING_SEGMENTS as f64);
            normalize_source_point(source, extent, source_offset)
        })
        .collect()
}

fn vector_angle(vector: [i32; 2], source_offset: usize, name: &str) -> CgmResult<f64> {
    if vector == [0, 0] {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: format!("{name} must not collapse at the center"),
        });
    }
    Ok(f64::from(vector[1]).atan2(f64::from(vector[0])))
}

fn solve_conjugate_coefficients(
    first: [f64; 2],
    second: [f64; 2],
    vector: [f64; 2],
    source_offset: usize,
) -> CgmResult<[f64; 2]> {
    let determinant = first[0] * second[1] - first[1] * second[0];
    if determinant.abs() <= f64::EPSILON {
        return Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "elliptical arc conjugate diameters must not be collinear".to_owned(),
        });
    }
    let x = vector[0];
    let y = vector[1];
    Ok([
        (x * second[1] - y * second[0]) / determinant,
        (first[0] * y - first[1] * x) / determinant,
    ])
}

fn counter_clockwise_sweep(start: f64, end: f64) -> f64 {
    let sweep = (end - start).rem_euclid(TAU);
    if sweep <= f64::EPSILON {
        TAU
    } else {
        sweep
    }
}

fn source_vector(endpoint: [i32; 2], center: [i32; 2]) -> [f64; 2] {
    [
        f64::from(endpoint[0]) - f64::from(center[0]),
        f64::from(endpoint[1]) - f64::from(center[1]),
    ]
}

fn normalize_source_point(
    point: [f64; 2],
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<[f32; 2]> {
    let delta_x = f64::from(extent.second[0]) - f64::from(extent.first[0]);
    let delta_y = f64::from(extent.second[1]) - f64::from(extent.first[1]);
    if delta_x == 0.0 || delta_y == 0.0 {
        return Err(CgmError::InvalidVdcExtent {
            offset: source_offset,
            reason: "cannot normalize against a degenerate VDC extent".to_owned(),
        });
    }
    let normalized = [
        ((point[0] - f64::from(extent.first[0])) / delta_x) as f32,
        ((point[1] - f64::from(extent.first[1])) / delta_y) as f32,
    ];
    if normalized.iter().all(|value| value.is_finite()) {
        Ok(normalized)
    } else {
        Err(CgmError::InvalidPrimitive {
            offset: source_offset,
            reason: "curve normalization produced non-finite coordinates".to_owned(),
        })
    }
}

fn normalize_points(
    points: &[[i32; 2]],
    extent: CgmVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    points
        .iter()
        .copied()
        .map(|point| {
            extent
                .normalize(point)
                .ok_or_else(|| CgmError::InvalidVdcExtent {
                    offset: source_offset,
                    reason: "cannot normalize against a degenerate VDC extent".to_owned(),
                })
        })
        .collect()
}

fn normalize_real_points(
    points: &[CgmRealVdcPoint],
    extent: &CgmRealVdcExtent,
    source_offset: usize,
) -> CgmResult<Vec<[f32; 2]>> {
    let first = [extent.first[0].value(), extent.first[1].value()];
    let delta = [
        extent.second[0].value() - first[0],
        extent.second[1].value() - first[1],
    ];
    if delta[0] == 0.0 || delta[1] == 0.0 || !delta.iter().all(|value| value.is_finite()) {
        return Err(CgmError::InvalidVdcExtent {
            offset: source_offset,
            reason: "cannot normalize against a degenerate real VDC extent".to_owned(),
        });
    }
    points
        .iter()
        .map(|point| {
            let normalized = [
                ((point[0].value() - first[0]) / delta[0]) as f32,
                ((point[1].value() - first[1]) / delta[1]) as f32,
            ];
            normalized
                .iter()
                .all(|value| value.is_finite())
                .then_some(normalized)
                .ok_or_else(|| CgmError::InvalidPrimitive {
                    offset: source_offset,
                    reason: "real VDC normalization produced non-finite coordinates".to_owned(),
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CgmAttributeValue, CgmPrimitiveKind, CgmVdcExtent};

    fn primitive(kind: CgmPrimitiveKind) -> CgmPrimitive {
        CgmPrimitive {
            source_element: 3,
            source_offset: 12,
            attribute_count: 0,
            state: CgmPresentationState::default(),
            controls: CgmPictureControlState::default(),
            kind,
        }
    }

    fn fixed(value: i16) -> crate::CgmRealSourceValue {
        let [high, low] = value.to_be_bytes();
        crate::CgmRealSourceValue {
            precision: crate::CgmRealPrecision::Fixed32,
            encoded: vec![high, low, 0, 0],
        }
    }

    fn real_point(x: i16, y: i16) -> CgmRealVdcPoint {
        [fixed(x), fixed(y)]
    }

    fn floating(value: f32) -> crate::CgmRealSourceValue {
        crate::CgmRealSourceValue {
            precision: crate::CgmRealPrecision::Floating32,
            encoded: value.to_bits().to_be_bytes().to_vec(),
        }
    }

    #[test]
    fn real_primitives_lower_finitely_and_match_integer_axis_orientation() {
        let real_extent = CgmRealVdcExtent {
            first: real_point(0, 100),
            second: real_point(200, 0),
        };
        let real_line = lower_real_primitive(
            &primitive(CgmPrimitiveKind::RealPolyline {
                points: vec![real_point(0, 100), real_point(200, 0)],
            }),
            &real_extent,
        )
        .unwrap();
        let integer_line = lower_primitive(
            &primitive(CgmPrimitiveKind::Polyline {
                points: vec![[0, 100], [200, 0]],
            }),
            CgmVdcExtent {
                first: [0, 100],
                second: [200, 0],
            },
        )
        .unwrap();
        assert_eq!(real_line.path, integer_line.path);

        let extreme_extent = CgmRealVdcExtent {
            first: [floating(-1.0e30), floating(1.0e30)],
            second: [floating(1.0e30), floating(-1.0e30)],
        };
        let extreme = primitive(CgmPrimitiveKind::RealPolyline {
            points: vec![
                [floating(-1.0e30), floating(1.0e30)],
                [floating(1.0e30), floating(-1.0e30)],
            ],
        });
        let first_extreme = lower_real_primitive(&extreme, &extreme_extent).unwrap();
        let second_extreme = lower_real_primitive(&extreme, &extreme_extent).unwrap();
        assert_eq!(first_extreme.path, second_extreme.path);
        assert_eq!(
            first_extreme.path.contours[0].points,
            vec![[0.0, 0.0], [1.0, 1.0]]
        );

        let cases = [
            CgmPrimitiveKind::RealCircle {
                center: real_point(100, 50),
                radius: fixed(25),
            },
            CgmPrimitiveKind::RealEllipse {
                center: real_point(100, 50),
                first_axis: real_point(125, 50),
                second_axis: real_point(100, 75),
            },
            CgmPrimitiveKind::RealCircularArc {
                center: real_point(100, 50),
                start_vector: real_point(25, 0),
                end_vector: real_point(0, 25),
                radius: fixed(25),
            },
            CgmPrimitiveKind::RealEllipticalArc {
                center: real_point(100, 50),
                first_axis: real_point(125, 50),
                second_axis: real_point(100, 75),
                start_vector: real_point(1, 0),
                end_vector: real_point(0, 1),
            },
        ];
        for kind in cases {
            let source = primitive(kind);
            let lowered = lower_real_primitive(&source, &real_extent).unwrap();
            assert_eq!(
                lowered.path,
                lower_real_primitive(&source, &real_extent).unwrap().path
            );
            assert!(lowered.path.contours[0]
                .points
                .iter()
                .flatten()
                .all(|value| value.is_finite()));
        }
    }

    #[test]
    fn discontinuous_polybezier_lowers_four_point_groups_to_separate_open_contours() {
        let lowered = lower_primitive(
            &primitive(CgmPrimitiveKind::PolyBezier {
                continuity: 1,
                points: vec![
                    [0, 100],
                    [25, 100],
                    [75, 0],
                    [100, 0],
                    [100, 100],
                    [125, 100],
                    [175, 0],
                    [200, 0],
                ],
            }),
            CgmVdcExtent {
                first: [0, 100],
                second: [200, 0],
            },
        )
        .expect("discontinuous CGM PolyBezier should lower");

        assert_eq!(lowered.topology, CgmPrimitiveTopology::Open);
        assert_eq!(lowered.path.contours.len(), 2);
        assert!(lowered.path.contours.iter().all(|contour| {
            !contour.closed && contour.points.len() == CURVE_FLATTENING_SEGMENTS + 1
        }));
        assert_eq!(lowered.path.contours[0].points[0], [0.0, 0.0]);
        assert_eq!(lowered.path.contours[0].points.last(), Some(&[0.5, 1.0]));
        assert_eq!(lowered.path.contours[1].points[0], [0.5, 0.0]);
        assert_eq!(lowered.path.contours[1].points.last(), Some(&[1.0, 1.0]));
        assert!(lowered.path.is_finite());
    }

    #[test]
    fn continuous_real_polybezier_shares_junction_once_in_one_open_contour() {
        let source = primitive(CgmPrimitiveKind::RealPolyBezier {
            continuity: 2,
            points: vec![
                real_point(0, 100),
                real_point(25, 100),
                real_point(75, 0),
                real_point(100, 0),
                real_point(125, 0),
                real_point(175, 100),
                real_point(200, 100),
            ],
        });
        let lowered = lower_real_primitive(
            &source,
            &CgmRealVdcExtent {
                first: real_point(0, 100),
                second: real_point(200, 0),
            },
        )
        .expect("continuous real CGM PolyBezier should lower");

        assert_eq!(lowered.path.contours.len(), 1);
        let contour = &lowered.path.contours[0];
        assert!(!contour.closed);
        assert_eq!(contour.points.len(), 2 * CURVE_FLATTENING_SEGMENTS + 1);
        assert_eq!(contour.points[0], [0.0, 0.0]);
        assert_eq!(contour.points[CURVE_FLATTENING_SEGMENTS], [0.5, 1.0]);
        assert_eq!(contour.points.last(), Some(&[1.0, 0.0]));
        assert!(lowered.path.is_finite());
    }

    #[test]
    fn lowers_admitted_primitives_without_cgm_in_vector_path() {
        let extent = CgmVdcExtent {
            first: [0, 100],
            second: [200, 0],
        };
        let polyline = lower_primitive(
            &primitive(CgmPrimitiveKind::Polyline {
                points: vec![[0, 100], [200, 0]],
            }),
            extent,
        )
        .expect("polyline should lower");
        assert_eq!(polyline.topology, CgmPrimitiveTopology::Open);
        assert_eq!(polyline.presentation.fill, CgmFillIntent::NotApplicable);
        assert_eq!(polyline.presentation.edge, CgmEdgeIntent::NotApplicable);
        assert_eq!(polyline.presentation.stroke, CgmStrokeIntent::Unspecified);
        assert!(!polyline.path.contours[0].closed);
        assert_eq!(
            polyline.path.contours[0].points,
            vec![[0.0, 0.0], [1.0, 1.0]]
        );

        let rectangle = lower_primitive(
            &primitive(CgmPrimitiveKind::Rectangle {
                first: [0, 100],
                second: [200, 0],
            }),
            extent,
        )
        .expect("rectangle should lower");
        assert_eq!(rectangle.topology, CgmPrimitiveTopology::Closed);
        assert_eq!(rectangle.presentation.fill, CgmFillIntent::Unspecified);
        assert_eq!(rectangle.presentation.edge, CgmEdgeIntent::Unspecified);
        assert_eq!(
            rectangle.presentation.stroke,
            CgmStrokeIntent::NotApplicable
        );
        assert!(rectangle.path.contours[0].closed);
        assert_eq!(rectangle.path.contours[0].points.len(), 4);

        let circle = lower_primitive(
            &primitive(CgmPrimitiveKind::Circle {
                center: [100, 50],
                radius: 25,
            }),
            extent,
        )
        .expect("circle should lower");
        assert!(circle.path.contours[0].closed);
        assert_eq!(
            circle.path.contours[0].points.len(),
            CURVE_FLATTENING_SEGMENTS
        );
        assert!(circle.path.is_finite());

        let ellipse = lower_primitive(
            &primitive(CgmPrimitiveKind::Ellipse {
                center: [100, 50],
                first_axis: [150, 50],
                second_axis: [100, 75],
            }),
            extent,
        )
        .expect("ellipse should lower");
        assert!(ellipse.path.contours[0].closed);
        assert_eq!(
            ellipse.path.contours[0].points.len(),
            CURVE_FLATTENING_SEGMENTS
        );
        assert_eq!(ellipse.path.contours[0].points[0], [0.75, 0.5]);
        assert!(ellipse.path.is_finite());
    }

    #[test]
    fn curve_lowering_uses_wide_intermediate_vdc_arithmetic() {
        let extent = CgmVdcExtent {
            first: [i32::MIN, i32::MIN],
            second: [i32::MAX, i32::MAX],
        };
        let ellipse = lower_primitive(
            &primitive(CgmPrimitiveKind::Ellipse {
                center: [0, 0],
                first_axis: [i32::MAX, 0],
                second_axis: [0, i32::MAX],
            }),
            extent,
        )
        .expect("full-range ellipse should lower without signed subtraction overflow");

        assert!(ellipse.path.is_finite());
        assert!(ellipse.path.bounds().is_some());
    }

    #[test]
    fn circular_three_point_lowering_uses_the_intermediate_point_to_select_sweep() {
        let extent = CgmVdcExtent {
            first: [0, 100],
            second: [100, 0],
        };
        let upper = lower_primitive(
            &primitive(CgmPrimitiveKind::CircularArcThreePoint {
                start: [100, 50],
                intermediate: [50, 75],
                end: [0, 50],
            }),
            extent,
        )
        .expect("upper three-point arc should lower");
        let lower = lower_primitive(
            &primitive(CgmPrimitiveKind::CircularArcThreePoint {
                start: [100, 50],
                intermediate: [50, 25],
                end: [0, 50],
            }),
            extent,
        )
        .expect("lower three-point arc should lower");

        let middle = CURVE_FLATTENING_SEGMENTS / 2;
        assert!(upper.path.contours[0].points[middle][1] < 0.5);
        assert!(lower.path.contours[0].points[middle][1] > 0.5);
        assert!(upper.path.is_finite());
        assert!(lower.path.is_finite());
    }

    #[test]
    fn circular_three_point_lowering_rejects_collinear_or_repeated_source_points() {
        let extent = CgmVdcExtent {
            first: [0, 100],
            second: [100, 0],
        };
        for points in [
            [[0, 50], [50, 50], [100, 50]],
            [[50, 50], [50, 50], [100, 50]],
        ] {
            let error = normalize_circular_arc_three_point(points, extent, 12)
                .expect_err("a degenerate three-point arc must not invent a circle");
            assert!(matches!(error, CgmError::InvalidPrimitive { .. }));
        }
    }

    #[test]
    fn source_presentation_intent_keeps_closed_fill_and_edge_separate() {
        let extent = CgmVdcExtent {
            first: [0, 100],
            second: [100, 0],
        };
        let mut polygon = primitive(CgmPrimitiveKind::Polygon {
            points: vec![[0, 100], [100, 100], [50, 0]],
        });
        polygon.state.apply(&CgmAttributeValue::InteriorStyle {
            style: CgmInteriorStyle::Solid,
        });
        polygon
            .state
            .apply(&CgmAttributeValue::EdgeVisibility { visible: true });

        let lowered = lower_primitive(&polygon, extent).expect("polygon should lower");
        assert_eq!(lowered.presentation.fill, CgmFillIntent::SourceSolid);
        assert_eq!(lowered.presentation.edge, CgmEdgeIntent::SourceVisible);
        assert_eq!(lowered.presentation.stroke, CgmStrokeIntent::NotApplicable);

        polygon
            .state
            .apply(&CgmAttributeValue::EdgeVisibility { visible: false });
        let hidden = lower_primitive(&polygon, extent).expect("polygon should lower");
        assert_eq!(hidden.presentation.edge, CgmEdgeIntent::SourceHidden);
    }

    #[test]
    fn unadmitted_interior_styles_remain_source_other() {
        let extent = CgmVdcExtent {
            first: [0, 100],
            second: [100, 0],
        };
        let mut polygon = primitive(CgmPrimitiveKind::Polygon {
            points: vec![[0, 100], [100, 100], [50, 0]],
        });
        polygon.state.apply(&CgmAttributeValue::InteriorStyle {
            style: CgmInteriorStyle::Other(3),
        });

        let lowered = lower_primitive(&polygon, extent).expect("polygon should lower");
        assert_eq!(lowered.presentation.fill, CgmFillIntent::SourceOther);
    }
}
