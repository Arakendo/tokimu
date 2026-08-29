//! Bounded importer-private VRML97 node profiles.
//!
//! A profile resolves only source semantics explicitly selected by corpus
//! evidence. It does not create presentation geometry or shared model types.

use crate::{Vrml97SourceSpan, Vrml97SyntaxDocument, Vrml97Token, Vrml97TokenKind};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Vrml97FieldOrigin {
    Default,
    Explicit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97BoxObservation {
    pub size: [f64; 3],
    pub size_origin: Vrml97FieldOrigin,
    pub span: Vrml97SourceSpan,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97TransformObservation {
    pub translation: [f64; 3],
    pub translation_origin: Vrml97FieldOrigin,
    pub span: Vrml97SourceSpan,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97PositionInterpolatorObservation {
    pub keys: Vec<f64>,
    pub key_values: Vec<[f64; 3]>,
    pub span: Vrml97SourceSpan,
    /// Source declarations are retained for later study, never executed here.
    pub evaluated: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97IndexedFaceSetObservation {
    /// Exact source index stream, including `-1` contour separators.
    pub coord_indices: Vec<i64>,
    pub contours: Vec<Vec<usize>>,
    pub points: Vec<[f64; 3]>,
    pub span: Vrml97SourceSpan,
    /// Source topology is retained; no triangles are produced in MVP 2.
    pub triangulated: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97IndexedFaceSetAttributeObservation {
    pub topology: Vrml97IndexedFaceSetObservation,
    pub colors: Vec<[f64; 3]>,
    pub color_per_vertex: bool,
    pub color_per_vertex_origin: Vrml97FieldOrigin,
    pub normals: Vec<[f64; 3]>,
    pub normal_per_vertex: bool,
    pub normal_per_vertex_origin: Vrml97FieldOrigin,
    pub crease_angle: f64,
    pub crease_angle_origin: Vrml97FieldOrigin,
    /// Attribute arrays remain source facts; no vertex binding is performed.
    pub attribute_binding_applied: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97ImageTextureObservation {
    /// Ordered source alternatives. No URL is resolved or fetched in MVP 2.
    pub urls: Vec<String>,
    pub repeat_s: bool,
    pub repeat_s_origin: Vrml97FieldOrigin,
    pub repeat_t: bool,
    pub repeat_t_origin: Vrml97FieldOrigin,
    pub span: Vrml97SourceSpan,
    pub resource_resolution_attempted: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97MaterialObservation {
    pub ambient_intensity: f64,
    pub ambient_intensity_origin: Vrml97FieldOrigin,
    pub diffuse_color: [f64; 3],
    pub diffuse_color_origin: Vrml97FieldOrigin,
    pub emissive_color: [f64; 3],
    pub emissive_color_origin: Vrml97FieldOrigin,
    pub shininess: f64,
    pub shininess_origin: Vrml97FieldOrigin,
    pub specular_color: [f64; 3],
    pub specular_color_origin: Vrml97FieldOrigin,
    pub transparency: f64,
    pub transparency_origin: Vrml97FieldOrigin,
    pub span: Vrml97SourceSpan,
    /// Source values are retained without selecting a renderer material model.
    pub presentation_material_created: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97IndexedLineSetObservation {
    pub coord_indices: Vec<i64>,
    pub polylines: Vec<Vec<usize>>,
    pub points: Vec<[f64; 3]>,
    pub span: Vrml97SourceSpan,
    pub presentation_lines_created: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97PointSetObservation {
    pub points: Vec<[f64; 3]>,
    pub span: Vrml97SourceSpan,
    pub presentation_points_created: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vrml97ScriptObservation {
    /// String literals are retained as inert source payloads, not interpreted
    /// as URLs, media types, or executable program text.
    pub string_literals: Vec<String>,
    pub body_token_count: usize,
    pub span: Vrml97SourceSpan,
    pub executed: bool,
    pub resource_resolution_attempted: bool,
}

struct Vrml97PointTopologySource {
    indices: Vec<i64>,
    points: Vec<[f64; 3]>,
    end: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Vrml97ProfileError {
    #[error("malformed VRML97 Script node at token {token_index}: {reason}")]
    MalformedScript {
        token_index: usize,
        reason: &'static str,
    },
    #[error("malformed VRML97 Box node at token {token_index}: {reason}")]
    MalformedBox {
        token_index: usize,
        reason: &'static str,
    },
    #[error("unsupported VRML97 Box field `{field}` at token {token_index}")]
    UnsupportedBoxField { field: String, token_index: usize },
    #[error(
        "VRML97 Box size components must be finite and greater than zero at token {token_index}"
    )]
    InvalidBoxSize { token_index: usize },
    #[error("malformed VRML97 Transform node at token {token_index}: {reason}")]
    MalformedTransform {
        token_index: usize,
        reason: &'static str,
    },
    #[error("unsupported VRML97 Transform field `{field}` at token {token_index}")]
    UnsupportedTransformField { field: String, token_index: usize },
    #[error("malformed VRML97 PositionInterpolator at token {token_index}: {reason}")]
    MalformedPositionInterpolator {
        token_index: usize,
        reason: &'static str,
    },
    #[error("unsupported VRML97 PositionInterpolator field `{field}` at token {token_index}")]
    UnsupportedPositionInterpolatorField { field: String, token_index: usize },
    #[error("VRML97 interpolator keys must be finite, nondecreasing, and in [0, 1] at token {token_index}")]
    InvalidInterpolatorKeys { token_index: usize },
    #[error("VRML97 PositionInterpolator has {keys} keys but {key_values} key values at token {token_index}")]
    PositionInterpolatorCardinality {
        token_index: usize,
        keys: usize,
        key_values: usize,
    },
    #[error("malformed VRML97 IndexedFaceSet at token {token_index}: {reason}")]
    MalformedIndexedFaceSet {
        token_index: usize,
        reason: &'static str,
    },
    #[error("unsupported VRML97 IndexedFaceSet field `{field}` at token {token_index}")]
    UnsupportedIndexedFaceSetField { field: String, token_index: usize },
    #[error("VRML97 IndexedFaceSet coordinate index {index} is invalid for {point_count} points at token {token_index}")]
    InvalidCoordinateIndex {
        token_index: usize,
        index: i64,
        point_count: usize,
    },
    #[error(
        "VRML97 IndexedFaceSet attribute `{field}` is invalid at token {token_index}: {reason}"
    )]
    InvalidIndexedFaceSetAttribute {
        field: &'static str,
        token_index: usize,
        reason: &'static str,
    },
    #[error("malformed VRML97 ImageTexture at token {token_index}: {reason}")]
    MalformedImageTexture {
        token_index: usize,
        reason: &'static str,
    },
    #[error("unsupported VRML97 ImageTexture field `{field}` at token {token_index}")]
    UnsupportedImageTextureField { field: String, token_index: usize },
    #[error("malformed VRML97 Material at token {token_index}: {reason}")]
    MalformedMaterial {
        token_index: usize,
        reason: &'static str,
    },
    #[error("unsupported VRML97 Material field `{field}` at token {token_index}")]
    UnsupportedMaterialField { field: String, token_index: usize },
    #[error("VRML97 Material field `{field}` must contain finite values in [0, 1] at token {token_index}")]
    InvalidMaterialValue {
        field: &'static str,
        token_index: usize,
    },
    #[error("malformed VRML97 {node} at token {token_index}: {reason}")]
    MalformedPointTopology {
        node: &'static str,
        token_index: usize,
        reason: &'static str,
    },
    #[error("unsupported VRML97 {node} field `{field}` at token {token_index}")]
    UnsupportedPointTopologyField {
        node: &'static str,
        field: String,
        token_index: usize,
    },
    #[error("VRML97 IndexedLineSet coordinate index {index} is invalid for {point_count} points at token {token_index}")]
    InvalidLineCoordinateIndex {
        token_index: usize,
        index: i64,
        point_count: usize,
    },
}

/// Retain syntactically bounded `Script` nodes without resolving or executing
/// any of their contents.
///
/// VRML97 Script interfaces and language bindings are intentionally outside
/// this profile. This observation exists only to make deferred behavior
/// visible at the importer boundary.
pub fn observe_vrml97_scripts(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97ScriptObservation>, Vrml97ProfileError> {
    let tokens = &document.tokens;
    let mut observations = Vec::new();

    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("Script") {
            continue;
        }
        if !matches!(
            tokens.get(index + 1).map(|token| &token.kind),
            Some(Vrml97TokenKind::LeftBrace)
        ) {
            continue;
        }
        let end = matching_brace(tokens, index + 1).ok_or(Vrml97ProfileError::MalformedScript {
            token_index: index,
            reason: "Script body is missing its closing brace",
        })?;
        let string_literals = tokens[index + 2..end]
            .iter()
            .filter_map(|token| match &token.kind {
                Vrml97TokenKind::String(value) => Some(value.clone()),
                _ => None,
            })
            .collect();
        observations.push(Vrml97ScriptObservation {
            string_literals,
            body_token_count: end.saturating_sub(index + 2),
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: tokens[end].span.end,
            },
            executed: false,
            resource_resolution_attempted: false,
        });
    }

    Ok(observations)
}

/// Resolve the selected VRML97 `Box` profile without producing geometry.
pub fn observe_vrml97_boxes(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97BoxObservation>, Vrml97ProfileError> {
    let tokens = &document.tokens;
    let mut boxes = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("Box")
            || !matches!(
                tokens.get(index + 1).map(|token| &token.kind),
                Some(Vrml97TokenKind::LeftBrace)
            )
        {
            continue;
        }
        let end = matching_brace(tokens, index + 1).ok_or(Vrml97ProfileError::MalformedBox {
            token_index: index,
            reason: "missing closing brace",
        })?;
        let mut size = [2.0, 2.0, 2.0];
        let mut size_origin = Vrml97FieldOrigin::Default;
        let mut cursor = index + 2;
        while cursor < end {
            let field =
                tokens[cursor]
                    .kind
                    .identifier()
                    .ok_or(Vrml97ProfileError::MalformedBox {
                        token_index: cursor,
                        reason: "expected field name",
                    })?;
            if field != "size" {
                return Err(Vrml97ProfileError::UnsupportedBoxField {
                    field: field.to_owned(),
                    token_index: cursor,
                });
            }
            if size_origin == Vrml97FieldOrigin::Explicit {
                return Err(Vrml97ProfileError::MalformedBox {
                    token_index: cursor,
                    reason: "duplicate size field",
                });
            }
            size = [
                number_at(tokens, cursor + 1, cursor)?,
                number_at(tokens, cursor + 2, cursor)?,
                number_at(tokens, cursor + 3, cursor)?,
            ];
            if size
                .iter()
                .any(|component| !component.is_finite() || *component <= 0.0)
            {
                return Err(Vrml97ProfileError::InvalidBoxSize {
                    token_index: cursor,
                });
            }
            size_origin = Vrml97FieldOrigin::Explicit;
            cursor += 4;
        }
        boxes.push(Vrml97BoxObservation {
            size,
            size_origin,
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: tokens[end].span.end,
            },
        });
    }
    Ok(boxes)
}

/// Resolve only the selected VRML97 `Transform.translation` profile.
///
/// Child syntax is skipped as an opaque retained source value. No hierarchy,
/// matrix, or presentation geometry is created by this observation.
pub fn observe_vrml97_transforms(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97TransformObservation>, Vrml97ProfileError> {
    let tokens = &document.tokens;
    let mut transforms = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("Transform")
            || !matches!(
                tokens.get(index + 1).map(|token| &token.kind),
                Some(Vrml97TokenKind::LeftBrace)
            )
        {
            continue;
        }
        let end =
            matching_brace(tokens, index + 1).ok_or(Vrml97ProfileError::MalformedTransform {
                token_index: index,
                reason: "missing closing brace",
            })?;
        let mut translation = [0.0, 0.0, 0.0];
        let mut translation_origin = Vrml97FieldOrigin::Default;
        let mut children_seen = false;
        let mut cursor = index + 2;
        while cursor < end {
            let field =
                tokens[cursor]
                    .kind
                    .identifier()
                    .ok_or(Vrml97ProfileError::MalformedTransform {
                        token_index: cursor,
                        reason: "expected field name",
                    })?;
            match field {
                "translation" => {
                    if translation_origin == Vrml97FieldOrigin::Explicit {
                        return Err(Vrml97ProfileError::MalformedTransform {
                            token_index: cursor,
                            reason: "duplicate translation field",
                        });
                    }
                    translation = [
                        transform_number_at(tokens, cursor + 1, cursor)?,
                        transform_number_at(tokens, cursor + 2, cursor)?,
                        transform_number_at(tokens, cursor + 3, cursor)?,
                    ];
                    translation_origin = Vrml97FieldOrigin::Explicit;
                    cursor += 4;
                }
                "children" => {
                    if children_seen {
                        return Err(Vrml97ProfileError::MalformedTransform {
                            token_index: cursor,
                            reason: "duplicate children field",
                        });
                    }
                    let array_start = cursor + 1;
                    if !matches!(
                        tokens.get(array_start).map(|token| &token.kind),
                        Some(Vrml97TokenKind::LeftBracket)
                    ) {
                        return Err(Vrml97ProfileError::MalformedTransform {
                            token_index: cursor,
                            reason: "children requires a bracketed node list",
                        });
                    }
                    let array_end = matching_bracket(tokens, array_start).ok_or(
                        Vrml97ProfileError::MalformedTransform {
                            token_index: cursor,
                            reason: "children is missing its closing bracket",
                        },
                    )?;
                    children_seen = true;
                    cursor = array_end + 1;
                }
                _ => {
                    return Err(Vrml97ProfileError::UnsupportedTransformField {
                        field: field.to_owned(),
                        token_index: cursor,
                    });
                }
            }
        }
        transforms.push(Vrml97TransformObservation {
            translation,
            translation_origin,
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: tokens[end].span.end,
            },
        });
    }
    Ok(transforms)
}

/// Retain the selected `PositionInterpolator` samples without evaluation.
pub fn observe_vrml97_position_interpolators(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97PositionInterpolatorObservation>, Vrml97ProfileError> {
    let tokens = &document.tokens;
    let mut observations = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("PositionInterpolator")
            || !matches!(
                tokens.get(index + 1).map(|token| &token.kind),
                Some(Vrml97TokenKind::LeftBrace)
            )
        {
            continue;
        }
        let end = matching_brace(tokens, index + 1).ok_or(
            Vrml97ProfileError::MalformedPositionInterpolator {
                token_index: index,
                reason: "missing closing brace",
            },
        )?;
        let mut keys = None;
        let mut key_value_components = None;
        let mut cursor = index + 2;
        while cursor < end {
            let field = tokens[cursor].kind.identifier().ok_or(
                Vrml97ProfileError::MalformedPositionInterpolator {
                    token_index: cursor,
                    reason: "expected field name",
                },
            )?;
            match field {
                "key" => {
                    if keys.is_some() {
                        return Err(Vrml97ProfileError::MalformedPositionInterpolator {
                            token_index: cursor,
                            reason: "duplicate key field",
                        });
                    }
                    let (values, next) = interpolator_number_array(tokens, cursor + 1, cursor)?;
                    keys = Some(values);
                    cursor = next;
                }
                "keyValue" => {
                    if key_value_components.is_some() {
                        return Err(Vrml97ProfileError::MalformedPositionInterpolator {
                            token_index: cursor,
                            reason: "duplicate keyValue field",
                        });
                    }
                    let (values, next) = interpolator_number_array(tokens, cursor + 1, cursor)?;
                    key_value_components = Some(values);
                    cursor = next;
                }
                _ => {
                    return Err(Vrml97ProfileError::UnsupportedPositionInterpolatorField {
                        field: field.to_owned(),
                        token_index: cursor,
                    });
                }
            }
        }

        let keys = keys.unwrap_or_default();
        if keys.iter().any(|key| !(0.0..=1.0).contains(key))
            || keys.windows(2).any(|pair| pair[0] > pair[1])
        {
            return Err(Vrml97ProfileError::InvalidInterpolatorKeys { token_index: index });
        }
        let components = key_value_components.unwrap_or_default();
        if components.len() % 3 != 0 {
            return Err(Vrml97ProfileError::MalformedPositionInterpolator {
                token_index: index,
                reason: "keyValue requires groups of three numeric components",
            });
        }
        let key_values = components
            .chunks_exact(3)
            .map(|value| [value[0], value[1], value[2]])
            .collect::<Vec<_>>();
        if keys.len() != key_values.len() {
            return Err(Vrml97ProfileError::PositionInterpolatorCardinality {
                token_index: index,
                keys: keys.len(),
                key_values: key_values.len(),
            });
        }
        observations.push(Vrml97PositionInterpolatorObservation {
            keys,
            key_values,
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: tokens[end].span.end,
            },
            evaluated: false,
        });
    }
    Ok(observations)
}

/// Retain one bounded `IndexedFaceSet` topology profile without triangulation.
pub fn observe_vrml97_indexed_face_sets(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97IndexedFaceSetObservation>, Vrml97ProfileError> {
    let tokens = &document.tokens;
    let mut observations = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("IndexedFaceSet")
            || !matches!(
                tokens.get(index + 1).map(|token| &token.kind),
                Some(Vrml97TokenKind::LeftBrace)
            )
        {
            continue;
        }
        let end = matching_brace(tokens, index + 1).ok_or(
            Vrml97ProfileError::MalformedIndexedFaceSet {
                token_index: index,
                reason: "missing closing brace",
            },
        )?;
        let mut coord_indices = None;
        let mut point_components = None;
        let mut cursor = index + 2;
        while cursor < end {
            let field = tokens[cursor].kind.identifier().ok_or(
                Vrml97ProfileError::MalformedIndexedFaceSet {
                    token_index: cursor,
                    reason: "expected field name",
                },
            )?;
            match field {
                "coordIndex" => {
                    if coord_indices.is_some() {
                        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "duplicate coordIndex field",
                        });
                    }
                    let (values, next) =
                        indexed_face_set_integer_array(tokens, cursor + 1, cursor)?;
                    coord_indices = Some(values);
                    cursor = next;
                }
                "coord" => {
                    if point_components.is_some() {
                        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "duplicate coord field",
                        });
                    }
                    if tokens
                        .get(cursor + 1)
                        .and_then(|token| token.kind.identifier())
                        != Some("Coordinate")
                        || !matches!(
                            tokens.get(cursor + 2).map(|token| &token.kind),
                            Some(Vrml97TokenKind::LeftBrace)
                        )
                    {
                        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "selected coord profile requires an inline Coordinate node",
                        });
                    }
                    let coordinate_end = matching_brace(tokens, cursor + 2).ok_or(
                        Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "Coordinate is missing its closing brace",
                        },
                    )?;
                    let point_field = cursor + 3;
                    if point_field == coordinate_end {
                        point_components = Some(Vec::new());
                    } else {
                        if tokens[point_field].kind.identifier() != Some("point") {
                            return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                                token_index: point_field,
                                reason: "selected Coordinate profile supports only point",
                            });
                        }
                        let (values, next) =
                            indexed_face_set_number_array(tokens, point_field + 1, point_field)?;
                        if next != coordinate_end {
                            return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                                token_index: next,
                                reason: "unsupported or duplicate Coordinate field",
                            });
                        }
                        point_components = Some(values);
                    }
                    cursor = coordinate_end + 1;
                }
                _ => {
                    return Err(Vrml97ProfileError::UnsupportedIndexedFaceSetField {
                        field: field.to_owned(),
                        token_index: cursor,
                    });
                }
            }
        }

        let components = point_components.unwrap_or_default();
        if components.len() % 3 != 0 {
            return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                token_index: index,
                reason: "Coordinate.point requires groups of three numeric components",
            });
        }
        let points = components
            .chunks_exact(3)
            .map(|point| [point[0], point[1], point[2]])
            .collect::<Vec<_>>();
        let coord_indices = coord_indices.unwrap_or_default();
        let mut contours = Vec::new();
        let mut contour = Vec::new();
        for &source_index in &coord_indices {
            if source_index == -1 {
                if !contour.is_empty() {
                    contours.push(std::mem::take(&mut contour));
                }
                continue;
            }
            let point_index = usize::try_from(source_index).map_err(|_| {
                Vrml97ProfileError::InvalidCoordinateIndex {
                    token_index: index,
                    index: source_index,
                    point_count: points.len(),
                }
            })?;
            if point_index >= points.len() {
                return Err(Vrml97ProfileError::InvalidCoordinateIndex {
                    token_index: index,
                    index: source_index,
                    point_count: points.len(),
                });
            }
            contour.push(point_index);
        }
        if !contour.is_empty() {
            contours.push(contour);
        }
        observations.push(Vrml97IndexedFaceSetObservation {
            coord_indices,
            contours,
            points,
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: tokens[end].span.end,
            },
            triangulated: false,
        });
    }
    Ok(observations)
}

