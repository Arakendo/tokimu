//! Corpus-private material and texture semantic evidence.
//!
//! Nothing in this crate is a stable Tokimu material, asset, or renderer API.

use std::{collections::HashSet, path::Path};

use thiserror::Error;

pub const OBSERVATION_SCHEMA: u32 = 1;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum WorkingColorSpace {
    LinearSrgbD65,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TextureInterpretation {
    ColorSrgb,
    LinearData,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ChannelMapping {
    Rgba,
    Red,
    Green,
    Blue,
    Alpha,
    NormalRgb,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TextureProvenanceKind {
    Imported,
    Generated,
    Painted,
    Packed,
    Baked,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextureProvenance {
    pub kind: TextureProvenanceKind,
    pub locator: String,
}

impl TextureProvenance {
    pub fn imported_repository_path(locator: impl Into<String>) -> Result<Self, StudyError> {
        let locator = locator.into();
        validate_identifier("provenance locator", &locator)?;
        if Path::new(&locator).is_absolute()
            || locator.starts_with(['/', '\\'])
            || locator.as_bytes().get(1) == Some(&b':')
            || locator
                .split(['/', '\\'])
                .any(|component| component == "..")
        {
            return Err(StudyError::MachineSpecificProvenance { locator });
        }
        Ok(Self {
            kind: TextureProvenanceKind::Imported,
            locator,
        })
    }

    pub fn generated(label: impl Into<String>) -> Result<Self, StudyError> {
        let locator = label.into();
        validate_identifier("provenance label", &locator)?;
        Ok(Self {
            kind: TextureProvenanceKind::Generated,
            locator,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageContentObservation {
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub rgba8_fingerprint: String,
}

impl ImageContentObservation {
    pub fn from_rgba8(width: u32, height: u32, rgba8: &[u8]) -> Result<Self, StudyError> {
        if width == 0 || height == 0 {
            return Err(StudyError::ZeroImageDimensions);
        }
        let expected = usize::try_from(width)
            .ok()
            .and_then(|width| {
                usize::try_from(height)
                    .ok()
                    .and_then(|height| width.checked_mul(height))
            })
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or(StudyError::ImageSizeOverflow)?;
        if rgba8.len() != expected {
            return Err(StudyError::InvalidRgba8Length {
                expected,
                actual: rgba8.len(),
            });
        }

        let mut hasher = blake3::Hasher::new();
        hasher.update(b"material-texture-study-rgba8-v1\0");
        hasher.update(&width.to_le_bytes());
        hasher.update(&height.to_le_bytes());
        hasher.update(rgba8);
        let rgba8_fingerprint = hasher.finalize().to_hex().to_string();
        Ok(Self {
            id: format!("image-content:{rgba8_fingerprint}"),
            width,
            height,
            rgba8_fingerprint,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextureUseObservation {
    pub id: String,
    pub image_content_id: String,
    pub interpretation: TextureInterpretation,
    pub working_color_space: WorkingColorSpace,
    pub channel_mapping: ChannelMapping,
    pub uv_set: u32,
    pub provenance: TextureProvenance,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialFactors {
    pub base_color_linear: [f32; 4],
    pub metallic: f32,
    pub perceptual_roughness: f32,
}

impl MaterialFactors {
    pub fn new(
        base_color_linear: [f32; 4],
        metallic: f32,
        perceptual_roughness: f32,
    ) -> Result<Self, StudyError> {
        validate_unit_values("base colour", &base_color_linear)?;
        validate_unit_values("metallic", &[metallic])?;
        validate_unit_values("perceptual roughness", &[perceptual_roughness])?;
        Ok(Self {
            base_color_linear,
            metallic,
            perceptual_roughness,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaterialObservation {
    pub id: String,
    pub factors: MaterialFactors,
    pub texture_use_ids: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrimitiveMaterialAssignment {
    pub primitive_id: String,
    pub material_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaterialStudyObservation {
    pub schema: u32,
    pub working_color_space: WorkingColorSpace,
    pub images: Vec<ImageContentObservation>,
    pub texture_uses: Vec<TextureUseObservation>,
    pub materials: Vec<MaterialObservation>,
    pub assignments: Vec<PrimitiveMaterialAssignment>,
}

impl MaterialStudyObservation {
    pub fn validate(&self) -> Result<(), StudyError> {
        if self.schema != OBSERVATION_SCHEMA {
            return Err(StudyError::UnsupportedSchema(self.schema));
        }

        validate_unique(
            "image content",
            self.images.iter().map(|image| image.id.as_str()),
        )?;
        validate_unique(
            "texture use",
            self.texture_uses
                .iter()
                .map(|texture_use| texture_use.id.as_str()),
        )?;
        validate_unique(
            "material",
            self.materials.iter().map(|material| material.id.as_str()),
        )?;
        validate_unique(
            "primitive assignment",
            self.assignments
                .iter()
                .map(|assignment| assignment.primitive_id.as_str()),
        )?;

        let image_ids: HashSet<&str> = self.images.iter().map(|image| image.id.as_str()).collect();
        for image in &self.images {
            if image.width == 0 || image.height == 0 {
                return Err(StudyError::ZeroImageDimensions);
            }
            if image.rgba8_fingerprint.len() != 64
                || !image
                    .rgba8_fingerprint
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            {
                return Err(StudyError::InvalidImageFingerprint {
                    image_id: image.id.clone(),
                });
            }
            if image.id != format!("image-content:{}", image.rgba8_fingerprint) {
                return Err(StudyError::InvalidImageContentIdentity {
                    image_id: image.id.clone(),
                });
            }
        }
        for texture_use in &self.texture_uses {
            validate_identifier("texture use", &texture_use.id)?;
            validate_provenance(&texture_use.provenance)?;
            if texture_use.working_color_space != self.working_color_space {
                return Err(StudyError::WorkingColorSpaceMismatch {
                    texture_use_id: texture_use.id.clone(),
                });
            }
            if !image_ids.contains(texture_use.image_content_id.as_str()) {
                return Err(StudyError::MissingReference {
                    owner: texture_use.id.clone(),
                    target_kind: "image content",
                    target_id: texture_use.image_content_id.clone(),
                });
            }
        }

        let texture_use_ids: HashSet<&str> = self
            .texture_uses
            .iter()
            .map(|texture_use| texture_use.id.as_str())
            .collect();
        for material in &self.materials {
            validate_identifier("material", &material.id)?;
            MaterialFactors::new(
                material.factors.base_color_linear,
                material.factors.metallic,
                material.factors.perceptual_roughness,
            )?;
            for texture_use_id in &material.texture_use_ids {
                if !texture_use_ids.contains(texture_use_id.as_str()) {
                    return Err(StudyError::MissingReference {
                        owner: material.id.clone(),
                        target_kind: "texture use",
                        target_id: texture_use_id.clone(),
                    });
                }
            }
            validate_unique(
                "material texture use",
                material.texture_use_ids.iter().map(String::as_str),
            )?;
        }

        let material_ids: HashSet<&str> = self
            .materials
            .iter()
            .map(|material| material.id.as_str())
            .collect();
        for assignment in &self.assignments {
            validate_identifier("primitive", &assignment.primitive_id)?;
            if !material_ids.contains(assignment.material_id.as_str()) {
                return Err(StudyError::MissingReference {
                    owner: assignment.primitive_id.clone(),
                    target_kind: "material",
                    target_id: assignment.material_id.clone(),
                });
            }
        }
        Ok(())
    }

    /// A stable corpus fingerprint. Collection order is deliberately excluded.
    pub fn semantic_fingerprint(&self) -> Result<String, StudyError> {
        self.validate()?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"material-texture-study-observation-v1\0");
        hash_token(&mut hasher, &self.schema.to_string());
        hash_token(&mut hasher, working_space_token(self.working_color_space));

        let mut images: Vec<_> = self.images.iter().collect();
        images.sort_by_key(|image| &image.id);
        for image in images {
            hash_token(&mut hasher, "image");
            hash_token(&mut hasher, &image.id);
            hash_token(&mut hasher, &image.width.to_string());
            hash_token(&mut hasher, &image.height.to_string());
            hash_token(&mut hasher, &image.rgba8_fingerprint);
        }

        let mut texture_uses: Vec<_> = self.texture_uses.iter().collect();
        texture_uses.sort_by_key(|texture_use| &texture_use.id);
        for texture_use in texture_uses {
            hash_token(&mut hasher, "texture-use");
            hash_token(&mut hasher, &texture_use.id);
            hash_token(&mut hasher, &texture_use.image_content_id);
            hash_token(
                &mut hasher,
                texture_interpretation_token(texture_use.interpretation),
            );
            hash_token(
                &mut hasher,
                working_space_token(texture_use.working_color_space),
            );
            hash_token(
                &mut hasher,
                channel_mapping_token(texture_use.channel_mapping),
            );
            hash_token(&mut hasher, &texture_use.uv_set.to_string());
            hash_token(
                &mut hasher,
                provenance_kind_token(texture_use.provenance.kind),
            );
            hash_token(&mut hasher, &texture_use.provenance.locator);
        }

        let mut materials: Vec<_> = self.materials.iter().collect();
        materials.sort_by_key(|material| &material.id);
        for material in materials {
            hash_token(&mut hasher, "material");
            hash_token(&mut hasher, &material.id);
            for value in material.factors.base_color_linear {
                hash_f32(&mut hasher, value);
            }
            hash_f32(&mut hasher, material.factors.metallic);
            hash_f32(&mut hasher, material.factors.perceptual_roughness);
            let mut uses = material.texture_use_ids.clone();
            uses.sort();
            for texture_use_id in uses {
                hash_token(&mut hasher, &texture_use_id);
            }
        }

        let mut assignments: Vec<_> = self.assignments.iter().collect();
        assignments.sort_by_key(|assignment| &assignment.primitive_id);
        for assignment in assignments {
            hash_token(&mut hasher, "assignment");
            hash_token(&mut hasher, &assignment.primitive_id);
            hash_token(&mut hasher, &assignment.material_id);
        }

        Ok(hasher.finalize().to_hex().to_string())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectLightInput {
    pub material: MaterialFactors,
    /// Surface-to-light direction in the caller-resolved working space.
    pub light_direction: [f32; 3],
    /// Surface-to-view direction in the same working space.
    pub view_direction: [f32; 3],
    pub normal: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectLightSample {
    pub direct_linear_rgb: [f32; 3],
    pub unlit_linear_rgb: [f32; 3],
}

pub const DIELECTRIC_F0: f32 = 0.04;
pub const MIN_PERCEPTUAL_ROUGHNESS: f32 = 0.045;
pub const DENOMINATOR_EPSILON: f32 = 1.0e-6;

/// Evaluates the corpus profile documented in `DESIGN.md` under its fixed
/// unitless white directional light. Light colour and intensity are not
/// candidate inputs in this bounded profile.
pub fn direct_light_reference(input: DirectLightInput) -> Result<DirectLightSample, StudyError> {
    let material = MaterialFactors::new(
        input.material.base_color_linear,
        input.material.metallic,
        input.material.perceptual_roughness,
    )?;
    let n = normalize("normal", input.normal)?;
    let l = normalize("light direction", input.light_direction)?;
    let v = normalize("view direction", input.view_direction)?;
    let unlit_linear_rgb = [
        material.base_color_linear[0],
        material.base_color_linear[1],
        material.base_color_linear[2],
    ];
    let n_dot_l = dot(n, l).max(0.0);
    let n_dot_v = dot(n, v).max(0.0);
    if n_dot_l == 0.0 || n_dot_v == 0.0 {
        return Ok(DirectLightSample {
            direct_linear_rgb: [0.0; 3],
            unlit_linear_rgb,
        });
    }

    let h = normalize("half vector", add(l, v))?;
    let n_dot_h = dot(n, h).max(0.0);
    let v_dot_h = dot(v, h).clamp(0.0, 1.0);
    let roughness = material.perceptual_roughness.max(MIN_PERCEPTUAL_ROUGHNESS);
    let alpha = roughness * roughness;
    let alpha_squared = alpha * alpha;
    let d_base = n_dot_h * n_dot_h * (alpha_squared - 1.0) + 1.0;
    let distribution = alpha_squared / (std::f32::consts::PI * d_base * d_base);
    let geometry_k = (roughness + 1.0).powi(2) / 8.0;
    let geometry_view = schlick_ggx_geometry(n_dot_v, geometry_k);
    let geometry_light = schlick_ggx_geometry(n_dot_l, geometry_k);
    let geometry = geometry_view * geometry_light;
    let one_minus_cosine_fifth = (1.0 - v_dot_h).powi(5);

    let mut direct_linear_rgb = [0.0; 3];
    for (channel, output) in direct_linear_rgb.iter_mut().enumerate() {
        let base = material.base_color_linear[channel];
        let f0 = DIELECTRIC_F0 * (1.0 - material.metallic) + base * material.metallic;
        let fresnel = f0 + (1.0 - f0) * one_minus_cosine_fifth;
        let diffuse_weight = (1.0 - fresnel) * (1.0 - material.metallic);
        let diffuse = diffuse_weight * base / std::f32::consts::PI;
        let denominator = (4.0 * n_dot_v * n_dot_l).max(DENOMINATOR_EPSILON);
        let specular = distribution * geometry * fresnel / denominator;
        *output = (diffuse + specular) * n_dot_l;
    }

    Ok(DirectLightSample {
        direct_linear_rgb,
        unlit_linear_rgb,
    })
}

fn schlick_ggx_geometry(n_dot_direction: f32, k: f32) -> f32 {
    n_dot_direction / (n_dot_direction * (1.0 - k) + k)
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedMaterialCandidate {
    observation: MaterialStudyObservation,
    fingerprint: String,
}

impl PreparedMaterialCandidate {
    pub fn prepare(observation: MaterialStudyObservation) -> Result<Self, StudyError> {
        let fingerprint = observation.semantic_fingerprint()?;
        Ok(Self {
            observation,
            fingerprint,
        })
    }

    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }
}

#[derive(Clone, Debug, Default)]
pub struct MaterialStudySession {
    current: Option<PreparedMaterialCandidate>,
    revision: u64,
}

impl MaterialStudySession {
    pub fn commit(&mut self, candidate: PreparedMaterialCandidate) -> Result<u64, StudyError> {
        self.revision = self
            .revision
            .checked_add(1)
            .ok_or(StudyError::RevisionExhausted)?;
        self.current = Some(candidate);
        Ok(self.revision)
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn current_fingerprint(&self) -> Option<&str> {
        self.current
            .as_ref()
            .map(PreparedMaterialCandidate::fingerprint)
    }

    pub fn current_observation(&self) -> Option<&MaterialStudyObservation> {
        self.current
            .as_ref()
            .map(|candidate| &candidate.observation)
    }
}

#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum StudyError {
    #[error("image dimensions must be non-zero")]
    ZeroImageDimensions,
    #[error("image byte length calculation overflowed")]
    ImageSizeOverflow,
    #[error("RGBA8 image length is {actual}, expected {expected}")]
    InvalidRgba8Length { expected: usize, actual: usize },
    #[error("image `{image_id}` has an invalid lowercase BLAKE3 fingerprint")]
    InvalidImageFingerprint { image_id: String },
    #[error("image content identity `{image_id}` does not match its fingerprint")]
    InvalidImageContentIdentity { image_id: String },
    #[error("{kind} identity `{id}` is duplicated")]
    DuplicateIdentity { kind: &'static str, id: String },
    #[error("{field} must be non-empty and contain no control characters")]
    InvalidIdentifier { field: &'static str },
    #[error("machine-specific or parent-relative provenance is not allowed: `{locator}`")]
    MachineSpecificProvenance { locator: String },
    #[error("{owner} references missing {target_kind} `{target_id}`")]
    MissingReference {
        owner: String,
        target_kind: &'static str,
        target_id: String,
    },
    #[error("texture use `{texture_use_id}` declares a different working colour space")]
    WorkingColorSpaceMismatch { texture_use_id: String },
    #[error("{field} contains a non-finite or out-of-range value")]
    InvalidUnitValue { field: &'static str },
    #[error("{field} must be finite and non-zero")]
    InvalidDirection { field: &'static str },
    #[error("observation schema {0} is unsupported")]
    UnsupportedSchema(u32),
    #[error("material study revision space is exhausted")]
    RevisionExhausted,
}

fn validate_unique<'a>(
    kind: &'static str,
    identities: impl Iterator<Item = &'a str>,
) -> Result<(), StudyError> {
    let mut seen = HashSet::new();
    for identity in identities {
        validate_identifier(kind, identity)?;
        if !seen.insert(identity) {
            return Err(StudyError::DuplicateIdentity {
                kind,
                id: identity.to_owned(),
            });
        }
    }
    Ok(())
}

fn validate_identifier(field: &'static str, value: &str) -> Result<(), StudyError> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(StudyError::InvalidIdentifier { field });
    }
    Ok(())
}

fn validate_provenance(provenance: &TextureProvenance) -> Result<(), StudyError> {
    validate_identifier("provenance locator", &provenance.locator)?;
    if provenance.kind == TextureProvenanceKind::Imported
        && (Path::new(&provenance.locator).is_absolute()
            || provenance.locator.starts_with(['/', '\\'])
            || provenance.locator.as_bytes().get(1) == Some(&b':')
            || provenance
                .locator
                .split(['/', '\\'])
                .any(|component| component == ".."))
    {
        return Err(StudyError::MachineSpecificProvenance {
            locator: provenance.locator.clone(),
        });
    }
    Ok(())
}

fn validate_unit_values(field: &'static str, values: &[f32]) -> Result<(), StudyError> {
    if values
        .iter()
        .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
    {
        return Err(StudyError::InvalidUnitValue { field });
    }
    Ok(())
}

fn normalize(field: &'static str, vector: [f32; 3]) -> Result<[f32; 3], StudyError> {
    if vector.iter().any(|value| !value.is_finite()) {
        return Err(StudyError::InvalidDirection { field });
    }
    let length_squared = dot(vector, vector);
    if length_squared <= f32::EPSILON {
        return Err(StudyError::InvalidDirection { field });
    }
    let inverse_length = length_squared.sqrt().recip();
    Ok([
        vector[0] * inverse_length,
        vector[1] * inverse_length,
        vector[2] * inverse_length,
    ])
}

fn dot(left: [f32; 3], right: [f32; 3]) -> f32 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

fn add(left: [f32; 3], right: [f32; 3]) -> [f32; 3] {
    [left[0] + right[0], left[1] + right[1], left[2] + right[2]]
}

fn hash_token(hasher: &mut blake3::Hasher, token: &str) {
    hasher.update(&(token.len() as u64).to_le_bytes());
    hasher.update(token.as_bytes());
}

fn hash_f32(hasher: &mut blake3::Hasher, value: f32) {
    hasher.update(&value.to_bits().to_le_bytes());
}

fn working_space_token(value: WorkingColorSpace) -> &'static str {
    match value {
        WorkingColorSpace::LinearSrgbD65 => "linear-srgb-d65",
    }
}

fn texture_interpretation_token(value: TextureInterpretation) -> &'static str {
    match value {
        TextureInterpretation::ColorSrgb => "color-srgb",
        TextureInterpretation::LinearData => "linear-data",
    }
}

fn channel_mapping_token(value: ChannelMapping) -> &'static str {
    match value {
        ChannelMapping::Rgba => "rgba",
        ChannelMapping::Red => "red",
        ChannelMapping::Green => "green",
        ChannelMapping::Blue => "blue",
        ChannelMapping::Alpha => "alpha",
        ChannelMapping::NormalRgb => "normal-rgb",
    }
}

fn provenance_kind_token(value: TextureProvenanceKind) -> &'static str {
    match value {
        TextureProvenanceKind::Imported => "imported",
        TextureProvenanceKind::Generated => "generated",
        TextureProvenanceKind::Painted => "painted",
        TextureProvenanceKind::Packed => "packed",
        TextureProvenanceKind::Baked => "baked",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factors(metallic: f32, roughness: f32) -> MaterialFactors {
        MaterialFactors::new([0.8, 0.25, 0.1, 1.0], metallic, roughness).unwrap()
    }

    fn observation() -> MaterialStudyObservation {
        let pixels = [16, 32, 64, 255, 128, 96, 48, 255];
        let image = ImageContentObservation::from_rgba8(2, 1, &pixels).unwrap();
        let image_id = image.id.clone();
        let generated = TextureProvenance::generated("mvp0-same-content-witness").unwrap();
        MaterialStudyObservation {
            schema: OBSERVATION_SCHEMA,
            working_color_space: WorkingColorSpace::LinearSrgbD65,
            images: vec![image],
            texture_uses: vec![
                TextureUseObservation {
                    id: "texture-use:base-color".into(),
                    image_content_id: image_id.clone(),
                    interpretation: TextureInterpretation::ColorSrgb,
                    working_color_space: WorkingColorSpace::LinearSrgbD65,
                    channel_mapping: ChannelMapping::Rgba,
                    uv_set: 0,
                    provenance: generated.clone(),
                },
                TextureUseObservation {
                    id: "texture-use:linear-control".into(),
                    image_content_id: image_id,
                    interpretation: TextureInterpretation::LinearData,
                    working_color_space: WorkingColorSpace::LinearSrgbD65,
                    channel_mapping: ChannelMapping::Red,
                    uv_set: 1,
                    provenance: generated,
                },
            ],
            materials: vec![
                MaterialObservation {
                    id: "material:shared".into(),
                    factors: factors(0.0, 0.7),
                    texture_use_ids: vec!["texture-use:base-color".into()],
                },
                MaterialObservation {
                    id: "material:data-control".into(),
                    factors: factors(0.5, 0.4),
                    texture_use_ids: vec!["texture-use:linear-control".into()],
                },
            ],
            assignments: vec![
                PrimitiveMaterialAssignment {
                    primitive_id: "primitive:0".into(),
                    material_id: "material:shared".into(),
                },
                PrimitiveMaterialAssignment {
                    primitive_id: "primitive:1".into(),
                    material_id: "material:shared".into(),
                },
                PrimitiveMaterialAssignment {
                    primitive_id: "primitive:2".into(),
                    material_id: "material:data-control".into(),
                },
            ],
        }
    }

    #[test]
    fn identical_content_can_have_distinct_semantic_uses() {
        let observation = observation();
        observation.validate().unwrap();
        assert_eq!(observation.images.len(), 1);
        assert_eq!(
            observation.texture_uses[0].image_content_id,
            observation.texture_uses[1].image_content_id
        );
        assert_ne!(
            observation.texture_uses[0].interpretation,
            observation.texture_uses[1].interpretation
        );
    }

    #[test]
    fn semantic_fingerprint_ignores_collection_order() {
        let first = observation();
        let mut reordered = first.clone();
        reordered.texture_uses.reverse();
        reordered.materials.reverse();
        reordered.assignments.reverse();
        for material in &mut reordered.materials {
            material.texture_use_ids.reverse();
        }
        assert_eq!(
            first.semantic_fingerprint().unwrap(),
            reordered.semantic_fingerprint().unwrap()
        );
    }

    #[test]
    fn machine_specific_import_provenance_is_rejected() {
        let error = TextureProvenance::imported_repository_path(
            "F:/LocalSource/tokimu/third-party/example.png",
        )
        .unwrap_err();
        assert!(matches!(
            error,
            StudyError::MachineSpecificProvenance { .. }
        ));
        TextureProvenance::imported_repository_path("third-party/example.png").unwrap();
    }

    #[test]
    fn candidate_revalidates_public_content_and_provenance_records() {
        let mut invalid_content = observation();
        invalid_content.images[0].id = "image-content:not-the-fingerprint".into();
        assert!(matches!(
            invalid_content.validate(),
            Err(StudyError::InvalidImageContentIdentity { .. })
                | Err(StudyError::InvalidImageFingerprint { .. })
        ));

        let mut invalid_provenance = observation();
        invalid_provenance.texture_uses[0].provenance = TextureProvenance {
            kind: TextureProvenanceKind::Imported,
            locator: "C:/machine-specific/texture.png".into(),
        };
        assert!(matches!(
            invalid_provenance.validate(),
            Err(StudyError::MachineSpecificProvenance { .. })
        ));
    }

    #[test]
    fn invalid_material_candidate_preserves_committed_observation() {
        let current = PreparedMaterialCandidate::prepare(observation()).unwrap();
        let mut session = MaterialStudySession::default();
        assert_eq!(session.commit(current).unwrap(), 1);
        let committed_fingerprint = session.current_fingerprint().unwrap().to_owned();

        let mut invalid = observation();
        invalid.materials[0]
            .texture_use_ids
            .push("texture-use:missing".into());
        assert!(matches!(
            PreparedMaterialCandidate::prepare(invalid),
            Err(StudyError::MissingReference { .. })
        ));
        assert_eq!(session.revision(), 1);
        assert_eq!(
            session.current_fingerprint(),
            Some(committed_fingerprint.as_str())
        );
    }

    #[test]
    fn factor_ranges_and_required_references_reject_explicitly() {
        assert!(matches!(
            MaterialFactors::new([1.0; 4], -0.1, 0.5),
            Err(StudyError::InvalidUnitValue { field: "metallic" })
        ));
        let mut missing = observation();
        missing.texture_uses[0].image_content_id = "image-content:missing".into();
        assert!(matches!(
            missing.validate(),
            Err(StudyError::MissingReference {
                target_kind: "image content",
                ..
            })
        ));
    }

    #[test]
    fn direct_light_profile_is_finite_and_has_an_unlit_control() {
        let material = factors(0.0, 0.5);
        let sample = direct_light_reference(DirectLightInput {
            material,
            light_direction: [0.3, 0.8, 0.5],
            view_direction: [0.0, 0.0, 1.0],
            normal: [0.0, 0.0, 1.0],
        })
        .unwrap();
        assert_eq!(sample.unlit_linear_rgb, [0.8, 0.25, 0.1]);
        assert!(sample
            .direct_linear_rgb
            .iter()
            .all(|value| value.is_finite() && *value >= 0.0));
        let expected = [0.125_266_94, 0.040_383_454, 0.017_233_413];
        for (actual, expected) in sample.direct_linear_rgb.iter().zip(expected) {
            assert!((actual - expected).abs() <= 1.0e-7);
        }
    }

    #[test]
    fn roughness_and_metallic_are_independently_observable() {
        let evaluate = |metallic, roughness| {
            direct_light_reference(DirectLightInput {
                material: factors(metallic, roughness),
                light_direction: [0.0, 0.0, 1.0],
                view_direction: [0.0, 0.0, 1.0],
                normal: [0.0, 0.0, 1.0],
            })
            .unwrap()
            .direct_linear_rgb
        };
        assert_ne!(evaluate(0.0, 0.2), evaluate(0.0, 0.8));
        assert_ne!(evaluate(0.0, 0.5), evaluate(1.0, 0.5));
    }

    #[test]
    fn mvp1_factor_matrix_is_bounded_and_discriminating() {
        let cases = [
            ("rough dielectric", 0.0, 0.8),
            ("smooth dielectric", 0.0, 0.2),
            ("rough metal", 1.0, 0.8),
            ("smooth metal", 1.0, 0.2),
            ("mixed", 0.45, 0.55),
        ];
        let mut outputs = HashSet::new();
        for (name, metallic, roughness) in cases {
            let sample = direct_light_reference(DirectLightInput {
                material: factors(metallic, roughness),
                light_direction: [0.3, 0.8, 0.5],
                view_direction: [0.0, 0.0, 1.0],
                normal: [0.0, 0.0, 1.0],
            })
            .unwrap();
            assert!(
                sample
                    .direct_linear_rgb
                    .iter()
                    .all(|value| value.is_finite() && *value >= 0.0),
                "{name} produced an invalid sample"
            );
            outputs.insert(sample.direct_linear_rgb.map(f32::to_bits));
        }
        assert_eq!(outputs.len(), cases.len());
    }

    #[test]
    fn mvp1_boundary_factors_and_direction_matrix_are_explicit() {
        for metallic in [0.0, 1.0] {
            for roughness in [0.0, 1.0] {
                let sample = direct_light_reference(DirectLightInput {
                    material: factors(metallic, roughness),
                    light_direction: [0.3, 0.8, 0.5],
                    view_direction: [0.0, 0.0, 1.0],
                    normal: [0.0, 0.0, 1.0],
                })
                .unwrap();
                assert!(sample
                    .direct_linear_rgb
                    .iter()
                    .all(|value| value.is_finite() && *value >= 0.0));
            }
        }

        let evaluate = |normal, light_direction, view_direction| {
            direct_light_reference(DirectLightInput {
                material: factors(0.35, 0.6),
                light_direction,
                view_direction,
                normal,
            })
            .unwrap()
            .direct_linear_rgb
        };
        let facing = evaluate([0.0, 0.0, 1.0], [0.3, 0.8, 0.5], [0.0, 0.0, 1.0]);
        let tilted = evaluate([0.0, 0.707, 0.707], [0.3, 0.8, 0.5], [0.0, 0.0, 1.0]);
        let grazing = evaluate([0.0, 0.0, 1.0], [1.0, 0.0, 0.05], [0.0, 0.0, 1.0]);
        let back_lit = evaluate([0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [0.0, 0.0, 1.0]);
        assert_ne!(facing, tilted);
        assert_ne!(facing, grazing);
        assert_eq!(back_lit, [0.0; 3]);
    }

    #[test]
    fn invalid_directions_reject_before_calculation() {
        let error = direct_light_reference(DirectLightInput {
            material: factors(0.0, 0.5),
            light_direction: [0.0; 3],
            view_direction: [0.0, 0.0, 1.0],
            normal: [0.0, 0.0, 1.0],
        })
        .unwrap_err();
        assert_eq!(
            error,
            StudyError::InvalidDirection {
                field: "light direction"
            }
        );
        assert!(matches!(
            MaterialFactors::new([1.0, f32::NAN, 1.0, 1.0], 0.0, 0.5),
            Err(StudyError::InvalidUnitValue {
                field: "base colour"
            })
        ));
    }
}
