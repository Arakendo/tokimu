//! Corpus-private lowering from bounded VRML97 observations into existing
//! provider-neutral presentation geometry.
//!
//! Source observations remain authoritative. A prepared mesh is a derived
//! result linked to one explicit preparation policy.

use tokimu_render::Mesh;

use crate::profile::{Vrml97BoxObservation, Vrml97IndexedFaceSetObservation};

pub const VRML97_BOX_PREPARATION_POLICY: &str =
    "vrml97-box-source-space-triangle-list-outward-flat-normals-v1";
pub const VRML97_DEFAULT_INDEXED_FACE_SET_PREPARATION_POLICY: &str =
    "vrml97-indexed-face-set-default-ccw-convex-fan-flat-triangle-normals-v1";

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97PreparedBox {
    pub mesh: Mesh,
    pub source_size: [f64; 3],
    pub preparation_policy: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97PreparedIndexedFaceSet {
    pub mesh: Mesh,
    pub source_contour_count: usize,
    pub source_point_count: usize,
    pub source_defaults: Vrml97IndexedFaceSetDefaults,
    pub preparation_policy: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vrml97IndexedFaceSetDefaults {
    pub counter_clockwise: bool,
    pub convex: bool,
    pub solid: bool,
    pub crease_angle: f64,
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Vrml97PreparationError {
    #[error("VRML97 Box size cannot be represented as finite f32 presentation geometry")]
    UnrepresentableBoxSize,
    #[error("VRML97 IndexedFaceSet point cannot be represented as finite f32 geometry")]
    UnrepresentableIndexedFaceSetPoint,
    #[error("VRML97 IndexedFaceSet contour {contour} has fewer than three points")]
    IndexedFaceSetContourTooShort { contour: usize },
    #[error("VRML97 IndexedFaceSet contour {contour} references missing point {point}")]
    IndexedFaceSetPointMissing { contour: usize, point: usize },
    #[error("VRML97 IndexedFaceSet contour {contour} contains a degenerate triangle")]
    DegenerateIndexedFaceSetTriangle { contour: usize },
}

/// Lower one validated Box observation into the existing triangle-list mesh.
///
/// The mesh remains in VRML97 source coordinates, centered at the origin. The
/// generic mesh contains no VRML node or field vocabulary. Six independent
/// faces preserve outward counter-clockwise winding and flat face normals.
pub fn prepare_vrml97_box(
    source: &Vrml97BoxObservation,
) -> Result<Vrml97PreparedBox, Vrml97PreparationError> {
    let size = source.size.map(|component| component as f32);
    if size
        .iter()
        .any(|component| !component.is_finite() || *component <= 0.0)
    {
        return Err(Vrml97PreparationError::UnrepresentableBoxSize);
    }

    let half = size.map(|component| component * 0.5);
    let mut mesh = Mesh::cube();
    for position in &mut mesh.positions {
        position[0] *= size[0];
        position[1] *= size[1];
        position[2] *= size[2];
    }

    debug_assert!(mesh.positions.iter().all(|position| {
        position[0].abs() <= half[0] && position[1].abs() <= half[1] && position[2].abs() <= half[2]
    }));

    Ok(Vrml97PreparedBox {
        mesh,
        source_size: source.size,
        preparation_policy: VRML97_BOX_PREPARATION_POLICY,
    })
}

/// Lower the selected all-default IndexedFaceSet profile into a triangle list.
///
/// The fidelity gate proves `ccw`, `convex`, `solid`, `creaseAngle`, `Color`,
/// and `Normal` are omitted in the selected source and derived fixture. This
/// function therefore applies only their normative defaults. It preserves
/// source contour topology in the input observation and records the defaults
/// beside the derived mesh; generic renderer declarations receive only a mesh.
pub fn prepare_vrml97_default_indexed_face_set(
    source: &Vrml97IndexedFaceSetObservation,
) -> Result<Vrml97PreparedIndexedFaceSet, Vrml97PreparationError> {
    let points = source
        .points
        .iter()
        .map(|point| {
            let converted = point.map(|component| component as f32);
            converted
                .iter()
                .all(|component| component.is_finite())
                .then_some(converted)
                .ok_or(Vrml97PreparationError::UnrepresentableIndexedFaceSetPoint)
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    for (contour_index, contour) in source.contours.iter().enumerate() {
        if contour.len() < 3 {
            return Err(Vrml97PreparationError::IndexedFaceSetContourTooShort {
                contour: contour_index,
            });
        }
        for offset in 1..contour.len() - 1 {
            let point = |index: usize| {
                points.get(index).copied().ok_or(
                    Vrml97PreparationError::IndexedFaceSetPointMissing {
                        contour: contour_index,
                        point: index,
                    },
                )
            };
            let triangle = [
                point(contour[0])?,
                point(contour[offset])?,
                point(contour[offset + 1])?,
            ];
            let normal = normalized_cross(triangle[0], triangle[1], triangle[2]).ok_or(
                Vrml97PreparationError::DegenerateIndexedFaceSetTriangle {
                    contour: contour_index,
                },
            )?;
            positions.extend(triangle);
            normals.extend([normal; 3]);
        }
    }

    Ok(Vrml97PreparedIndexedFaceSet {
        mesh: Mesh::new(positions, normals),
        source_contour_count: source.contours.len(),
        source_point_count: source.points.len(),
        source_defaults: Vrml97IndexedFaceSetDefaults {
            counter_clockwise: true,
            convex: true,
            solid: true,
            crease_angle: 0.0,
        },
        preparation_policy: VRML97_DEFAULT_INDEXED_FACE_SET_PREPARATION_POLICY,
    })
}

fn normalized_cross(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> Option<[f32; 3]> {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ];
    let length = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    (length.is_finite() && length > 0.0).then(|| cross.map(|component| component / length))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::{
        decode_vrml97, profile::observe_vrml97_boxes, Vrml97DecodeLimits, Vrml97SourceLocation,
        Vrml97SourceSpan,
    };

    #[test]
    fn selected_default_box_lowers_deterministically_without_mutating_source() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/Geometry/Box/default_box.wrl",
        );
        let document = crate::decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let source = observe_vrml97_boxes(&document).unwrap().remove(0);
        let preserved = source.clone();

        let first = prepare_vrml97_box(&source).unwrap();
        let second = prepare_vrml97_box(&source).unwrap();

        assert_eq!(source, preserved);
        assert_eq!(first, second);
        assert_eq!(first.mesh.positions.len(), 36);
        assert_eq!(first.mesh.normals.len(), 36);
        assert_eq!(first.source_size, [2.0, 2.0, 2.0]);
        assert_eq!(first.preparation_policy, VRML97_BOX_PREPARATION_POLICY);
        assert!(first
            .mesh
            .positions
            .iter()
            .flatten()
            .all(|component| component.abs() <= 1.0));
        for (triangle_index, triangle) in first.mesh.positions.chunks_exact(3).enumerate() {
            let geometric = cross(
                subtract(triangle[1], triangle[0]),
                subtract(triangle[2], triangle[0]),
            );
            assert!(dot(geometric, first.mesh.normals[triangle_index * 3]) > 0.0);
        }
    }

    #[test]
    fn explicit_box_size_scales_existing_generic_cube() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nBox { size 4 6 8 }\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        let source = observe_vrml97_boxes(&document).unwrap().remove(0);
        let prepared = prepare_vrml97_box(&source).unwrap();

        let bounds = prepared.mesh.positions.iter().fold(
            ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]),
            |(mut min, mut max), point| {
                for axis in 0..3 {
                    min[axis] = min[axis].min(point[axis]);
                    max[axis] = max[axis].max(point[axis]);
                }
                (min, max)
            },
        );
        assert_eq!(bounds, ([-2.0, -3.0, -4.0], [2.0, 3.0, 4.0]));
    }

    #[test]
    fn failed_preparation_preserves_source_truth_and_returns_no_mesh() {
        let source = Vrml97BoxObservation {
            size: [f64::MAX, 2.0, 2.0],
            size_origin: crate::profile::Vrml97FieldOrigin::Explicit,
            span: Vrml97SourceSpan {
                start: Vrml97SourceLocation {
                    byte_offset: 0,
                    line: 1,
                    column: 1,
                },
                end: Vrml97SourceLocation {
                    byte_offset: 0,
                    line: 1,
                    column: 1,
                },
            },
        };
        let preserved = source.clone();

        assert_eq!(
            prepare_vrml97_box(&source),
            Err(Vrml97PreparationError::UnrepresentableBoxSize)
        );
        assert_eq!(source, preserved);
    }

    #[test]
    fn selected_default_indexed_face_set_lowers_with_explicit_default_policy() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/Geometry/IndexedFaceSet/default_faceset.wrl",
        );
        let document = crate::decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let source = crate::profile::observe_vrml97_indexed_face_sets(&document)
            .unwrap()
            .remove(0);
        let preserved = source.clone();

        let first = prepare_vrml97_default_indexed_face_set(&source).unwrap();
        let second = prepare_vrml97_default_indexed_face_set(&source).unwrap();

        assert_eq!(source, preserved);
        assert_eq!(first, second);
        assert_eq!(first.source_point_count, 8);
        assert_eq!(first.source_contour_count, 5);
        assert_eq!(first.mesh.positions.len(), 30);
        assert_eq!(first.mesh.normals.len(), 30);
        assert_eq!(
            first.source_defaults,
            Vrml97IndexedFaceSetDefaults {
                counter_clockwise: true,
                convex: true,
                solid: true,
                crease_angle: 0.0,
            }
        );
        assert_eq!(
            first.preparation_policy,
            VRML97_DEFAULT_INDEXED_FACE_SET_PREPARATION_POLICY
        );
        for normal in &first.mesh.normals {
            let length = dot(*normal, *normal).sqrt();
            assert!((length - 1.0).abs() <= f32::EPSILON);
        }
    }

    #[test]
    fn indexed_face_set_failure_returns_no_partial_mesh_and_preserves_source() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nIndexedFaceSet { coordIndex [ 0 1 2 ] coord Coordinate { point [ 0 0 0 1 0 0 0 1 0 ] } }\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        let mut source = crate::profile::observe_vrml97_indexed_face_sets(&document)
            .unwrap()
            .remove(0);
        source.contours[0].truncate(2);
        let preserved = source.clone();

        assert_eq!(
            prepare_vrml97_default_indexed_face_set(&source),
            Err(Vrml97PreparationError::IndexedFaceSetContourTooShort { contour: 0 })
        );
        assert_eq!(source, preserved);
    }

    fn subtract(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
        [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
    }

    fn cross(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
        [
            left[1] * right[2] - left[2] * right[1],
            left[2] * right[0] - left[0] * right[2],
            left[0] * right[1] - left[1] * right[0],
        ]
    }

    fn dot(left: [f32; 3], right: [f32; 3]) -> f32 {
        left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
    }
}