/// Retain selected per-vertex color/normal source arrays without binding them.
pub fn observe_vrml97_indexed_face_set_attributes(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97IndexedFaceSetAttributeObservation>, Vrml97ProfileError> {
    let tokens = &document.tokens;
    let mut observations = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("IndexedFaceSet")
            || !matches!(
                tokens.get(index + 1).map(|token| &token.kind),
                Some(Vrml97TokenKind::LeftBrace)
            )
        {
            continue;
        }
        let end = matching_brace(tokens, index + 1).ok_or(
            Vrml97ProfileError::MalformedIndexedFaceSet {
                token_index: index,
                reason: "missing closing brace",
            },
        )?;
        let mut coord_indices = None;
        let mut point_components = None;
        let mut color_components = None;
        let mut normal_components = None;
        let mut crease_angle = (0.0, Vrml97FieldOrigin::Default);
        let mut cursor = index + 2;
        while cursor < end {
            let field = tokens[cursor].kind.identifier().ok_or(
                Vrml97ProfileError::MalformedIndexedFaceSet {
                    token_index: cursor,
                    reason: "expected field name",
                },
            )?;
            match field {
                "coordIndex" => {
                    if coord_indices.is_some() {
                        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "duplicate coordIndex field",
                        });
                    }
                    let (values, next) =
                        indexed_face_set_integer_array(tokens, cursor + 1, cursor)?;
                    coord_indices = Some(values);
                    cursor = next;
                }
                "coord" => {
                    let (values, next) = indexed_face_set_vector_node(
                        tokens,
                        cursor + 1,
                        cursor,
                        "Coordinate",
                        "point",
                    )?;
                    if point_components.replace(values).is_some() {
                        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "duplicate coord field",
                        });
                    }
                    cursor = next;
                }
                "color" => {
                    let (values, next) =
                        indexed_face_set_vector_node(tokens, cursor + 1, cursor, "Color", "color")?;
                    if color_components.replace(values).is_some() {
                        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "duplicate color field",
                        });
                    }
                    cursor = next;
                }
                "normal" => {
                    let (values, next) = indexed_face_set_vector_node(
                        tokens,
                        cursor + 1,
                        cursor,
                        "Normal",
                        "vector",
                    )?;
                    if normal_components.replace(values).is_some() {
                        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "duplicate normal field",
                        });
                    }
                    cursor = next;
                }
                "creaseAngle" => {
                    if crease_angle.1 == Vrml97FieldOrigin::Explicit {
                        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                            token_index: cursor,
                            reason: "duplicate creaseAngle field",
                        });
                    }
                    let value = indexed_face_set_number(tokens, cursor + 1, cursor)?;
                    if !value.is_finite() || !(0.0..=std::f64::consts::PI).contains(&value) {
                        return Err(Vrml97ProfileError::InvalidIndexedFaceSetAttribute {
                            field: "creaseAngle",
                            token_index: cursor,
                            reason: "expected a finite value in [0, pi]",
                        });
                    }
                    crease_angle = (value, Vrml97FieldOrigin::Explicit);
                    cursor += 2;
                }
                _ => {
                    return Err(Vrml97ProfileError::UnsupportedIndexedFaceSetField {
                        field: field.to_owned(),
                        token_index: cursor,
                    });
                }
            }
        }

        let points = indexed_face_set_vectors(
            point_components.unwrap_or_default(),
            "Coordinate.point",
            index,
        )?;
        let colors =
            indexed_face_set_vectors(color_components.unwrap_or_default(), "Color.color", index)?;
        if colors
            .iter()
            .flatten()
            .any(|value| !(0.0..=1.0).contains(value))
        {
            return Err(Vrml97ProfileError::InvalidIndexedFaceSetAttribute {
                field: "Color.color",
                token_index: index,
                reason: "expected finite components in [0, 1]",
            });
        }
        let normals = indexed_face_set_vectors(
            normal_components.unwrap_or_default(),
            "Normal.vector",
            index,
        )?;
        let coord_indices = coord_indices.unwrap_or_default();
        let contours = checked_indexed_face_set_contours(&coord_indices, points.len(), index)?;
        observations.push(Vrml97IndexedFaceSetAttributeObservation {
            topology: Vrml97IndexedFaceSetObservation {
                coord_indices,
                contours,
                points,
                span: Vrml97SourceSpan {
                    start: token.span.start,
                    end: tokens[end].span.end,
                },
                triangulated: false,
            },
            colors,
            color_per_vertex: true,
            color_per_vertex_origin: Vrml97FieldOrigin::Default,
            normals,
            normal_per_vertex: true,
            normal_per_vertex_origin: Vrml97FieldOrigin::Default,
            crease_angle: crease_angle.0,
            crease_angle_origin: crease_angle.1,
            attribute_binding_applied: false,
        });
    }
    Ok(observations)
}

fn indexed_face_set_vector_node(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
    node: &'static str,
    field: &'static str,
) -> Result<(Vec<f64>, usize), Vrml97ProfileError> {
    if tokens.get(start).and_then(|token| token.kind.identifier()) != Some(node)
        || !matches!(
            tokens.get(start + 1).map(|token| &token.kind),
            Some(Vrml97TokenKind::LeftBrace)
        )
    {
        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
            token_index: field_token_index,
            reason: "selected attribute profile requires an inline value node",
        });
    }
    let end =
        matching_brace(tokens, start + 1).ok_or(Vrml97ProfileError::MalformedIndexedFaceSet {
            token_index: field_token_index,
            reason: "attribute node is missing its closing brace",
        })?;
    if tokens
        .get(start + 2)
        .and_then(|token| token.kind.identifier())
        != Some(field)
    {
        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
            token_index: field_token_index,
            reason: "attribute node contains an unsupported field",
        });
    }
    let (values, next) = indexed_face_set_number_array(tokens, start + 3, field_token_index)?;
    if next != end {
        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
            token_index: field_token_index,
            reason: "attribute node contains a duplicate or unsupported field",
        });
    }
    Ok((values, end + 1))
}

fn indexed_face_set_vectors(
    components: Vec<f64>,
    field: &'static str,
    token_index: usize,
) -> Result<Vec<[f64; 3]>, Vrml97ProfileError> {
    if !components.len().is_multiple_of(3) || components.iter().any(|value| !value.is_finite()) {
        return Err(Vrml97ProfileError::InvalidIndexedFaceSetAttribute {
            field,
            token_index,
            reason: "expected groups of three finite numeric components",
        });
    }
    Ok(components
        .chunks_exact(3)
        .map(|value| [value[0], value[1], value[2]])
        .collect())
}

fn indexed_face_set_number(
    tokens: &[Vrml97Token],
    index: usize,
    field_token_index: usize,
) -> Result<f64, Vrml97ProfileError> {
    match tokens.get(index).map(|token| &token.kind) {
        Some(Vrml97TokenKind::Integer(value)) => Ok(*value as f64),
        Some(Vrml97TokenKind::Float(value)) => Ok(*value),
        _ => Err(Vrml97ProfileError::MalformedIndexedFaceSet {
            token_index: field_token_index,
            reason: "field requires a numeric value",
        }),
    }
}

fn checked_indexed_face_set_contours(
    coord_indices: &[i64],
    point_count: usize,
    token_index: usize,
) -> Result<Vec<Vec<usize>>, Vrml97ProfileError> {
    let mut contours = Vec::new();
    let mut contour = Vec::new();
    for &source_index in coord_indices {
        if source_index == -1 {
            if !contour.is_empty() {
                contours.push(std::mem::take(&mut contour));
            }
            continue;
        }
        let point_index = usize::try_from(source_index).map_err(|_| {
            Vrml97ProfileError::InvalidCoordinateIndex {
                token_index,
                index: source_index,
                point_count,
            }
        })?;
        if point_index >= point_count {
            return Err(Vrml97ProfileError::InvalidCoordinateIndex {
                token_index,
                index: source_index,
                point_count,
            });
        }
        contour.push(point_index);
    }
    if !contour.is_empty() {
        contours.push(contour);
    }
    Ok(contours)
}

/// Retain selected open polyline topology without stroke realization.
pub fn observe_vrml97_indexed_line_sets(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97IndexedLineSetObservation>, Vrml97ProfileError> {
    let mut observations = Vec::new();
    for (index, token) in document.tokens.iter().enumerate() {
        if token.kind.identifier() != Some("IndexedLineSet") {
            continue;
        }
        let Vrml97PointTopologySource {
            indices,
            points,
            end,
        } = observe_point_topology_node(&document.tokens, index, "IndexedLineSet", true)?;
        let mut polylines = Vec::new();
        let mut polyline = Vec::new();
        for &source_index in &indices {
            if source_index == -1 {
                if !polyline.is_empty() {
                    polylines.push(std::mem::take(&mut polyline));
                }
                continue;
            }
            let point_index = usize::try_from(source_index).map_err(|_| {
                Vrml97ProfileError::InvalidLineCoordinateIndex {
                    token_index: index,
                    index: source_index,
                    point_count: points.len(),
                }
            })?;
            if point_index >= points.len() {
                return Err(Vrml97ProfileError::InvalidLineCoordinateIndex {
                    token_index: index,
                    index: source_index,
                    point_count: points.len(),
                });
            }
            polyline.push(point_index);
        }
        if !polyline.is_empty() {
            polylines.push(polyline);
        }
        observations.push(Vrml97IndexedLineSetObservation {
            coord_indices: indices,
            polylines,
            points,
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: document.tokens[end].span.end,
            },
            presentation_lines_created: false,
        });
    }
    Ok(observations)
}

/// Retain selected point topology without point rendering semantics.
pub fn observe_vrml97_point_sets(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97PointSetObservation>, Vrml97ProfileError> {
    let mut observations = Vec::new();
    for (index, token) in document.tokens.iter().enumerate() {
        if token.kind.identifier() != Some("PointSet") {
            continue;
        }
        let source = observe_point_topology_node(&document.tokens, index, "PointSet", false)?;
        observations.push(Vrml97PointSetObservation {
            points: source.points,
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: document.tokens[source.end].span.end,
            },
            presentation_points_created: false,
        });
    }
    Ok(observations)
}

fn observe_point_topology_node(
    tokens: &[Vrml97Token],
    index: usize,
    node: &'static str,
    allow_indices: bool,
) -> Result<Vrml97PointTopologySource, Vrml97ProfileError> {
    if !matches!(
        tokens.get(index + 1).map(|token| &token.kind),
        Some(Vrml97TokenKind::LeftBrace)
    ) {
        return Err(Vrml97ProfileError::MalformedPointTopology {
            node,
            token_index: index,
            reason: "missing opening brace",
        });
    }
    let end =
        matching_brace(tokens, index + 1).ok_or(Vrml97ProfileError::MalformedPointTopology {
            node,
            token_index: index,
            reason: "missing closing brace",
        })?;
    let mut indices = None;
    let mut points = None;
    let mut cursor = index + 2;
    while cursor < end {
        let field =
            tokens[cursor]
                .kind
                .identifier()
                .ok_or(Vrml97ProfileError::MalformedPointTopology {
                    node,
                    token_index: cursor,
                    reason: "expected field name",
                })?;
        if field == "coordIndex" && allow_indices {
            if indices.is_some() {
                return Err(Vrml97ProfileError::MalformedPointTopology {
                    node,
                    token_index: cursor,
                    reason: "duplicate coordIndex field",
                });
            }
            let (values, next) = point_topology_integer_array(tokens, cursor + 1, cursor, node)?;
            indices = Some(values);
            cursor = next;
        } else if field == "coord" {
            if points.is_some() {
                return Err(Vrml97ProfileError::MalformedPointTopology {
                    node,
                    token_index: cursor,
                    reason: "duplicate coord field",
                });
            }
            let (values, next) = point_topology_coordinate(tokens, cursor + 1, cursor, node)?;
            points = Some(values);
            cursor = next;
        } else {
            return Err(Vrml97ProfileError::UnsupportedPointTopologyField {
                node,
                field: field.to_owned(),
                token_index: cursor,
            });
        }
    }
    Ok(Vrml97PointTopologySource {
        indices: indices.unwrap_or_default(),
        points: points.unwrap_or_default(),
        end,
    })
}

fn point_topology_coordinate(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
    node: &'static str,
) -> Result<(Vec<[f64; 3]>, usize), Vrml97ProfileError> {
    if tokens.get(start).and_then(|token| token.kind.identifier()) != Some("Coordinate")
        || !matches!(
            tokens.get(start + 1).map(|token| &token.kind),
            Some(Vrml97TokenKind::LeftBrace)
        )
    {
        return Err(Vrml97ProfileError::MalformedPointTopology {
            node,
            token_index: field_token_index,
            reason: "coord requires an inline Coordinate node",
        });
    }
    let end =
        matching_brace(tokens, start + 1).ok_or(Vrml97ProfileError::MalformedPointTopology {
            node,
            token_index: field_token_index,
            reason: "Coordinate is missing its closing brace",
        })?;
    if tokens
        .get(start + 2)
        .and_then(|token| token.kind.identifier())
        != Some("point")
    {
        return Err(Vrml97ProfileError::MalformedPointTopology {
            node,
            token_index: field_token_index,
            reason: "selected Coordinate profile requires point",
        });
    }
    let (components, next) =
        point_topology_number_array(tokens, start + 3, field_token_index, node)?;
    if next != end || components.len() % 3 != 0 {
        return Err(Vrml97ProfileError::MalformedPointTopology {
            node,
            token_index: field_token_index,
            reason: "Coordinate.point requires only groups of three numeric components",
        });
    }
    Ok((
        components
            .chunks_exact(3)
            .map(|point| [point[0], point[1], point[2]])
            .collect(),
        end + 1,
    ))
}

fn point_topology_integer_array(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
    node: &'static str,
) -> Result<(Vec<i64>, usize), Vrml97ProfileError> {
    let end = point_topology_array_end(tokens, start, field_token_index, node)?;
    let mut values = Vec::new();
    for token in &tokens[start + 1..end] {
        match token.kind {
            Vrml97TokenKind::Integer(value) => values.push(value),
            Vrml97TokenKind::Comma => {}
            _ => {
                return Err(Vrml97ProfileError::MalformedPointTopology {
                    node,
                    token_index: field_token_index,
                    reason: "coordIndex requires integer values",
                })
            }
        }
    }
    Ok((values, end + 1))
}

fn point_topology_number_array(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
    node: &'static str,
) -> Result<(Vec<f64>, usize), Vrml97ProfileError> {
    let end = point_topology_array_end(tokens, start, field_token_index, node)?;
    let mut values = Vec::new();
    for token in &tokens[start + 1..end] {
        match token.kind {
            Vrml97TokenKind::Integer(value) => values.push(value as f64),
            Vrml97TokenKind::Float(value) => values.push(value),
            Vrml97TokenKind::Comma => {}
            _ => {
                return Err(Vrml97ProfileError::MalformedPointTopology {
                    node,
                    token_index: field_token_index,
                    reason: "point requires numeric values",
                })
            }
        }
    }
    Ok((values, end + 1))
}

fn point_topology_array_end(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
    node: &'static str,
) -> Result<usize, Vrml97ProfileError> {
    if !matches!(
        tokens.get(start).map(|token| &token.kind),
        Some(Vrml97TokenKind::LeftBracket)
    ) {
        return Err(Vrml97ProfileError::MalformedPointTopology {
            node,
            token_index: field_token_index,
            reason: "selected topology field requires a bracketed array",
        });
    }
    matching_bracket(tokens, start).ok_or(Vrml97ProfileError::MalformedPointTopology {
        node,
        token_index: field_token_index,
        reason: "topology array is missing its closing bracket",
    })
}

/// Retain the selected `ImageTexture` source profile without resolving resources.
pub fn observe_vrml97_image_textures(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97ImageTextureObservation>, Vrml97ProfileError> {
    let tokens = &document.tokens;
    let mut observations = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("ImageTexture")
            || !matches!(
                tokens.get(index + 1).map(|token| &token.kind),
                Some(Vrml97TokenKind::LeftBrace)
            )
        {
            continue;
        }
        let end =
            matching_brace(tokens, index + 1).ok_or(Vrml97ProfileError::MalformedImageTexture {
                token_index: index,
                reason: "missing closing brace",
            })?;
        let mut urls = None;
        let mut repeat_s = (true, Vrml97FieldOrigin::Default);
        let mut repeat_t = (true, Vrml97FieldOrigin::Default);
        let mut cursor = index + 2;
        while cursor < end {
            let field = tokens[cursor].kind.identifier().ok_or(
                Vrml97ProfileError::MalformedImageTexture {
                    token_index: cursor,
                    reason: "expected field name",
                },
            )?;
            match field {
                "url" => {
                    if urls.is_some() {
                        return Err(Vrml97ProfileError::MalformedImageTexture {
                            token_index: cursor,
                            reason: "duplicate url field",
                        });
                    }
                    let (values, next) = image_texture_url_array(tokens, cursor + 1, cursor)?;
                    urls = Some(values);
                    cursor = next;
                }
                "repeatS" => {
                    if repeat_s.1 == Vrml97FieldOrigin::Explicit {
                        return Err(Vrml97ProfileError::MalformedImageTexture {
                            token_index: cursor,
                            reason: "duplicate repeatS field",
                        });
                    }
                    repeat_s = (
                        image_texture_bool(tokens, cursor + 1, cursor)?,
                        Vrml97FieldOrigin::Explicit,
                    );
                    cursor += 2;
                }
                "repeatT" => {
                    if repeat_t.1 == Vrml97FieldOrigin::Explicit {
                        return Err(Vrml97ProfileError::MalformedImageTexture {
                            token_index: cursor,
                            reason: "duplicate repeatT field",
                        });
                    }
                    repeat_t = (
                        image_texture_bool(tokens, cursor + 1, cursor)?,
                        Vrml97FieldOrigin::Explicit,
                    );
                    cursor += 2;
                }
                _ => {
                    return Err(Vrml97ProfileError::UnsupportedImageTextureField {
                        field: field.to_owned(),
                        token_index: cursor,
                    });
                }
            }
        }
        observations.push(Vrml97ImageTextureObservation {
            urls: urls.unwrap_or_default(),
            repeat_s: repeat_s.0,
            repeat_s_origin: repeat_s.1,
            repeat_t: repeat_t.0,
            repeat_t_origin: repeat_t.1,
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: tokens[end].span.end,
            },
            resource_resolution_attempted: false,
        });
    }
    Ok(observations)
}

/// Retain the selected VRML97 `Material` fields without lowering a material.
pub fn observe_vrml97_materials(
    document: &Vrml97SyntaxDocument,
) -> Result<Vec<Vrml97MaterialObservation>, Vrml97ProfileError> {
    let tokens = &document.tokens;
    let mut observations = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind.identifier() != Some("Material")
            || !matches!(
                tokens.get(index + 1).map(|token| &token.kind),
                Some(Vrml97TokenKind::LeftBrace)
            )
        {
            continue;
        }
        let end =
            matching_brace(tokens, index + 1).ok_or(Vrml97ProfileError::MalformedMaterial {
                token_index: index,
                reason: "missing closing brace",
            })?;
        let mut ambient = (0.2, Vrml97FieldOrigin::Default);
        let mut diffuse = ([0.8, 0.8, 0.8], Vrml97FieldOrigin::Default);
        let mut emissive = ([0.0, 0.0, 0.0], Vrml97FieldOrigin::Default);
        let mut shininess = (0.2, Vrml97FieldOrigin::Default);
        let mut specular = ([0.0, 0.0, 0.0], Vrml97FieldOrigin::Default);
        let mut transparency = (0.0, Vrml97FieldOrigin::Default);
        let mut cursor = index + 2;
        while cursor < end {
            let field =
                tokens[cursor]
                    .kind
                    .identifier()
                    .ok_or(Vrml97ProfileError::MalformedMaterial {
                        token_index: cursor,
                        reason: "expected field name",
                    })?;
            match field {
                "ambientIntensity" => {
                    ensure_material_unset(ambient.1, field, cursor)?;
                    ambient = (
                        material_scalar(tokens, cursor + 1, "ambientIntensity", cursor)?,
                        Vrml97FieldOrigin::Explicit,
                    );
                    cursor += 2;
                }
                "diffuseColor" => {
                    ensure_material_unset(diffuse.1, field, cursor)?;
                    diffuse = (
                        material_color(tokens, cursor + 1, "diffuseColor", cursor)?,
                        Vrml97FieldOrigin::Explicit,
                    );
                    cursor += 4;
                }
                "emissiveColor" => {
                    ensure_material_unset(emissive.1, field, cursor)?;
                    emissive = (
                        material_color(tokens, cursor + 1, "emissiveColor", cursor)?,
                        Vrml97FieldOrigin::Explicit,
                    );
                    cursor += 4;
                }
                "shininess" => {
                    ensure_material_unset(shininess.1, field, cursor)?;
                    shininess = (
                        material_scalar(tokens, cursor + 1, "shininess", cursor)?,
                        Vrml97FieldOrigin::Explicit,
                    );
                    cursor += 2;
                }
                "specularColor" => {
                    ensure_material_unset(specular.1, field, cursor)?;
                    specular = (
                        material_color(tokens, cursor + 1, "specularColor", cursor)?,
                        Vrml97FieldOrigin::Explicit,
                    );
                    cursor += 4;
                }
                "transparency" => {
                    ensure_material_unset(transparency.1, field, cursor)?;
                    transparency = (
                        material_scalar(tokens, cursor + 1, "transparency", cursor)?,
                        Vrml97FieldOrigin::Explicit,
                    );
                    cursor += 2;
                }
                _ => {
                    return Err(Vrml97ProfileError::UnsupportedMaterialField {
                        field: field.to_owned(),
                        token_index: cursor,
                    });
                }
            }
        }
        observations.push(Vrml97MaterialObservation {
            ambient_intensity: ambient.0,
            ambient_intensity_origin: ambient.1,
            diffuse_color: diffuse.0,
            diffuse_color_origin: diffuse.1,
            emissive_color: emissive.0,
            emissive_color_origin: emissive.1,
            shininess: shininess.0,
            shininess_origin: shininess.1,
            specular_color: specular.0,
            specular_color_origin: specular.1,
            transparency: transparency.0,
            transparency_origin: transparency.1,
            span: Vrml97SourceSpan {
                start: token.span.start,
                end: tokens[end].span.end,
            },
            presentation_material_created: false,
        });
    }
    Ok(observations)
}

fn ensure_material_unset(
    origin: Vrml97FieldOrigin,
    _field: &str,
    token_index: usize,
) -> Result<(), Vrml97ProfileError> {
    if origin == Vrml97FieldOrigin::Explicit {
        return Err(Vrml97ProfileError::MalformedMaterial {
            token_index,
            reason: "duplicate material field",
        });
    }
    Ok(())
}

fn material_scalar(
    tokens: &[Vrml97Token],
    index: usize,
    field: &'static str,
    field_token_index: usize,
) -> Result<f64, Vrml97ProfileError> {
    let value = material_number(tokens, index, field_token_index)?;
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(Vrml97ProfileError::InvalidMaterialValue {
            field,
            token_index: field_token_index,
        });
    }
    Ok(value)
}

fn material_color(
    tokens: &[Vrml97Token],
    start: usize,
    field: &'static str,
    field_token_index: usize,
) -> Result<[f64; 3], Vrml97ProfileError> {
    let values = [
        material_number(tokens, start, field_token_index)?,
        material_number(tokens, start + 1, field_token_index)?,
        material_number(tokens, start + 2, field_token_index)?,
    ];
    if values
        .iter()
        .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
    {
        return Err(Vrml97ProfileError::InvalidMaterialValue {
            field,
            token_index: field_token_index,
        });
    }
    Ok(values)
}

fn material_number(
    tokens: &[Vrml97Token],
    index: usize,
    field_token_index: usize,
) -> Result<f64, Vrml97ProfileError> {
    match tokens.get(index).map(|token| &token.kind) {
        Some(Vrml97TokenKind::Integer(value)) => Ok(*value as f64),
        Some(Vrml97TokenKind::Float(value)) => Ok(*value),
        _ => Err(Vrml97ProfileError::MalformedMaterial {
            token_index: field_token_index,
            reason: "material field requires numeric components",
        }),
    }
}

fn image_texture_url_array(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
) -> Result<(Vec<String>, usize), Vrml97ProfileError> {
    if !matches!(
        tokens.get(start).map(|token| &token.kind),
        Some(Vrml97TokenKind::LeftBracket)
    ) {
        return Err(Vrml97ProfileError::MalformedImageTexture {
            token_index: field_token_index,
            reason: "url requires a bracketed string array",
        });
    }
    let end = matching_bracket(tokens, start).ok_or(Vrml97ProfileError::MalformedImageTexture {
        token_index: field_token_index,
        reason: "url array is missing its closing bracket",
    })?;
    let mut urls = Vec::new();
    for token in &tokens[start + 1..end] {
        match &token.kind {
            Vrml97TokenKind::String(value) => urls.push(value.clone()),
            Vrml97TokenKind::Comma => {}
            _ => {
                return Err(Vrml97ProfileError::MalformedImageTexture {
                    token_index: field_token_index,
                    reason: "url array must contain only strings",
                });
            }
        }
    }
    Ok((urls, end + 1))
}

fn image_texture_bool(
    tokens: &[Vrml97Token],
    index: usize,
    field_token_index: usize,
) -> Result<bool, Vrml97ProfileError> {
    match tokens.get(index).map(|token| &token.kind) {
        Some(Vrml97TokenKind::True) => Ok(true),
        Some(Vrml97TokenKind::False) => Ok(false),
        _ => Err(Vrml97ProfileError::MalformedImageTexture {
            token_index: field_token_index,
            reason: "repeat fields require TRUE or FALSE",
        }),
    }
}

fn number_at(
    tokens: &[Vrml97Token],
    index: usize,
    box_token_index: usize,
) -> Result<f64, Vrml97ProfileError> {
    match tokens.get(index).map(|token| &token.kind) {
        Some(Vrml97TokenKind::Integer(value)) => Ok(*value as f64),
        Some(Vrml97TokenKind::Float(value)) => Ok(*value),
        _ => Err(Vrml97ProfileError::MalformedBox {
            token_index: box_token_index,
            reason: "size requires three numeric components",
        }),
    }
}

fn transform_number_at(
    tokens: &[Vrml97Token],
    index: usize,
    transform_token_index: usize,
) -> Result<f64, Vrml97ProfileError> {
    match tokens.get(index).map(|token| &token.kind) {
        Some(Vrml97TokenKind::Integer(value)) => Ok(*value as f64),
        Some(Vrml97TokenKind::Float(value)) => Ok(*value),
        _ => Err(Vrml97ProfileError::MalformedTransform {
            token_index: transform_token_index,
            reason: "translation requires three numeric components",
        }),
    }
}

fn interpolator_number_array(
    tokens: &[Vrml97Token],
    start: usize,
    interpolator_token_index: usize,
) -> Result<(Vec<f64>, usize), Vrml97ProfileError> {
    if !matches!(
        tokens.get(start).map(|token| &token.kind),
        Some(Vrml97TokenKind::LeftBracket)
    ) {
        return Err(Vrml97ProfileError::MalformedPositionInterpolator {
            token_index: interpolator_token_index,
            reason: "interpolator sample fields require bracketed arrays",
        });
    }
    let end = matching_bracket(tokens, start).ok_or(
        Vrml97ProfileError::MalformedPositionInterpolator {
            token_index: interpolator_token_index,
            reason: "interpolator sample array is missing its closing bracket",
        },
    )?;
    let mut values = Vec::new();
    for token in &tokens[start + 1..end] {
        match &token.kind {
            Vrml97TokenKind::Integer(value) => values.push(*value as f64),
            Vrml97TokenKind::Float(value) => values.push(*value),
            Vrml97TokenKind::Comma => {}
            _ => {
                return Err(Vrml97ProfileError::MalformedPositionInterpolator {
                    token_index: interpolator_token_index,
                    reason: "interpolator sample arrays must contain only finite numbers",
                });
            }
        }
    }
    Ok((values, end + 1))
}

fn indexed_face_set_integer_array(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
) -> Result<(Vec<i64>, usize), Vrml97ProfileError> {
    let end = indexed_face_set_array_end(tokens, start, field_token_index)?;
    let mut values = Vec::new();
    for token in &tokens[start + 1..end] {
        match token.kind {
            Vrml97TokenKind::Integer(value) => values.push(value),
            Vrml97TokenKind::Comma => {}
            _ => {
                return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                    token_index: field_token_index,
                    reason: "coordIndex must contain only integer values",
                });
            }
        }
    }
    Ok((values, end + 1))
}

fn indexed_face_set_number_array(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
) -> Result<(Vec<f64>, usize), Vrml97ProfileError> {
    let end = indexed_face_set_array_end(tokens, start, field_token_index)?;
    let mut values = Vec::new();
    for token in &tokens[start + 1..end] {
        match token.kind {
            Vrml97TokenKind::Integer(value) => values.push(value as f64),
            Vrml97TokenKind::Float(value) => values.push(value),
            Vrml97TokenKind::Comma => {}
            _ => {
                return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
                    token_index: field_token_index,
                    reason: "Coordinate.point must contain only finite numeric values",
                });
            }
        }
    }
    Ok((values, end + 1))
}

fn indexed_face_set_array_end(
    tokens: &[Vrml97Token],
    start: usize,
    field_token_index: usize,
) -> Result<usize, Vrml97ProfileError> {
    if !matches!(
        tokens.get(start).map(|token| &token.kind),
        Some(Vrml97TokenKind::LeftBracket)
    ) {
        return Err(Vrml97ProfileError::MalformedIndexedFaceSet {
            token_index: field_token_index,
            reason: "selected IndexedFaceSet fields require bracketed arrays",
        });
    }
    matching_bracket(tokens, start).ok_or(Vrml97ProfileError::MalformedIndexedFaceSet {
        token_index: field_token_index,
        reason: "IndexedFaceSet array is missing its closing bracket",
    })
}

fn matching_brace(tokens: &[Vrml97Token], start: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().skip(start) {
        match token.kind {
            Vrml97TokenKind::LeftBrace => depth += 1,
            Vrml97TokenKind::RightBrace => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn matching_bracket(tokens: &[Vrml97Token], start: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().skip(start) {
        match token.kind {
            Vrml97TokenKind::LeftBracket => depth += 1,
            Vrml97TokenKind::RightBracket => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::{decode_vrml97, decode_vrml97_file, Vrml97DecodeLimits};

    fn boxes(source: &str) -> Result<Vec<Vrml97BoxObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_boxes(&document)
    }

    fn transforms(source: &str) -> Result<Vec<Vrml97TransformObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_transforms(&document)
    }

    fn position_interpolators(
        source: &str,
    ) -> Result<Vec<Vrml97PositionInterpolatorObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_position_interpolators(&document)
    }

    fn indexed_face_sets(
        source: &str,
    ) -> Result<Vec<Vrml97IndexedFaceSetObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_indexed_face_sets(&document)
    }

    fn indexed_face_set_attributes(
        source: &str,
    ) -> Result<Vec<Vrml97IndexedFaceSetAttributeObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_indexed_face_set_attributes(&document)
    }

    fn image_textures(
        source: &str,
    ) -> Result<Vec<Vrml97ImageTextureObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_image_textures(&document)
    }

    fn materials(source: &str) -> Result<Vec<Vrml97MaterialObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_materials(&document)
    }

    fn indexed_line_sets(
        source: &str,
    ) -> Result<Vec<Vrml97IndexedLineSetObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_indexed_line_sets(&document)
    }

    fn point_sets(source: &str) -> Result<Vec<Vrml97PointSetObservation>, Vrml97ProfileError> {
        let document = decode_vrml97(source.as_bytes(), Vrml97DecodeLimits::default()).unwrap();
        observe_vrml97_point_sets(&document)
    }

    #[test]
    fn omitted_box_size_resolves_to_normative_default() {
        let observations = boxes("#VRML V2.0 utf8\nShape { geometry Box { } }\n").unwrap();
        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].size, [2.0, 2.0, 2.0]);
        assert_eq!(observations[0].size_origin, Vrml97FieldOrigin::Default);
    }

    #[test]
    fn explicit_box_size_is_retained_and_attributed() {
        let observations = boxes("#VRML V2.0 utf8\nBox { size 1 2.5 3 }\n").unwrap();
        assert_eq!(observations[0].size, [1.0, 2.5, 3.0]);
        assert_eq!(observations[0].size_origin, Vrml97FieldOrigin::Explicit);
    }

    #[test]
    fn invalid_or_unknown_box_fields_reject_without_geometry() {
        assert!(matches!(
            boxes("#VRML V2.0 utf8\nBox { size 1 0 3 }\n"),
            Err(Vrml97ProfileError::InvalidBoxSize { .. })
        ));
        assert!(matches!(
            boxes("#VRML V2.0 utf8\nBox { mystery 1 }\n"),
            Err(Vrml97ProfileError::UnsupportedBoxField { .. })
        ));
    }

    #[test]
    fn selected_default_box_fixture_uses_the_normative_default() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/Geometry/Box/default_box.wrl",
        );
        let document = decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let observations = observe_vrml97_boxes(&document).unwrap();
        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].size, [2.0, 2.0, 2.0]);
        assert_eq!(observations[0].size_origin, Vrml97FieldOrigin::Default);
    }

    #[test]
    fn transform_translation_distinguishes_default_and_explicit_values() {
        let default = transforms("#VRML V2.0 utf8\nTransform { children [ ] }\n").unwrap();
        assert_eq!(default[0].translation, [0.0, 0.0, 0.0]);
        assert_eq!(default[0].translation_origin, Vrml97FieldOrigin::Default);

        let explicit =
            transforms("#VRML V2.0 utf8\nTransform { translation -4 2.5 0 children [ ] }\n")
                .unwrap();
        assert_eq!(explicit[0].translation, [-4.0, 2.5, 0.0]);
        assert_eq!(explicit[0].translation_origin, Vrml97FieldOrigin::Explicit);
    }

    #[test]
    fn unsupported_or_duplicate_transform_fields_reject() {
        assert!(matches!(
            transforms("#VRML V2.0 utf8\nTransform { rotation 0 1 0 1 }\n"),
            Err(Vrml97ProfileError::UnsupportedTransformField { .. })
        ));
        assert!(matches!(
            transforms("#VRML V2.0 utf8\nTransform { translation 0 0 0 translation 1 0 0 }\n"),
            Err(Vrml97ProfileError::MalformedTransform { .. })
        ));
    }

    #[test]
    fn selected_translation_fixture_retains_all_nine_authored_values() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/GroupingNodes/Transform/test_translationX.wrl",
        );
        let document = decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let observations = observe_vrml97_transforms(&document).unwrap();
        assert_eq!(observations.len(), 9);
        assert_eq!(
            observations
                .iter()
                .map(|observation| observation.translation)
                .collect::<Vec<_>>(),
            vec![
                [-4.0, 0.0, 0.0],
                [-2.8, 0.0, 0.0],
                [-1.6, 0.0, 0.0],
                [-0.4, 0.0, 0.0],
                [0.8, 0.0, 0.0],
                [2.0, 0.0, 0.0],
                [3.2, 0.0, 0.0],
                [4.4, 0.0, 0.0],
                [5.6, 0.0, 0.0],
            ]
        );
        assert!(observations
            .iter()
            .all(|observation| observation.translation_origin == Vrml97FieldOrigin::Explicit));
    }

    #[test]
    fn position_interpolator_retains_samples_without_evaluation() {
        let observations = position_interpolators(
            "#VRML V2.0 utf8\nPositionInterpolator { key [ 0, 0.5, 0.5, 1 ] keyValue [ 0 0 0, 1 0 0, 2 0 0, 3 0 0 ] }\n",
        )
        .unwrap();
        assert_eq!(observations[0].keys, [0.0, 0.5, 0.5, 1.0]);
        assert_eq!(observations[0].key_values.len(), 4);
        assert!(!observations[0].evaluated);
    }

    #[test]
    fn position_interpolator_rejects_invalid_keys_and_cardinality() {
        assert!(matches!(
            position_interpolators(
                "#VRML V2.0 utf8\nPositionInterpolator { key [ 0 0.75 0.5 ] keyValue [ 0 0 0 1 0 0 2 0 0 ] }\n"
            ),
            Err(Vrml97ProfileError::InvalidInterpolatorKeys { .. })
        ));
        assert!(matches!(
            position_interpolators(
                "#VRML V2.0 utf8\nPositionInterpolator { key [ 0 1 ] keyValue [ 0 0 0 ] }\n"
            ),
            Err(Vrml97ProfileError::PositionInterpolatorCardinality { .. })
        ));
    }

    #[test]
    fn selected_position_interpolator_retains_thirteen_source_samples() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/Interpolators/PositionInterpolator/simple.wrl",
        );
        let document = decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let observations = observe_vrml97_position_interpolators(&document).unwrap();
        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].keys.len(), 13);
        assert_eq!(observations[0].key_values.len(), 13);
        assert_eq!(observations[0].keys.first(), Some(&0.0));
        assert_eq!(observations[0].keys.last(), Some(&0.96));
        assert_eq!(observations[0].key_values.first(), Some(&[0.0, 0.0, 0.0]));
        assert_eq!(observations[0].key_values.last(), Some(&[0.0, 0.0, 0.0]));
        assert!(!observations[0].evaluated);
    }

    #[test]
    fn indexed_face_set_preserves_source_indices_and_contours_without_triangles() {
        let observations = indexed_face_sets(
            "#VRML V2.0 utf8\nIndexedFaceSet { coordIndex [ 0 1 2 -1 2 1 3 ] coord Coordinate { point [ 0 0 0 1 0 0 0 1 0 1 1 0 ] } }\n",
        )
        .unwrap();
        assert_eq!(observations[0].coord_indices, [0, 1, 2, -1, 2, 1, 3]);
        assert_eq!(observations[0].contours, [vec![0, 1, 2], vec![2, 1, 3]]);
        assert_eq!(observations[0].points.len(), 4);
        assert!(!observations[0].triangulated);
    }

    #[test]
    fn indexed_face_set_rejects_bad_point_grouping_and_indices() {
        assert!(matches!(
            indexed_face_sets(
                "#VRML V2.0 utf8\nIndexedFaceSet { coordIndex [ 0 ] coord Coordinate { point [ 0 0 ] } }\n"
            ),
            Err(Vrml97ProfileError::MalformedIndexedFaceSet { .. })
        ));
        assert!(matches!(
            indexed_face_sets(
                "#VRML V2.0 utf8\nIndexedFaceSet { coordIndex [ 0 1 3 -1 ] coord Coordinate { point [ 0 0 0 1 0 0 0 1 0 ] } }\n"
            ),
            Err(Vrml97ProfileError::InvalidCoordinateIndex { .. })
        ));
        assert!(matches!(
            indexed_face_sets(
                "#VRML V2.0 utf8\nIndexedFaceSet { coordIndex [ 0 -2 -1 ] coord Coordinate { point [ 0 0 0 ] } }\n"
            ),
            Err(Vrml97ProfileError::InvalidCoordinateIndex { .. })
        ));
    }

    #[test]
    fn selected_indexed_face_set_retains_eight_points_and_five_contours() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/Geometry/IndexedFaceSet/default_faceset.wrl",
        );
        let document = decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let observations = observe_vrml97_indexed_face_sets(&document).unwrap();
        assert_eq!(observations.len(), 1);
        assert_eq!(observations[0].points.len(), 8);
        assert_eq!(observations[0].contours.len(), 5);
        assert_eq!(observations[0].coord_indices.len(), 25);
        assert!(observations[0]
            .contours
            .iter()
            .all(|contour| contour.len() == 4));
        assert!(!observations[0].triangulated);
    }

    #[test]
    fn indexed_face_set_attributes_retain_defaults_without_binding() {
        let observations = indexed_face_set_attributes(
            "#VRML V2.0 utf8\nIndexedFaceSet { coordIndex [ 0 1 2 -1 ] color Color { color [ 1 0 0 0 1 0 0 0 1 ] } coord Coordinate { point [ 0 0 0 1 0 0 0 1 0 ] } normal Normal { vector [ 0 0 1 0 0 1 0 0 1 ] } }\n",
        )
        .unwrap();
        let observation = &observations[0];
        assert_eq!(observation.colors.len(), 3);
        assert_eq!(observation.normals.len(), 3);
        assert!(observation.color_per_vertex);
        assert_eq!(
            observation.color_per_vertex_origin,
            Vrml97FieldOrigin::Default
        );
        assert!(observation.normal_per_vertex);
        assert_eq!(
            observation.normal_per_vertex_origin,
            Vrml97FieldOrigin::Default
        );
        assert_eq!(observation.crease_angle, 0.0);
        assert!(!observation.attribute_binding_applied);
        assert!(!observation.topology.triangulated);
    }

    #[test]
    fn indexed_face_set_attributes_reject_bad_values_and_unselected_binding_fields() {
        assert!(matches!(
            indexed_face_set_attributes(
                "#VRML V2.0 utf8\nIndexedFaceSet { color Color { color [ 1.1 0 0 ] } }\n"
            ),
            Err(Vrml97ProfileError::InvalidIndexedFaceSetAttribute { .. })
        ));
        assert!(matches!(
            indexed_face_set_attributes("#VRML V2.0 utf8\nIndexedFaceSet { creaseAngle 4 }\n"),
            Err(Vrml97ProfileError::InvalidIndexedFaceSetAttribute { .. })
        ));
        assert!(matches!(
            indexed_face_set_attributes(
                "#VRML V2.0 utf8\nIndexedFaceSet { colorPerVertex FALSE }\n"
            ),
            Err(Vrml97ProfileError::UnsupportedIndexedFaceSetField { .. })
        ));
    }

    #[test]
    fn selected_color_and_normal_witnesses_retain_arrays_without_binding() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/GeometricProperties",
        );
        let color_document = decode_vrml97_file(
            root.join("Color/multicolor_indexedfaceset_vertices.wrl"),
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        let color = observe_vrml97_indexed_face_set_attributes(&color_document).unwrap();
        assert_eq!(color.len(), 1);
        assert_eq!(color[0].topology.points.len(), 8);
        assert_eq!(color[0].topology.contours.len(), 6);
        assert_eq!(color[0].colors.len(), 8);
        assert!(color[0].normals.is_empty());
        assert!(color[0].color_per_vertex);
        assert!(!color[0].attribute_binding_applied);

        let normal_document = decode_vrml97_file(
            root.join("Normal/single_faceset_vertex_normals.wrl"),
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        let normal = observe_vrml97_indexed_face_set_attributes(&normal_document).unwrap();
        assert_eq!(normal.len(), 1);
        assert_eq!(normal[0].topology.points.len(), 8);
        assert_eq!(normal[0].topology.contours.len(), 6);
        assert_eq!(normal[0].normals.len(), 8);
        assert!(normal[0].colors.is_empty());
        assert_eq!(normal[0].crease_angle, 0.5);
        assert_eq!(normal[0].crease_angle_origin, Vrml97FieldOrigin::Explicit);
        assert!(normal[0].normal_per_vertex);
        assert!(!normal[0].attribute_binding_applied);
    }

    #[test]
    fn image_texture_retains_ordered_urls_without_resolution() {
        let observations = image_textures(
            "#VRML V2.0 utf8\nImageTexture { url [ \"local.png\", \"https://example.invalid/fallback.png\" ] repeatS FALSE repeatT TRUE }\n",
        )
        .unwrap();
        assert_eq!(
            observations[0].urls,
            ["local.png", "https://example.invalid/fallback.png"]
        );
        assert!(!observations[0].repeat_s);
        assert_eq!(observations[0].repeat_s_origin, Vrml97FieldOrigin::Explicit);
        assert!(observations[0].repeat_t);
        assert_eq!(observations[0].repeat_t_origin, Vrml97FieldOrigin::Explicit);
        assert!(!observations[0].resource_resolution_attempted);
    }

    #[test]
    fn image_texture_defaults_repeat_and_rejects_malformed_fields() {
        let observations = image_textures("#VRML V2.0 utf8\nImageTexture { url [ ] }\n").unwrap();
        assert!(observations[0].repeat_s);
        assert_eq!(observations[0].repeat_s_origin, Vrml97FieldOrigin::Default);
        assert!(observations[0].repeat_t);
        assert_eq!(observations[0].repeat_t_origin, Vrml97FieldOrigin::Default);
        assert!(matches!(
            image_textures("#VRML V2.0 utf8\nImageTexture { url [ 1 ] }\n"),
            Err(Vrml97ProfileError::MalformedImageTexture { .. })
        ));
        assert!(matches!(
            image_textures("#VRML V2.0 utf8\nImageTexture { repeatS MAYBE }\n"),
            Err(Vrml97ProfileError::MalformedImageTexture { .. })
        ));
        assert!(matches!(
            image_textures("#VRML V2.0 utf8\nImageTexture { mystery TRUE }\n"),
            Err(Vrml97ProfileError::UnsupportedImageTextureField { .. })
        ));
    }

    #[test]
    fn selected_image_texture_retains_both_alternatives_and_repeat_flags() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/GeometricProperties/TextureCoordinate/indexedfaceset_imagetexture_entire.wrl",
        );
        let document = decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let observations = observe_vrml97_image_textures(&document).unwrap();
        assert_eq!(observations.len(), 1);
        assert_eq!(
            observations[0].urls,
            [
                "../../vts.jpg",
                "https://www.web3d.org/x3d/content/examples/ConformanceNist/vts.jpg",
            ]
        );
        assert!(!observations[0].repeat_s);
        assert!(!observations[0].repeat_t);
        assert_eq!(observations[0].repeat_s_origin, Vrml97FieldOrigin::Explicit);
        assert_eq!(observations[0].repeat_t_origin, Vrml97FieldOrigin::Explicit);
        assert!(!observations[0].resource_resolution_attempted);
    }

    #[test]
    fn material_defaults_and_explicit_values_remain_source_observations() {
        let defaults = materials("#VRML V2.0 utf8\nMaterial { }\n").unwrap();
        assert_eq!(defaults[0].ambient_intensity, 0.2);
        assert_eq!(defaults[0].diffuse_color, [0.8, 0.8, 0.8]);
        assert_eq!(defaults[0].emissive_color, [0.0, 0.0, 0.0]);
        assert_eq!(defaults[0].shininess, 0.2);
        assert_eq!(defaults[0].specular_color, [0.0, 0.0, 0.0]);
        assert_eq!(defaults[0].transparency, 0.0);
        assert_eq!(defaults[0].diffuse_color_origin, Vrml97FieldOrigin::Default);
        assert!(!defaults[0].presentation_material_created);

        let explicit = materials(
            "#VRML V2.0 utf8\nMaterial { ambientIntensity 0.1 diffuseColor 1 0.5 0 emissiveColor 0 0.1 0.2 shininess 1 specularColor 0.2 0.3 0.4 transparency 0.75 }\n",
        )
        .unwrap();
        assert_eq!(explicit[0].diffuse_color, [1.0, 0.5, 0.0]);
        assert_eq!(explicit[0].transparency, 0.75);
        assert_eq!(explicit[0].transparency_origin, Vrml97FieldOrigin::Explicit);
        assert!(!explicit[0].presentation_material_created);
    }

    #[test]
    fn material_rejects_out_of_range_duplicate_and_unknown_fields() {
        assert!(matches!(
            materials("#VRML V2.0 utf8\nMaterial { diffuseColor 1.1 0 0 }\n"),
            Err(Vrml97ProfileError::InvalidMaterialValue { .. })
        ));
        assert!(matches!(
            materials("#VRML V2.0 utf8\nMaterial { shininess 0.2 shininess 0.3 }\n"),
            Err(Vrml97ProfileError::MalformedMaterial { .. })
        ));
        assert!(matches!(
            materials("#VRML V2.0 utf8\nMaterial { metallic 1 }\n"),
            Err(Vrml97ProfileError::UnsupportedMaterialField { .. })
        ));
    }

    #[test]
    fn selected_material_fixture_retains_all_three_field_sets_without_lowering() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/Appearance/Appearance/material.wrl",
        );
        let document = decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let observations = observe_vrml97_materials(&document).unwrap();
        assert_eq!(observations.len(), 3);
        assert_eq!(observations[0].diffuse_color, [0.748016, 0.0, 0.0400871]);
        assert_eq!(observations[1].shininess, 1.0);
        assert_eq!(observations[1].specular_color, [0.89697; 3]);
        assert_eq!(observations[1].transparency, 0.574468);
        assert_eq!(
            observations[2].emissive_color,
            [0.957447, 0.916761, 0.102624]
        );
        assert!(observations
            .iter()
            .all(|observation| !observation.presentation_material_created));
    }

    #[test]
    fn open_line_and_point_topology_remain_unrealized() {
        let lines = indexed_line_sets(
            "#VRML V2.0 utf8\nIndexedLineSet { coordIndex [ 0 1 -1 1 2 ] coord Coordinate { point [ 0 0 0 1 0 0 1 1 0 ] } }\n",
        )
        .unwrap();
        assert_eq!(lines[0].polylines, [vec![0, 1], vec![1, 2]]);
        assert!(!lines[0].presentation_lines_created);

        let points = point_sets(
            "#VRML V2.0 utf8\nPointSet { coord Coordinate { point [ 0 0 0 1 2 3 ] } }\n",
        )
        .unwrap();
        assert_eq!(points[0].points, [[0.0, 0.0, 0.0], [1.0, 2.0, 3.0]]);
        assert!(!points[0].presentation_points_created);
    }

    #[test]
    fn point_topology_rejects_bad_tuples_indices_and_unknown_fields() {
        assert!(matches!(
            point_sets("#VRML V2.0 utf8\nPointSet { coord Coordinate { point [ 0 0 ] } }\n"),
            Err(Vrml97ProfileError::MalformedPointTopology { .. })
        ));
        assert!(matches!(
            indexed_line_sets("#VRML V2.0 utf8\nIndexedLineSet { coordIndex [ 0 2 ] coord Coordinate { point [ 0 0 0 ] } }\n"),
            Err(Vrml97ProfileError::InvalidLineCoordinateIndex { .. })
        ));
        assert!(matches!(
            point_sets("#VRML V2.0 utf8\nPointSet { color NULL }\n"),
            Err(Vrml97ProfileError::UnsupportedPointTopologyField { .. })
        ));
    }

    #[test]
    fn selected_open_line_and_point_witnesses_retain_complete_coordinate_topology() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/Appearance/Material",
        );
        let line_document = decode_vrml97_file(
            root.join("indexedlineset.wrl"),
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        let lines = observe_vrml97_indexed_line_sets(&line_document).unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].points.len(), 102);
        assert_eq!(lines[0].coord_indices.len(), 800);
        assert_eq!(lines[0].polylines.len(), 200);
        assert!(lines[0].polylines.iter().all(|line| line.len() == 3));
        assert!(!lines[0].presentation_lines_created);

        let point_document =
            decode_vrml97_file(root.join("pointset.wrl"), Vrml97DecodeLimits::default()).unwrap();
        let points = observe_vrml97_point_sets(&point_document).unwrap();
        assert_eq!(points.len(), 1);
        assert_eq!(points[0].points.len(), 102);
        assert!(!points[0].presentation_points_created);
    }

    #[test]
    fn script_payload_is_visible_but_never_executed_or_resolved() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../../third-party/fixtures/vrml97-corpus/tokimu-reduced-diagnostics/unsupported-script-retained.wrl",
        );
        let document = decode_vrml97_file(path, Vrml97DecodeLimits::default()).unwrap();
        let scripts = observe_vrml97_scripts(&document).unwrap();

        assert_eq!(scripts.len(), 1);
        assert_eq!(scripts[0].string_literals.len(), 1);
        assert!(scripts[0].string_literals[0].starts_with("javascript:"));
        assert!(scripts[0].body_token_count > 0);
        assert!(!scripts[0].executed);
        assert!(!scripts[0].resource_resolution_attempted);
    }

    #[test]
    fn non_node_script_identifier_does_not_invent_behavior() {
        let document = decode_vrml97(
            b"#VRML V2.0 utf8\nShape { Script NULL }\n",
            Vrml97DecodeLimits::default(),
        )
        .unwrap();
        assert!(observe_vrml97_scripts(&document).unwrap().is_empty());
    }
}
