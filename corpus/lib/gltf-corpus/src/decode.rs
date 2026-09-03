use std::{
    fs,
    path::{Path, PathBuf},
};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    glb::parse_glb,
    gltf::{ensure_version_2, local_relative_resource_path},
    scene::decode_scenes,
    CorpusError, CorpusResult, DecodedNode, DecodedScene, GltfSummary,
};

const MODE_TRIANGLES: u32 = 4;
const COMPONENT_I8: u32 = 5_120;
const COMPONENT_U8: u32 = 5_121;
const COMPONENT_I16: u32 = 5_122;
const COMPONENT_U16: u32 = 5_123;
const COMPONENT_U32: u32 = 5_125;
const COMPONENT_F32: u32 = 5_126;

type AnimationOutput<T> = (Vec<T>, Vec<T>, Vec<T>);

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct PrimitiveLocation {
    pub mesh: usize,
    pub primitive: usize,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedBounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedPrimitive {
    pub location: PrimitiveLocation,
    pub mode: u32,
    pub material: Option<usize>,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Source tangent vectors, including the authored handedness component.
    /// Normal-map evaluation remains outside this corpus importer.
    pub tangents: Vec<[f32; 4]>,
    pub tex_coords_0: Vec<[f32; 2]>,
    pub colors_0: Vec<[f32; 4]>,
    pub joints_0: Vec<[u16; 4]>,
    pub weights_0: Vec<[f32; 4]>,
    pub morph_targets: Vec<DecodedMorphTarget>,
    /// Mesh-level source defaults repeated beside each primitive for bounded evidence.
    pub morph_default_weights: Vec<f32>,
    pub indices: Vec<u32>,
    pub bounds: DecodedBounds,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedMorphTarget {
    pub position_deltas: Vec<[f32; 3]>,
}

/// A bounded glTF animation profile retained as importer evidence.
///
/// The current corpus retains finite, monotonically ordered translation,
/// rotation, and scale keys with their source interpolation and cubic tangents.
/// Sampling and weights remain explicit future work.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub enum AnimationInterpolation {
    Step,
    Linear,
    CubicSpline,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedTranslationChannel {
    pub node: usize,
    pub interpolation: AnimationInterpolation,
    pub times: Vec<f32>,
    pub translations: Vec<[f32; 3]>,
    pub in_tangents: Vec<[f32; 3]>,
    pub out_tangents: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedRotationChannel {
    pub node: usize,
    pub interpolation: AnimationInterpolation,
    pub times: Vec<f32>,
    /// Source XYZW unit quaternions. Sampling remains outside the importer.
    pub rotations: Vec<[f32; 4]>,
    /// Source CUBICSPLINE derivatives; these are vectors, not unit quaternions.
    pub in_tangents: Vec<[f32; 4]>,
    pub out_tangents: Vec<[f32; 4]>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedScaleChannel {
    pub node: usize,
    pub interpolation: AnimationInterpolation,
    pub times: Vec<f32>,
    pub scales: Vec<[f32; 3]>,
    pub in_tangents: Vec<[f32; 3]>,
    pub out_tangents: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedAnimation {
    pub name: Option<String>,
    pub channels: Vec<DecodedTranslationChannel>,
    pub rotation_channels: Vec<DecodedRotationChannel>,
    pub scale_channels: Vec<DecodedScaleChannel>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedSkin {
    pub name: Option<String>,
    pub skeleton: Option<usize>,
    pub joints: Vec<usize>,
    /// Column-major inverse-bind matrices in joint order.
    pub inverse_bind_matrices: Vec<[f32; 16]>,
}

/// Importer-owned glTF camera source evidence.
///
/// This preserves projection parameters and node references. It does not
/// select an active camera or admit a shared Tokimu camera artifact.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedCamera {
    pub name: Option<String>,
    pub projection: DecodedCameraProjection,
}

/// Source evidence for the currently admitted directional subset of
/// `KHR_lights_punctual`. Illumination execution remains outside the importer.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedDirectionalLight {
    pub name: Option<String>,
    pub color: [f32; 3],
    pub intensity: f32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub enum DecodedCameraProjection {
    Perspective {
        aspect_ratio: Option<f32>,
        yfov: f32,
        znear: f32,
        zfar: Option<f32>,
    },
    Orthographic {
        xmag: f32,
        ymag: f32,
        znear: f32,
        zfar: f32,
    },
}

/// Bounded source material evidence. This is not a Tokimu renderer material.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedMaterial {
    pub name: Option<String>,
    pub base_color_factor: [f32; 4],
    pub base_color_texture: Option<usize>,
    pub metallic_roughness_texture: Option<usize>,
    pub normal_texture: Option<usize>,
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub double_sided: bool,
}

/// Source texture identity and its image/sampler references.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DecodedTexture {
    pub name: Option<String>,
    pub source: Option<usize>,
    pub sampler: Option<usize>,
}

/// Explicit sampler state retained without creating a provider sampler.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DecodedSampler {
    pub name: Option<String>,
    pub mag_filter: Option<u32>,
    pub min_filter: Option<u32>,
    pub wrap_s: Option<u32>,
    pub wrap_t: Option<u32>,
}

/// Source image identity and, for buffer-view images, its encoded payload.
///
/// Image decoding and provider upload remain outside this corpus importer.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct DecodedImage {
    pub name: Option<String>,
    pub mime_type: Option<String>,
    pub uri: Option<String>,
    pub buffer_view: Option<usize>,
    pub encoded_bytes: Vec<u8>,
}

#[derive(Debug)]
struct DecodedTextureMaterialEvidence {
    materials: Vec<DecodedMaterial>,
    textures: Vec<DecodedTexture>,
    samplers: Vec<DecodedSampler>,
    images: Vec<DecodedImage>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecodedModel {
    pub summary: GltfSummary,
    pub nodes: Vec<DecodedNode>,
    pub scenes: Vec<DecodedScene>,
    pub primitives: Vec<DecodedPrimitive>,
    pub animations: Vec<DecodedAnimation>,
    pub skins: Vec<DecodedSkin>,
    pub cameras: Vec<DecodedCamera>,
    pub directional_lights: Vec<DecodedDirectionalLight>,
    pub materials: Vec<DecodedMaterial>,
    pub textures: Vec<DecodedTexture>,
    pub samplers: Vec<DecodedSampler>,
    pub images: Vec<DecodedImage>,
}

pub fn decode_gltf(bytes: &[u8], base_path: impl AsRef<Path>) -> CorpusResult<DecodedModel> {
    let root: Value = serde_json::from_slice(bytes)?;
    let summary = GltfSummary::from_root(&root);
    ensure_version_2(&summary.asset_version)?;
    validate_required_extensions(&root)?;
    let buffers = load_gltf_buffers(&root, base_path.as_ref())?;
    decode_document(&root, &buffers)
}

/// Decodes a JSON glTF document using caller-supplied external buffer bytes.
///
/// This is the provider-neutral counterpart to [`decode_gltf`]. Callers own
/// URI resolution; the glTF decoder only validates the document's declared
/// buffer contract and decodes the resulting payloads.
pub fn decode_gltf_with_buffers(
    bytes: &[u8],
    external_buffers: Vec<Vec<u8>>,
) -> CorpusResult<DecodedModel> {
    let root: Value = serde_json::from_slice(bytes)?;
    let summary = GltfSummary::from_root(&root);
    ensure_version_2(&summary.asset_version)?;
    validate_required_extensions(&root)?;
    validate_supplied_gltf_buffers(&root, &external_buffers)?;
    decode_document(&root, &external_buffers)
}

pub fn decode_gltf_file(path: impl AsRef<Path>) -> CorpusResult<DecodedModel> {
    let path = path.as_ref();
    let bytes = fs::read(path).map_err(|source| CorpusError::Read {
        path: path.to_owned(),
        source,
    })?;
    decode_gltf(&bytes, path.parent().unwrap_or_else(|| Path::new(".")))
}

pub fn decode_glb(bytes: &[u8]) -> CorpusResult<DecodedModel> {
    let parsed = parse_glb(bytes)?;
    validate_required_extensions(&parsed.root)?;
    let buffers = load_glb_buffers(&parsed.root, parsed.binary_chunk)?;
    decode_document(&parsed.root, &buffers)
}

fn validate_required_extensions(root: &Value) -> CorpusResult<()> {
    let used = extension_names(root, "extensionsUsed")?;
    let required = extension_names(root, "extensionsRequired")?;
    for extension in required {
        if !used.contains(&extension) {
            return Err(invalid(format!(
                "required extension `{extension}` is absent from extensionsUsed"
            )));
        }
        if !supported_required_extension(extension) {
            return Err(CorpusError::UnsupportedRequiredExtension(
                extension.to_owned(),
            ));
        }
    }
    Ok(())
}

fn extension_names<'a>(root: &'a Value, key: &str) -> CorpusResult<Vec<&'a str>> {
    root.get(key).map_or(Ok(Vec::new()), |value| {
        value
            .as_array()
            .ok_or_else(|| invalid(format!("`{key}` is not an array")))?
            .iter()
            .enumerate()
            .map(|(index, value)| {
                value
                    .as_str()
                    .ok_or_else(|| invalid(format!("`{key}` entry {index} is not a string")))
            })
            .collect()
    })
}

fn supported_required_extension(extension: &str) -> bool {
    extension == "KHR_lights_punctual"
        || (extension == "EXT_meshopt_compression" && cfg!(feature = "meshopt"))
}

pub fn decode_glb_file(path: impl AsRef<Path>) -> CorpusResult<DecodedModel> {
    let path = path.as_ref();
    let bytes = fs::read(path).map_err(|source| CorpusError::Read {
        path: path.to_owned(),
        source,
    })?;
    decode_glb(&bytes)
}

fn decode_document(root: &Value, buffers: &[Vec<u8>]) -> CorpusResult<DecodedModel> {
    let summary = GltfSummary::from_root(root);
    let meshes = array(root, "meshes")?;
    let skin_count = root
        .get("skins")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let cameras = decode_cameras(root)?;
    let directional_lights = decode_directional_lights(root)?;
    let (nodes, scenes) = decode_scenes(
        root,
        meshes.len(),
        skin_count,
        cameras.len(),
        directional_lights.len(),
    )?;
    let DecodedTextureMaterialEvidence {
        materials,
        textures,
        samplers,
        images,
    } = decode_texture_material_evidence(root, buffers)?;
    let mut primitives = Vec::new();

    for (mesh_index, mesh) in meshes.iter().enumerate() {
        let morph_default_weights =
            mesh.get("weights")
                .and_then(Value::as_array)
                .map_or(Ok(Vec::new()), |weights| {
                    weights
                        .iter()
                        .enumerate()
                        .map(|(weight_index, value)| {
                            finite_f32_value(
                                value,
                                &format!("mesh {mesh_index} morph weight {weight_index}"),
                            )
                        })
                        .collect()
                })?;
        for (primitive_index, primitive) in array(mesh, "primitives")?.iter().enumerate() {
            let location = PrimitiveLocation {
                mesh: mesh_index,
                primitive: primitive_index,
            };
            let mode = primitive
                .get("mode")
                .and_then(Value::as_u64)
                .unwrap_or(MODE_TRIANGLES as u64) as u32;
            if mode > 6 {
                return Err(CorpusError::UnsupportedAccessor(format!(
                    "mesh {mesh_index} primitive {primitive_index} uses unknown primitive mode {mode}"
                )));
            }

            let attributes = primitive
                .get("attributes")
                .and_then(Value::as_object)
                .ok_or_else(|| invalid("mesh primitive has no attributes object"))?;
            if let Some(unsupported) = attributes.keys().find(|name| {
                !matches!(
                    name.as_str(),
                    "POSITION"
                        | "NORMAL"
                        | "TANGENT"
                        | "TEXCOORD_0"
                        | "COLOR_0"
                        | "JOINTS_0"
                        | "WEIGHTS_0"
                )
            }) {
                return Err(CorpusError::UnsupportedAccessor(format!(
                    "mesh {mesh_index} primitive {primitive_index} supplies attribute `{unsupported}`; only POSITION, NORMAL, TANGENT, TEXCOORD_0, COLOR_0, JOINTS_0, and WEIGHTS_0 are admitted"
                )));
            }
            let position_accessor = index_value(attributes.get("POSITION"), "POSITION accessor")?;
            let positions = read_vec3_f32(root, buffers, position_accessor, "POSITION")?;
            if positions.is_empty() {
                return Err(invalid("POSITION accessor contains no vertices"));
            }
            let normals = match attributes.get("NORMAL") {
                Some(value) => {
                    let accessor = index_value(Some(value), "NORMAL accessor")?;
                    let values =
                        read_direction_attribute::<3>(root, buffers, accessor, "NORMAL", "VEC3")?;
                    if values.len() != positions.len() {
                        return Err(invalid(format!(
                            "NORMAL count {} does not match POSITION count {}",
                            values.len(),
                            positions.len()
                        )));
                    }
                    values
                }
                None => Vec::new(),
            };
            let tangents = match attributes.get("TANGENT") {
                Some(value) => {
                    let accessor = index_value(Some(value), "TANGENT accessor")?;
                    let values =
                        read_direction_attribute::<4>(root, buffers, accessor, "TANGENT", "VEC4")?;
                    if values.len() != positions.len() {
                        return Err(invalid(format!(
                            "TANGENT count {} does not match POSITION count {}",
                            values.len(),
                            positions.len()
                        )));
                    }
                    values
                }
                None => Vec::new(),
            };
            let tex_coords_0 = match attributes.get("TEXCOORD_0") {
                Some(value) => {
                    let accessor = index_value(Some(value), "TEXCOORD_0 accessor")?;
                    let values = read_tex_coord_0(root, buffers, accessor)?;
                    if values.len() != positions.len() {
                        return Err(invalid(format!(
                            "TEXCOORD_0 count {} does not match POSITION count {}",
                            values.len(),
                            positions.len()
                        )));
                    }
                    values
                }
                None => Vec::new(),
            };
            let colors_0 = match attributes.get("COLOR_0") {
                Some(value) => {
                    let accessor = index_value(Some(value), "COLOR_0 accessor")?;
                    let values = read_color_0(root, buffers, accessor)?;
                    if values.len() != positions.len() {
                        return Err(invalid(format!(
                            "COLOR_0 count {} does not match POSITION count {}",
                            values.len(),
                            positions.len()
                        )));
                    }
                    values
                }
                None => Vec::new(),
            };
            let joints_0 = match attributes.get("JOINTS_0") {
                Some(value) => read_joints_0(
                    root,
                    buffers,
                    index_value(Some(value), "JOINTS_0 accessor")?,
                )?,
                None => Vec::new(),
            };
            let weights_0 = match attributes.get("WEIGHTS_0") {
                Some(value) => read_weights_0(
                    root,
                    buffers,
                    index_value(Some(value), "WEIGHTS_0 accessor")?,
                )?,
                None => Vec::new(),
            };
            if joints_0.is_empty() != weights_0.is_empty() {
                return Err(invalid(format!(
                    "mesh {mesh_index} primitive {primitive_index} must supply JOINTS_0 and WEIGHTS_0 together"
                )));
            }
            if !joints_0.is_empty()
                && (joints_0.len() != positions.len() || weights_0.len() != positions.len())
            {
                return Err(invalid(format!(
                    "mesh {mesh_index} primitive {primitive_index} skin attribute counts do not match POSITION count {}",
                    positions.len()
                )));
            }
            let morph_targets = primitive
                .get("targets")
                .and_then(Value::as_array)
                .map_or(Ok(Vec::new()), |targets| {
                    targets
                        .iter()
                        .enumerate()
                        .map(|(target_index, target)| {
                            let attributes = target.as_object().ok_or_else(|| {
                                invalid(format!(
                                    "mesh {mesh_index} primitive {primitive_index} morph target {target_index} is not an attribute object"
                                ))
                            })?;
                            if let Some(unsupported) =
                                attributes.keys().find(|name| name.as_str() != "POSITION")
                            {
                                return Err(CorpusError::UnsupportedAccessor(format!(
                                    "mesh {mesh_index} primitive {primitive_index} morph target {target_index} supplies `{unsupported}`; only POSITION deltas are admitted"
                                )));
                            }
                            let accessor = index_value(
                                attributes.get("POSITION"),
                                "morph POSITION accessor",
                            )?;
                            let position_deltas = read_vec3_f32(
                                root,
                                buffers,
                                accessor,
                                "morph POSITION",
                            )?;
                            if position_deltas.len() != positions.len() {
                                return Err(invalid(format!(
                                    "mesh {mesh_index} primitive {primitive_index} morph target {target_index} POSITION count {} does not match base POSITION count {}",
                                    position_deltas.len(),
                                    positions.len()
                                )));
                            }
                            Ok(DecodedMorphTarget { position_deltas })
                        })
                        .collect()
                })?;
            if !morph_default_weights.is_empty()
                && morph_default_weights.len() != morph_targets.len()
            {
                return Err(invalid(format!(
                    "mesh {mesh_index} has {} default morph weights but primitive {primitive_index} has {} targets",
                    morph_default_weights.len(),
                    morph_targets.len()
                )));
            }
            let indices = match primitive.get("indices") {
                Some(value) => {
                    let accessor = index_value(Some(value), "index accessor")?;
                    read_indices(root, buffers, accessor)?
                }
                None => (0..positions.len())
                    .map(|index| {
                        u32::try_from(index)
                            .map_err(|_| invalid("vertex count exceeds 32-bit index range"))
                    })
                    .collect::<CorpusResult<Vec<_>>>()?,
            };
            validate_primitive_element_count(mode, indices.len())?;
            if let Some(index) = indices
                .iter()
                .copied()
                .find(|index| *index as usize >= positions.len())
            {
                return Err(invalid(format!(
                    "index {index} exceeds vertex count {}",
                    positions.len()
                )));
            }

            let bounds = bounds(&positions)?;
            let material = primitive
                .get("material")
                .map(|value| index_value(Some(value), "material reference"))
                .transpose()?;
            if material.is_some_and(|index| index >= materials.len()) {
                return Err(invalid(format!(
                    "mesh {mesh_index} primitive {primitive_index} references missing material {}",
                    material.expect("material is present")
                )));
            }
            primitives.push(DecodedPrimitive {
                location,
                mode,
                material,
                positions,
                normals,
                tangents,
                tex_coords_0,
                colors_0,
                joints_0,
                weights_0,
                morph_targets,
                morph_default_weights: morph_default_weights.clone(),
                indices,
                bounds,
            });
        }
    }

    let animations = decode_animations(root, buffers, nodes.len())?;
    let skins = decode_skins(root, buffers, nodes.len())?;
    validate_skinned_primitive_references(&nodes, &skins, &primitives)?;

    Ok(DecodedModel {
        summary,
        nodes,
        scenes,
        primitives,
        animations,
        skins,
        cameras,
        directional_lights,
        materials,
        textures,
        samplers,
        images,
    })
}

fn decode_directional_lights(root: &Value) -> CorpusResult<Vec<DecodedDirectionalLight>> {
    let extension_is_declared =
        extension_names(root, "extensionsUsed")?.contains(&"KHR_lights_punctual");
    let extension = root
        .get("extensions")
        .and_then(|extensions| extensions.get("KHR_lights_punctual"));
    if extension.is_some() != extension_is_declared {
        return Err(invalid(
            "KHR_lights_punctual root data and extensionsUsed declaration must appear together",
        ));
    }
    let Some(extension) = extension else {
        return Ok(Vec::new());
    };
    let lights = extension
        .get("lights")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("KHR_lights_punctual has no lights array"))?;
    lights
        .iter()
        .enumerate()
        .map(|(light_index, light)| {
            let light_type = light
                .get("type")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid(format!("punctual light {light_index} has no type")))?;
            if light_type != "directional" {
                return Err(CorpusError::UnsupportedSourceFeature(format!(
                    "punctual light {light_index} type `{light_type}` is outside the directional source-evidence profile"
                )));
            }
            let color = light.get("color").map_or(Ok([1.0; 3]), |value| {
                let values = value.as_array().ok_or_else(|| {
                    invalid(format!("punctual light {light_index} color is not an array"))
                })?;
                if values.len() != 3 {
                    return Err(invalid(format!(
                        "punctual light {light_index} color must contain 3 values"
                    )));
                }
                let mut color = [0.0; 3];
                for (component_index, component) in values.iter().enumerate() {
                    color[component_index] = finite_f32_value(
                        component,
                        &format!("punctual light {light_index} color"),
                    )?;
                }
                if color.iter().any(|component| !(0.0..=1.0).contains(component)) {
                    return Err(invalid(format!(
                        "punctual light {light_index} color is outside [0, 1]"
                    )));
                }
                Ok(color)
            })?;
            let intensity = light.get("intensity").map_or(Ok(1.0), |value| {
                finite_f32_value(value, &format!("punctual light {light_index} intensity"))
            })?;
            if intensity < 0.0 {
                return Err(invalid(format!(
                    "punctual light {light_index} intensity must be nonnegative"
                )));
            }
            Ok(DecodedDirectionalLight {
                name: light.get("name").and_then(Value::as_str).map(str::to_owned),
                color,
                intensity,
            })
        })
        .collect()
}

fn decode_cameras(root: &Value) -> CorpusResult<Vec<DecodedCamera>> {
    optional_array(root, "cameras")
        .iter()
        .enumerate()
        .map(|(camera_index, camera)| {
            let camera_type = camera
                .get("type")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid(format!("camera {camera_index} has no type")))?;
            let projection = match camera_type {
                "perspective" => {
                    let perspective = camera.get("perspective").ok_or_else(|| {
                        invalid(format!("camera {camera_index} has no perspective object"))
                    })?;
                    let aspect_ratio = perspective
                        .get("aspectRatio")
                        .map(|value| positive_f32(value, "camera perspective aspectRatio"))
                        .transpose()?;
                    let yfov = positive_f32(
                        perspective.get("yfov").ok_or_else(|| {
                            invalid(format!("camera {camera_index} perspective has no yfov"))
                        })?,
                        "camera perspective yfov",
                    )?;
                    if yfov >= std::f32::consts::PI {
                        return Err(invalid(format!(
                            "camera {camera_index} perspective yfov must be less than pi"
                        )));
                    }
                    let znear = positive_f32(
                        perspective.get("znear").ok_or_else(|| {
                            invalid(format!("camera {camera_index} perspective has no znear"))
                        })?,
                        "camera perspective znear",
                    )?;
                    let zfar = perspective
                        .get("zfar")
                        .map(|value| positive_f32(value, "camera perspective zfar"))
                        .transpose()?;
                    if zfar.is_some_and(|zfar| zfar <= znear) {
                        return Err(invalid(format!(
                            "camera {camera_index} perspective zfar must exceed znear"
                        )));
                    }
                    DecodedCameraProjection::Perspective {
                        aspect_ratio,
                        yfov,
                        znear,
                        zfar,
                    }
                }
                "orthographic" => {
                    let orthographic = camera.get("orthographic").ok_or_else(|| {
                        invalid(format!("camera {camera_index} has no orthographic object"))
                    })?;
                    let xmag = positive_f32(
                        orthographic.get("xmag").ok_or_else(|| {
                            invalid(format!("camera {camera_index} orthographic has no xmag"))
                        })?,
                        "camera orthographic xmag",
                    )?;
                    let ymag = positive_f32(
                        orthographic.get("ymag").ok_or_else(|| {
                            invalid(format!("camera {camera_index} orthographic has no ymag"))
                        })?,
                        "camera orthographic ymag",
                    )?;
                    let znear = finite_f32_value(
                        orthographic.get("znear").ok_or_else(|| {
                            invalid(format!("camera {camera_index} orthographic has no znear"))
                        })?,
                        "camera orthographic znear",
                    )?;
                    let zfar = finite_f32_value(
                        orthographic.get("zfar").ok_or_else(|| {
                            invalid(format!("camera {camera_index} orthographic has no zfar"))
                        })?,
                        "camera orthographic zfar",
                    )?;
                    if zfar <= znear {
                        return Err(invalid(format!(
                            "camera {camera_index} orthographic zfar must exceed znear"
                        )));
                    }
                    DecodedCameraProjection::Orthographic {
                        xmag,
                        ymag,
                        znear,
                        zfar,
                    }
                }
                other => {
                    return Err(invalid(format!(
                        "camera {camera_index} has unknown type `{other}`"
                    )));
                }
            };
            Ok(DecodedCamera {
                name: camera
                    .get("name")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                projection,
            })
        })
        .collect()
}

fn positive_f32(value: &Value, label: &str) -> CorpusResult<f32> {
    let value = finite_f32_value(value, label)?;
    if value > 0.0 {
        Ok(value)
    } else {
        Err(invalid(format!("{label} must be positive")))
    }
}

fn decode_texture_material_evidence(
    root: &Value,
    buffers: &[Vec<u8>],
) -> CorpusResult<DecodedTextureMaterialEvidence> {
    let images = optional_array(root, "images")
        .iter()
        .enumerate()
        .map(|(image_index, image)| {
            let uri = image.get("uri").and_then(Value::as_str).map(str::to_owned);
            let buffer_view = image
                .get("bufferView")
                .map(|value| index_value(Some(value), "image bufferView"))
                .transpose()?;
            if uri.is_some() == buffer_view.is_some() {
                return Err(invalid(format!(
                    "image {image_index} must supply exactly one of uri or bufferView"
                )));
            }
            let mime_type = image
                .get("mimeType")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let encoded_bytes = match buffer_view {
                Some(view_index) => {
                    if mime_type.is_none() {
                        return Err(invalid(format!(
                            "buffer-view image {image_index} has no mimeType"
                        )));
                    }
                    buffer_view_bytes(root, buffers, view_index)?.to_vec()
                }
                None => Vec::new(),
            };
            Ok(DecodedImage {
                name: optional_string(image, "name"),
                mime_type,
                uri,
                buffer_view,
                encoded_bytes,
            })
        })
        .collect::<CorpusResult<Vec<_>>>()?;

    let samplers = optional_array(root, "samplers")
        .iter()
        .map(|sampler| {
            Ok(DecodedSampler {
                name: optional_string(sampler, "name"),
                mag_filter: optional_u32(sampler, "magFilter")?,
                min_filter: optional_u32(sampler, "minFilter")?,
                wrap_s: optional_u32(sampler, "wrapS")?,
                wrap_t: optional_u32(sampler, "wrapT")?,
            })
        })
        .collect::<CorpusResult<Vec<_>>>()?;

    let textures = optional_array(root, "textures")
        .iter()
        .enumerate()
        .map(|(texture_index, texture)| {
            let source = texture
                .get("source")
                .map(|value| index_value(Some(value), "texture source"))
                .transpose()?;
            let sampler = texture
                .get("sampler")
                .map(|value| index_value(Some(value), "texture sampler"))
                .transpose()?;
            if source.is_some_and(|index| index >= images.len()) {
                return Err(invalid(format!(
                    "texture {texture_index} references missing image {}",
                    source.expect("source is present")
                )));
            }
            if sampler.is_some_and(|index| index >= samplers.len()) {
                return Err(invalid(format!(
                    "texture {texture_index} references missing sampler {}",
                    sampler.expect("sampler is present")
                )));
            }
            Ok(DecodedTexture {
                name: optional_string(texture, "name"),
                source,
                sampler,
            })
        })
        .collect::<CorpusResult<Vec<_>>>()?;

    let materials = optional_array(root, "materials")
        .iter()
        .enumerate()
        .map(|(material_index, material)| {
            let pbr = material.get("pbrMetallicRoughness").unwrap_or(&Value::Null);
            let base_color_factor = finite_f32_array::<4>(
                pbr.get("baseColorFactor"),
                [1.0; 4],
                &format!("material {material_index} baseColorFactor"),
            )?;
            if base_color_factor
                .iter()
                .any(|component| !(0.0..=1.0).contains(component))
            {
                return Err(invalid(format!(
                    "material {material_index} baseColorFactor is outside [0, 1]"
                )));
            }
            let base_color_texture = pbr
                .get("baseColorTexture")
                .and_then(|value| value.get("index"))
                .map(|value| index_value(Some(value), "base color texture"))
                .transpose()?;
            let metallic_roughness_texture = pbr
                .get("metallicRoughnessTexture")
                .and_then(|value| value.get("index"))
                .map(|value| index_value(Some(value), "metallic roughness texture"))
                .transpose()?;
            let normal_texture = material
                .get("normalTexture")
                .and_then(|value| value.get("index"))
                .map(|value| index_value(Some(value), "normal texture"))
                .transpose()?;
            for (label, texture) in [
                ("base color", base_color_texture),
                ("metallic roughness", metallic_roughness_texture),
                ("normal", normal_texture),
            ] {
                if texture.is_some_and(|index| index >= textures.len()) {
                    return Err(invalid(format!(
                        "material {material_index} references missing {label} texture {}",
                        texture.expect("texture is present")
                    )));
                }
            }
            let metallic_factor = optional_finite_f32(pbr, "metallicFactor", 1.0)?;
            let roughness_factor = optional_finite_f32(pbr, "roughnessFactor", 1.0)?;
            if !(0.0..=1.0).contains(&metallic_factor) || !(0.0..=1.0).contains(&roughness_factor) {
                return Err(invalid(format!(
                    "material {material_index} metallic or roughness factor is outside [0, 1]"
                )));
            }
            Ok(DecodedMaterial {
                name: optional_string(material, "name"),
                base_color_factor,
                base_color_texture,
                metallic_roughness_texture,
                normal_texture,
                metallic_factor,
                roughness_factor,
                double_sided: material
                    .get("doubleSided")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            })
        })
        .collect::<CorpusResult<Vec<_>>>()?;

    Ok(DecodedTextureMaterialEvidence {
        materials,
        textures,
        samplers,
        images,
    })
}

fn buffer_view_bytes<'a>(
    root: &Value,
    buffers: &'a [Vec<u8>],
    view_index: usize,
) -> CorpusResult<&'a [u8]> {
    let view = array(root, "bufferViews")?
        .get(view_index)
        .ok_or_else(|| invalid(format!("missing bufferView {view_index}")))?;
    let buffer_index = usize_value(view, "buffer")?;
    let start = optional_usize(view, "byteOffset")?;
    let end = start
        .checked_add(usize_value(view, "byteLength")?)
        .ok_or_else(|| range(format!("bufferView {view_index} range overflow")))?;
    buffers
        .get(buffer_index)
        .and_then(|buffer| buffer.get(start..end))
        .ok_or_else(|| {
            range(format!(
                "bufferView {view_index} exceeds buffer {buffer_index}"
            ))
        })
}

fn optional_array<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn optional_string(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn optional_u32(value: &Value, key: &str) -> CorpusResult<Option<u32>> {
    value
        .get(key)
        .map(|value| {
            value
                .as_u64()
                .and_then(|value| u32::try_from(value).ok())
                .ok_or_else(|| invalid(format!("`{key}` is not a 32-bit unsigned integer")))
        })
        .transpose()
}

fn optional_finite_f32(value: &Value, key: &str, default: f32) -> CorpusResult<f32> {
    value
        .get(key)
        .map_or(Ok(default), |value| finite_f32_value(value, key))
}

fn finite_f32_array<const N: usize>(
    value: Option<&Value>,
    default: [f32; N],
    label: &str,
) -> CorpusResult<[f32; N]> {
    let Some(value) = value else {
        return Ok(default);
    };
    let values = value
        .as_array()
        .filter(|values| values.len() == N)
        .ok_or_else(|| invalid(format!("{label} must contain {N} values")))?;
    let mut result = [0.0; N];
    for (index, value) in values.iter().enumerate() {
        result[index] = finite_f32_value(value, &format!("{label}[{index}]"))?;
    }
    Ok(result)
}

fn finite_f32_value(value: &Value, label: &str) -> CorpusResult<f32> {
    let value = value
        .as_f64()
        .ok_or_else(|| invalid(format!("{label} is not numeric")))?;
    let value = value as f32;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid(format!("{label} is not finite")))
    }
}

fn decode_skins(
    root: &Value,
    buffers: &[Vec<u8>],
    node_count: usize,
) -> CorpusResult<Vec<DecodedSkin>> {
    root.get("skins")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .enumerate()
        .map(|(skin_index, skin)| {
            let joints = array(skin, "joints")?
                .iter()
                .map(|value| index_value(Some(value), "skin joint"))
                .collect::<CorpusResult<Vec<_>>>()?;
            if joints.is_empty() || joints.iter().any(|joint| *joint >= node_count) {
                return Err(invalid(format!(
                    "skin {skin_index} has no joints or references a missing node"
                )));
            }
            let skeleton = skin
                .get("skeleton")
                .map(|value| index_value(Some(value), "skin skeleton"))
                .transpose()?;
            if skeleton.is_some_and(|node| node >= node_count) {
                return Err(invalid(format!(
                    "skin {skin_index} references a missing skeleton node"
                )));
            }
            let inverse_bind_matrices = match skin.get("inverseBindMatrices") {
                Some(value) => read_mat4_f32(
                    root,
                    buffers,
                    index_value(Some(value), "inverse bind matrix accessor")?,
                    "inverse bind matrices",
                )?,
                None => Vec::new(),
            };
            if !inverse_bind_matrices.is_empty() && inverse_bind_matrices.len() != joints.len() {
                return Err(invalid(format!(
                    "skin {skin_index} has {} joints and {} inverse bind matrices",
                    joints.len(),
                    inverse_bind_matrices.len()
                )));
            }
            Ok(DecodedSkin {
                name: skin.get("name").and_then(Value::as_str).map(str::to_owned),
                skeleton,
                joints,
                inverse_bind_matrices,
            })
        })
        .collect()
}

fn validate_skinned_primitive_references(
    nodes: &[DecodedNode],
    skins: &[DecodedSkin],
    primitives: &[DecodedPrimitive],
) -> CorpusResult<()> {
    for node in nodes {
        let (Some(mesh), Some(skin_index)) = (node.mesh, node.skin) else {
            continue;
        };
        let joint_count = skins[skin_index].joints.len();
        for primitive in primitives
            .iter()
            .filter(|primitive| primitive.location.mesh == mesh)
        {
            if primitive.joints_0.is_empty() {
                return Err(invalid(format!(
                    "skinned node {} references mesh {mesh} without JOINTS_0/WEIGHTS_0",
                    node.index
                )));
            }
            if let Some(joint) = primitive
                .joints_0
                .iter()
                .flatten()
                .copied()
                .find(|joint| usize::from(*joint) >= joint_count)
            {
                return Err(invalid(format!(
                    "mesh {mesh} joint index {joint} exceeds skin {skin_index} joint count {joint_count}"
                )));
            }
        }
    }
    Ok(())
}

fn validate_primitive_element_count(mode: u32, count: usize) -> CorpusResult<()> {
    let valid = match mode {
        0 => count >= 1,
        1 => count >= 2 && count.is_multiple_of(2),
        2 | 3 => count >= 2,
        MODE_TRIANGLES => count >= 3 && count.is_multiple_of(3),
        5 | 6 => count >= 3,
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(invalid(format!(
            "primitive mode {mode} has invalid element count {count}"
        )))
    }
}

fn decode_animations(
    root: &Value,
    buffers: &[Vec<u8>],
    node_count: usize,
) -> CorpusResult<Vec<DecodedAnimation>> {
    let animations = root
        .get("animations")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    animations
        .iter()
        .enumerate()
        .map(|(animation_index, animation)| {
            let samplers = array(animation, "samplers")?;
            let mut channels = Vec::new();
            let mut rotation_channels = Vec::new();
            let mut scale_channels = Vec::new();
            for (channel_index, channel) in array(animation, "channels")?.iter().enumerate() {
                let target = channel
                    .get("target")
                    .and_then(Value::as_object)
                    .ok_or_else(|| {
                        invalid(format!(
                            "animation {animation_index} channel {channel_index} has no target"
                        ))
                    })?;
                let path = target
                    .get("path")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let node = index_value(target.get("node"), "animation target node")?;
                if node >= node_count {
                    return Err(invalid(format!(
                        "animation {animation_index} channel {channel_index} references missing node {node}"
                    )));
                }
                let sampler_index = index_value(channel.get("sampler"), "animation sampler")?;
                let sampler = samplers.get(sampler_index).ok_or_else(|| {
                    invalid(format!(
                        "animation {animation_index} channel {channel_index} references missing sampler {sampler_index}"
                    ))
                })?;
                let interpolation = parse_animation_interpolation(
                    animation_index,
                    sampler_index,
                    sampler
                        .get("interpolation")
                        .and_then(Value::as_str)
                        .unwrap_or("LINEAR"),
                )?;
                let times = read_scalar_f32(
                    root,
                    buffers,
                    index_value(sampler.get("input"), "animation input accessor")?,
                    "animation input",
                )?;
                validate_animation_times(animation_index, channel_index, &times)?;
                let output_accessor =
                    index_value(sampler.get("output"), "animation output accessor")?;
                match path {
                    "translation" => {
                        let source_values = read_vec3_f32(
                            root,
                            buffers,
                            output_accessor,
                            "animation translation output",
                        )?;
                        let (translations, in_tangents, out_tangents) =
                            split_animation_vec3_output(
                            animation_index,
                            channel_index,
                            &times,
                            source_values,
                            "translations",
                            interpolation,
                        )?;
                        channels.push(DecodedTranslationChannel {
                            node,
                            interpolation,
                            times,
                            translations,
                            in_tangents,
                            out_tangents,
                        });
                    }
                    "rotation" => {
                        let source_values = read_vec4_f32(
                            root,
                            buffers,
                            output_accessor,
                            "animation rotation output",
                        )?;
                        let (rotations, in_tangents, out_tangents) =
                            split_animation_vec4_output(
                            animation_index,
                            channel_index,
                            &times,
                            source_values,
                            "rotations",
                            interpolation,
                        )?;
                        validate_unit_quaternions(output_accessor, &rotations)?;
                        rotation_channels.push(DecodedRotationChannel {
                            node,
                            interpolation,
                            times,
                            rotations,
                            in_tangents,
                            out_tangents,
                        });
                    }
                    "scale" => {
                        let source_values = read_vec3_f32(
                            root,
                            buffers,
                            output_accessor,
                            "animation scale output",
                        )?;
                        let (scales, in_tangents, out_tangents) = split_animation_vec3_output(
                            animation_index,
                            channel_index,
                            &times,
                            source_values,
                            "scales",
                            interpolation,
                        )?;
                        scale_channels.push(DecodedScaleChannel {
                            node,
                            interpolation,
                            times,
                            scales,
                            in_tangents,
                            out_tangents,
                        });
                    }
                    _ => {
                        return Err(CorpusError::UnsupportedAccessor(format!(
                            "animation {animation_index} channel {channel_index} targets `{path}`; only translation, rotation, and scale are admitted"
                        )));
                    }
                }
            }
            Ok(DecodedAnimation {
                name: animation.get("name").and_then(Value::as_str).map(str::to_owned),
                channels,
                rotation_channels,
                scale_channels,
            })
        })
        .collect()
}

fn validate_animation_times(
    animation_index: usize,
    channel_index: usize,
    times: &[f32],
) -> CorpusResult<()> {
    if times.is_empty() || times[0] < 0.0 {
        return Err(invalid(format!(
            "animation {animation_index} channel {channel_index} has no nonnegative first key time"
        )));
    }
    if times.windows(2).any(|pair| pair[1] <= pair[0]) {
        return Err(invalid(format!(
            "animation {animation_index} channel {channel_index} key times are not strictly increasing"
        )));
    }
    Ok(())
}

fn parse_animation_interpolation(
    animation_index: usize,
    sampler_index: usize,
    interpolation: &str,
) -> CorpusResult<AnimationInterpolation> {
    match interpolation {
        "STEP" => Ok(AnimationInterpolation::Step),
        "LINEAR" => Ok(AnimationInterpolation::Linear),
        "CUBICSPLINE" => Ok(AnimationInterpolation::CubicSpline),
        _ => Err(CorpusError::UnsupportedAccessor(format!(
            "animation {animation_index} sampler {sampler_index} uses unknown `{interpolation}` interpolation"
        ))),
    }
}

fn split_animation_vec3_output(
    animation_index: usize,
    channel_index: usize,
    times: &[f32],
    source_values: Vec<[f32; 3]>,
    output_label: &str,
    interpolation: AnimationInterpolation,
) -> CorpusResult<AnimationOutput<[f32; 3]>> {
    split_animation_output(
        animation_index,
        channel_index,
        times,
        source_values,
        output_label,
        interpolation,
    )
}

fn split_animation_vec4_output(
    animation_index: usize,
    channel_index: usize,
    times: &[f32],
    source_values: Vec<[f32; 4]>,
    output_label: &str,
    interpolation: AnimationInterpolation,
) -> CorpusResult<AnimationOutput<[f32; 4]>> {
    split_animation_output(
        animation_index,
        channel_index,
        times,
        source_values,
        output_label,
        interpolation,
    )
}

fn split_animation_output<T: Copy>(
    animation_index: usize,
    channel_index: usize,
    times: &[f32],
    source_values: Vec<T>,
    output_label: &str,
    interpolation: AnimationInterpolation,
) -> CorpusResult<AnimationOutput<T>> {
    let multiplier = if interpolation == AnimationInterpolation::CubicSpline {
        3
    } else {
        1
    };
    let expected = times
        .len()
        .checked_mul(multiplier)
        .ok_or_else(|| invalid("animation output count overflow"))?;
    if source_values.len() != expected {
        return Err(invalid(format!(
            "animation {animation_index} channel {channel_index} has {} times and {} source {output_label}; expected {expected} for {interpolation:?}",
            times.len(),
            source_values.len()
        )));
    }
    if interpolation != AnimationInterpolation::CubicSpline {
        return Ok((source_values, Vec::new(), Vec::new()));
    }

    let mut values = Vec::with_capacity(times.len());
    let mut in_tangents = Vec::with_capacity(times.len());
    let mut out_tangents = Vec::with_capacity(times.len());
    for triplet in source_values.chunks_exact(3) {
        in_tangents.push(triplet[0]);
        values.push(triplet[1]);
        out_tangents.push(triplet[2]);
    }
    Ok((values, in_tangents, out_tangents))
}

fn load_gltf_buffers(root: &Value, base_path: &Path) -> CorpusResult<Vec<Vec<u8>>> {
    array(root, "buffers")?
        .iter()
        .enumerate()
        .map(|(index, buffer)| {
            let uri = buffer
                .get("uri")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid(format!("buffer {index} has no URI outside a GLB")))?;
            if uri.starts_with("data:") {
                let bytes = decode_embedded_buffer_uri(uri)?;
                validate_buffer_length(buffer, index, Path::new("<gltf-data-uri>"), bytes.len())?;
                return Ok(bytes);
            }
            let path = local_relative_resource_path(base_path, uri)?;
            let bytes = fs::read(&path).map_err(|_| CorpusError::MissingBuffer(path.clone()))?;
            validate_buffer_length(buffer, index, &path, bytes.len())?;
            Ok(bytes)
        })
        .collect()
}

fn decode_embedded_buffer_uri(uri: &str) -> CorpusResult<Vec<u8>> {
    const PREFIX: &str = "data:application/octet-stream;base64,";
    let encoded = uri.strip_prefix(PREFIX).ok_or_else(|| {
        CorpusError::UnsupportedBufferUri(
            "data URI does not use the admitted application/octet-stream;base64 profile".into(),
        )
    })?;
    STANDARD
        .decode(encoded)
        .map_err(|error| invalid(format!("embedded buffer has invalid base64: {error}")))
}

fn validate_supplied_gltf_buffers(root: &Value, buffers: &[Vec<u8>]) -> CorpusResult<()> {
    let declarations = array(root, "buffers")?;
    if declarations.len() != buffers.len() {
        return Err(invalid(format!(
            "glTF declares {} external buffers but caller supplied {}",
            declarations.len(),
            buffers.len()
        )));
    }

    for (index, (buffer, bytes)) in declarations.iter().zip(buffers).enumerate() {
        let uri = buffer
            .get("uri")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid(format!("buffer {index} has no URI outside a GLB")))?;
        local_relative_resource_path(Path::new("."), uri)?;
        validate_buffer_length(buffer, index, Path::new(uri), bytes.len())?;
    }

    Ok(())
}

fn load_glb_buffers(root: &Value, binary_chunk: Option<&[u8]>) -> CorpusResult<Vec<Vec<u8>>> {
    let buffers = array(root, "buffers")?;
    let binary =
        binary_chunk.ok_or_else(|| invalid("GLB declares a buffer but has no BIN chunk"))?;
    let mut resolved = Vec::with_capacity(buffers.len());

    for (index, buffer) in buffers.iter().enumerate() {
        if let Some(uri) = buffer.get("uri").and_then(Value::as_str) {
            return Err(CorpusError::UnsupportedBufferUri(uri.to_owned()));
        }

        if index == 0 {
            validate_buffer_length(buffer, index, Path::new("<glb-bin>"), binary.len())?;
            resolved.push(binary.to_vec());
            continue;
        }

        let byte_length = buffer
            .get("byteLength")
            .and_then(Value::as_u64)
            .ok_or_else(|| invalid(format!("buffer {index} has no byteLength")))?;
        let byte_length = usize::try_from(byte_length)
            .map_err(|_| invalid(format!("buffer {index} exceeds addressable memory")))?;
        resolved.push(vec![0; byte_length]);
    }

    decode_meshopt_buffer_views(root, &mut resolved)?;
    Ok(resolved)
}

/// Reconstruct the bounded `EXT_meshopt_compression` profile used by the
/// hole-punch corpus asset. Compressed views remain an importer detail: once
/// reconstructed, ordinary accessors consume the declared logical buffer.
#[cfg(feature = "meshopt")]
fn decode_meshopt_buffer_views(root: &Value, buffers: &mut [Vec<u8>]) -> CorpusResult<()> {
    for (view_index, view) in array(root, "bufferViews")?.iter().enumerate() {
        let Some(extension) = view
            .get("extensions")
            .and_then(|extensions| extensions.get("EXT_meshopt_compression"))
        else {
            continue;
        };

        let destination_buffer = index_value(view.get("buffer"), "bufferView buffer")?;
        let destination_offset =
            extension_optional_usize(view.get("byteOffset"), "bufferView byteOffset")?
                .unwrap_or_default();
        let destination_length =
            extension_required_usize(view.get("byteLength"), "bufferView byteLength")?;
        let destination_end = destination_offset
            .checked_add(destination_length)
            .ok_or_else(|| invalid(format!("bufferView {view_index} output range overflows")))?;

        let source_buffer = index_value(extension.get("buffer"), "meshopt source buffer")?;
        let source_offset =
            extension_optional_usize(extension.get("byteOffset"), "meshopt byteOffset")?
                .unwrap_or_default();
        let source_length =
            extension_required_usize(extension.get("byteLength"), "meshopt byteLength")?;
        let source_end = source_offset.checked_add(source_length).ok_or_else(|| {
            invalid(format!(
                "bufferView {view_index} compressed range overflows"
            ))
        })?;
        let count = extension_required_usize(extension.get("count"), "meshopt count")?;
        let stride = extension_required_usize(extension.get("byteStride"), "meshopt byteStride")?;
        let expected_length = count
            .checked_mul(stride)
            .ok_or_else(|| invalid(format!("bufferView {view_index} decoded length overflows")))?;
        if expected_length != destination_length {
            return Err(invalid(format!(
                "bufferView {view_index} decoded length {expected_length} does not match declared {destination_length}"
            )));
        }

        let source = buffers
            .get(source_buffer)
            .and_then(|buffer| buffer.get(source_offset..source_end))
            .ok_or_else(|| {
                invalid(format!(
                    "bufferView {view_index} compressed data exceeds buffer {source_buffer}"
                ))
            })?
            .to_vec();
        let destination = buffers
            .get_mut(destination_buffer)
            .and_then(|buffer| buffer.get_mut(destination_offset..destination_end))
            .ok_or_else(|| {
                invalid(format!(
                    "bufferView {view_index} output exceeds buffer {destination_buffer}"
                ))
            })?;

        let mode = extension
            .get("mode")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid(format!("bufferView {view_index} meshopt mode is missing")))?;
        let status = match mode {
            "ATTRIBUTES" => unsafe {
                meshopt::ffi::meshopt_decodeVertexBuffer(
                    destination.as_mut_ptr().cast(),
                    count,
                    stride,
                    source.as_ptr(),
                    source.len(),
                )
            },
            "TRIANGLES" => {
                let index_size = destination_length
                    .checked_div(count)
                    .filter(|size| *size == 2 || *size == 4)
                    .ok_or_else(|| {
                        invalid(format!(
                            "bufferView {view_index} meshopt triangle index width is unsupported"
                        ))
                    })?;
                unsafe {
                    meshopt::ffi::meshopt_decodeIndexBuffer(
                        destination.as_mut_ptr().cast(),
                        count,
                        index_size,
                        source.as_ptr(),
                        source.len(),
                    )
                }
            }
            other => {
                return Err(CorpusError::UnsupportedAccessor(format!(
                    "bufferView {view_index} uses unsupported EXT_meshopt_compression mode {other}"
                )));
            }
        };
        if status != 0 {
            return Err(invalid(format!(
                "bufferView {view_index} meshopt decode failed with status {status}"
            )));
        }

        match extension.get("filter").and_then(Value::as_str) {
            None | Some("NONE") => {}
            Some("EXPONENTIAL") => unsafe {
                meshopt::ffi::meshopt_decodeFilterExp(
                    destination.as_mut_ptr().cast(),
                    count,
                    stride,
                );
            },
            Some(filter) => {
                return Err(CorpusError::UnsupportedAccessor(format!(
                    "bufferView {view_index} uses unsupported EXT_meshopt_compression filter {filter}"
                )));
            }
        }
    }
    Ok(())
}

#[cfg(not(feature = "meshopt"))]
fn decode_meshopt_buffer_views(root: &Value, _buffers: &mut [Vec<u8>]) -> CorpusResult<()> {
    if array(root, "bufferViews")?.iter().any(|view| {
        view.get("extensions")
            .and_then(|extensions| extensions.get("EXT_meshopt_compression"))
            .is_some()
    }) {
        return Err(CorpusError::UnsupportedAccessor(
            "EXT_meshopt_compression requires the optional `meshopt` decode feature".into(),
        ));
    }
    Ok(())
}

#[cfg(feature = "meshopt")]
fn extension_required_usize(value: Option<&Value>, description: &str) -> CorpusResult<usize> {
    let value = value
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid(format!("{description} is missing or invalid")))?;
    usize::try_from(value).map_err(|_| invalid(format!("{description} exceeds addressable memory")))
}

#[cfg(feature = "meshopt")]
fn extension_optional_usize(
    value: Option<&Value>,
    description: &str,
) -> CorpusResult<Option<usize>> {
    value
        .map(|value| extension_required_usize(Some(value), description))
        .transpose()
}

fn validate_buffer_length(
    buffer: &Value,
    index: usize,
    path: &Path,
    actual: usize,
) -> CorpusResult<()> {
    let expected = buffer
        .get("byteLength")
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid(format!("buffer {index} has no byteLength")))?;
    if (actual as u64) < expected {
        return Err(CorpusError::ShortBuffer {
            path: PathBuf::from(path),
            expected,
            actual: actual as u64,
        });
    }
    Ok(())
}

fn read_vec3_f32(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
) -> CorpusResult<Vec<[f32; 3]>> {
    read_f32_arrays::<3>(root, buffers, accessor_index, semantic, "VEC3")
}

fn read_f32_arrays<const N: usize>(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
    expected_type: &str,
) -> CorpusResult<Vec<[f32; N]>> {
    let accessor = array(root, "accessors")?
        .get(accessor_index)
        .ok_or_else(|| invalid(format!("missing accessor {accessor_index}")))?;
    let component_type = u32_value(accessor, "componentType")?;
    let accessor_type = accessor
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("accessor {accessor_index} has no type")))?;
    if component_type != COMPONENT_F32 || accessor_type != expected_type {
        return Err(CorpusError::UnsupportedAccessor(format!(
            "{semantic} accessor {accessor_index} must be FLOAT {expected_type}, got component {component_type} {accessor_type}"
        )));
    }
    let count = usize_value(accessor, "count")?;
    let mut values = if accessor.get("bufferView").is_some() {
        let view = AccessorView::new_allowing_sparse(root, buffers, accessor_index)?;
        let decoded = view
            .elements(N * 4)?
            .map(|element| decode_finite_f32_array(element?, semantic, accessor_index))
            .collect::<CorpusResult<Vec<_>>>()?;
        decoded
    } else if accessor.get("sparse").is_some() {
        vec![[0.0; N]; count]
    } else {
        return Err(invalid(format!(
            "accessor {accessor_index} has neither bufferView nor sparse values"
        )));
    };

    if let Some(sparse) = accessor.get("sparse") {
        apply_sparse_f32_array_overrides(
            root,
            buffers,
            accessor_index,
            semantic,
            sparse,
            &mut values,
        )?;
    }
    Ok(values)
}

fn apply_sparse_f32_array_overrides<const N: usize>(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
    sparse: &Value,
    values: &mut [[f32; N]],
) -> CorpusResult<()> {
    let count = values.len();
    let sparse_count = usize_value(sparse, "count")?;
    let sparse_indices =
        validated_sparse_indices(root, buffers, accessor_index, sparse, sparse_count, count)?;

    let sparse_values = sparse
        .get("values")
        .ok_or_else(|| invalid(format!("sparse accessor {accessor_index} has no values")))?;
    let replacements = tightly_packed_elements(
        root,
        buffers,
        sparse_values,
        sparse_count,
        N * 4,
        &format!("sparse accessor {accessor_index} values"),
    )?
    .into_iter()
    .map(|element| decode_finite_f32_array(element, semantic, accessor_index))
    .collect::<CorpusResult<Vec<_>>>()?;

    for (index, replacement) in sparse_indices.into_iter().zip(replacements) {
        values[index as usize] = replacement;
    }
    Ok(())
}

fn validated_sparse_indices(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    sparse: &Value,
    sparse_count: usize,
    base_count: usize,
) -> CorpusResult<Vec<u32>> {
    if sparse_count == 0 || sparse_count > base_count {
        return Err(invalid(format!(
            "sparse accessor {accessor_index} count {sparse_count} must be between 1 and base count {base_count}"
        )));
    }
    let sparse_indices = read_sparse_indices(root, buffers, accessor_index, sparse, sparse_count)?;
    if sparse_indices.windows(2).any(|pair| pair[1] <= pair[0]) {
        return Err(invalid(format!(
            "sparse accessor {accessor_index} indices are not strictly increasing"
        )));
    }
    if let Some(index) = sparse_indices
        .iter()
        .copied()
        .find(|index| *index as usize >= base_count)
    {
        return Err(invalid(format!(
            "sparse accessor {accessor_index} index {index} exceeds base count {base_count}"
        )));
    }
    Ok(sparse_indices)
}

fn read_sparse_indices(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    sparse: &Value,
    sparse_count: usize,
) -> CorpusResult<Vec<u32>> {
    let indices = sparse
        .get("indices")
        .ok_or_else(|| invalid(format!("sparse accessor {accessor_index} has no indices")))?;
    let index_component = u32_value(indices, "componentType")?;
    let index_size = match index_component {
        COMPONENT_U8 => 1,
        COMPONENT_U16 => 2,
        COMPONENT_U32 => 4,
        other => {
            return Err(CorpusError::UnsupportedAccessor(format!(
                "sparse accessor {accessor_index} indices use component type {other}; only unsigned byte, short, or int are admitted"
            )));
        }
    };
    tightly_packed_elements(
        root,
        buffers,
        indices,
        sparse_count,
        index_size,
        &format!("sparse accessor {accessor_index} indices"),
    )?
    .into_iter()
    .map(|element| match index_size {
        1 => Ok(u32::from(element[0])),
        2 => Ok(u32::from(u16::from_le_bytes(
            element.try_into().expect("sparse index width is checked"),
        ))),
        4 => Ok(u32::from_le_bytes(
            element.try_into().expect("sparse index width is checked"),
        )),
        _ => unreachable!("sparse index width is constrained above"),
    })
    .collect()
}

fn decode_finite_f32_array<const N: usize>(
    element: &[u8],
    semantic: &str,
    accessor_index: usize,
) -> CorpusResult<[f32; N]> {
    let mut value = [0.0; N];
    for (component_index, component) in value.iter_mut().enumerate() {
        *component = read_f32(element, component_index * 4)?;
    }
    if value.iter().any(|component| !component.is_finite()) {
        return Err(invalid(format!(
            "{semantic} accessor {accessor_index} contains a non-finite value"
        )));
    }
    Ok(value)
}

fn tightly_packed_elements<'a>(
    root: &Value,
    buffers: &'a [Vec<u8>],
    descriptor: &Value,
    count: usize,
    element_size: usize,
    label: &str,
) -> CorpusResult<Vec<&'a [u8]>> {
    let view_index = usize_value(descriptor, "bufferView")?;
    let view = array(root, "bufferViews")?.get(view_index).ok_or_else(|| {
        invalid(format!(
            "{label} references missing bufferView {view_index}"
        ))
    })?;
    if view.get("byteStride").is_some() {
        return Err(invalid(format!(
            "{label} bufferView {view_index} must be tightly packed"
        )));
    }
    let buffer_index = usize_value(view, "buffer")?;
    let bytes = buffers
        .get(buffer_index)
        .ok_or_else(|| invalid(format!("{label} references missing buffer {buffer_index}")))?;
    let view_start = optional_usize(view, "byteOffset")?;
    let view_length = usize_value(view, "byteLength")?;
    let view_end = view_start
        .checked_add(view_length)
        .ok_or_else(|| range(format!("{label} bufferView range overflow")))?;
    if view_end > bytes.len() {
        return Err(range(format!(
            "{label} bufferView ends at {view_end}, buffer length is {}",
            bytes.len()
        )));
    }
    let start = view_start
        .checked_add(optional_usize(descriptor, "byteOffset")?)
        .ok_or_else(|| range(format!("{label} offset overflow")))?;
    let byte_length = count
        .checked_mul(element_size)
        .ok_or_else(|| range(format!("{label} length overflow")))?;
    let end = start
        .checked_add(byte_length)
        .ok_or_else(|| range(format!("{label} range overflow")))?;
    if end > view_end || end > bytes.len() {
        return Err(range(format!(
            "{label} ends at {end}, beyond bufferView end {view_end}"
        )));
    }
    (0..count)
        .map(|index| {
            let element_start = start + index * element_size;
            let element_end = element_start + element_size;
            bytes
                .get(element_start..element_end)
                .ok_or_else(|| range(format!("{label} element {index} is out of range")))
        })
        .collect()
}

fn read_vec2_f32(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
) -> CorpusResult<Vec<[f32; 2]>> {
    read_f32_arrays::<2>(root, buffers, accessor_index, semantic, "VEC2")
}

fn read_vec4_f32(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
) -> CorpusResult<Vec<[f32; 4]>> {
    read_f32_arrays::<4>(root, buffers, accessor_index, semantic, "VEC4")
}

fn read_joints_0(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
) -> CorpusResult<Vec<[u16; 4]>> {
    read_unsigned_arrays::<4>(
        root,
        buffers,
        accessor_index,
        "JOINTS_0",
        "VEC4",
        &[COMPONENT_U8, COMPONENT_U16],
    )
    .map(|values| {
        values
            .into_iter()
            .map(|value| value.map(|component| component as u16))
            .collect()
    })
}

fn read_weights_0(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
) -> CorpusResult<Vec<[f32; 4]>> {
    let accessor = array(root, "accessors")?
        .get(accessor_index)
        .ok_or_else(|| invalid(format!("missing accessor {accessor_index}")))?;
    let component_type = u32_value(accessor, "componentType")?;
    let accessor_type = accessor
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("accessor {accessor_index} has no type")))?;
    let normalized = match accessor.get("normalized") {
        None => false,
        Some(value) => value.as_bool().ok_or_else(|| {
            invalid(format!(
                "WEIGHTS_0 accessor {accessor_index} normalized flag is not Boolean"
            ))
        })?,
    };
    let weights = match (component_type, accessor_type, normalized) {
        (COMPONENT_F32, "VEC4", false) => {
            read_vec4_f32(root, buffers, accessor_index, "WEIGHTS_0")?
        }
        (COMPONENT_U8 | COMPONENT_U16, "VEC4", true) => read_normalized_unsigned_arrays::<4>(
            root,
            buffers,
            accessor_index,
            "WEIGHTS_0",
            "VEC4",
            component_type,
        )?,
        _ => {
            return Err(CorpusError::UnsupportedAccessor(format!(
                "WEIGHTS_0 accessor {accessor_index} must be FLOAT VEC4 without normalization or normalized unsigned-byte/unsigned-short VEC4, got component {component_type} {accessor_type} normalized={normalized}"
            )));
        }
    };
    if weights.iter().any(|weight| {
        weight
            .iter()
            .any(|component| !(0.0..=1.0).contains(component))
            || (weight.iter().sum::<f32>() - 1.0).abs() > 1.0e-4
    }) {
        return Err(invalid(format!(
            "WEIGHTS_0 accessor {accessor_index} contains values outside [0, 1] or a vector that does not sum to 1"
        )));
    }
    Ok(weights)
}

fn read_tex_coord_0(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
) -> CorpusResult<Vec<[f32; 2]>> {
    let accessor = array(root, "accessors")?
        .get(accessor_index)
        .ok_or_else(|| invalid(format!("missing accessor {accessor_index}")))?;
    let component_type = u32_value(accessor, "componentType")?;
    let accessor_type = accessor
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("accessor {accessor_index} has no type")))?;
    let normalized = match accessor.get("normalized") {
        None => false,
        Some(value) => value.as_bool().ok_or_else(|| {
            invalid(format!(
                "TEXCOORD_0 accessor {accessor_index} normalized flag is not Boolean"
            ))
        })?,
    };
    match (component_type, accessor_type, normalized) {
        (COMPONENT_F32, "VEC2", false) => {
            read_vec2_f32(root, buffers, accessor_index, "TEXCOORD_0")
        }
        (COMPONENT_U8 | COMPONENT_U16, "VEC2", true) => {
            read_normalized_unsigned_arrays::<2>(
                root,
                buffers,
                accessor_index,
                "TEXCOORD_0",
                "VEC2",
                component_type,
            )
        }
        _ => Err(CorpusError::UnsupportedAccessor(format!(
            "TEXCOORD_0 accessor {accessor_index} must be FLOAT VEC2 without normalization or normalized unsigned-byte/unsigned-short VEC2, got component {component_type} {accessor_type} normalized={normalized}"
        ))),
    }
}

fn read_mat4_f32(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
) -> CorpusResult<Vec<[f32; 16]>> {
    read_f32_arrays::<16>(root, buffers, accessor_index, semantic, "MAT4")
}

fn validate_unit_quaternions(accessor_index: usize, rotations: &[[f32; 4]]) -> CorpusResult<()> {
    if rotations.iter().any(|rotation| {
        let length_squared = rotation
            .iter()
            .map(|component| component * component)
            .sum::<f32>();
        (length_squared - 1.0).abs() > 1.0e-4
    }) {
        Err(invalid(format!(
            "animation rotation output accessor {accessor_index} contains a non-unit quaternion"
        )))
    } else {
        Ok(())
    }
}

fn read_color_0(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
) -> CorpusResult<Vec<[f32; 4]>> {
    let accessor = array(root, "accessors")?
        .get(accessor_index)
        .ok_or_else(|| invalid(format!("missing accessor {accessor_index}")))?;
    let component_type = u32_value(accessor, "componentType")?;
    let accessor_type = accessor
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("accessor {accessor_index} has no type")))?;
    let normalized = match accessor.get("normalized") {
        None => false,
        Some(value) => value.as_bool().ok_or_else(|| {
            invalid(format!(
                "COLOR_0 accessor {accessor_index} normalized flag is not Boolean"
            ))
        })?,
    };
    let colors = match (component_type, accessor_type, normalized) {
        (COMPONENT_F32, "VEC3", false) => {
            read_f32_arrays::<3>(root, buffers, accessor_index, "COLOR_0", "VEC3")?
                .into_iter()
                .map(|value| [value[0], value[1], value[2], 1.0])
                .collect()
        }
        (COMPONENT_F32, "VEC4", false) => {
            read_f32_arrays::<4>(root, buffers, accessor_index, "COLOR_0", "VEC4")?
        }
        (COMPONENT_U8 | COMPONENT_U16, "VEC3", true) => read_normalized_unsigned_arrays::<3>(
            root,
            buffers,
            accessor_index,
            "COLOR_0",
            "VEC3",
            component_type,
        )?
        .into_iter()
        .map(|value| [value[0], value[1], value[2], 1.0])
        .collect(),
        (COMPONENT_U8 | COMPONENT_U16, "VEC4", true) => read_normalized_unsigned_arrays::<4>(
            root,
            buffers,
            accessor_index,
            "COLOR_0",
            "VEC4",
            component_type,
        )?,
        _ => {
            return Err(CorpusError::UnsupportedAccessor(format!(
                "COLOR_0 accessor {accessor_index} must be FLOAT VEC3/VEC4 without normalization or normalized unsigned-byte/unsigned-short VEC3/VEC4, got component {component_type} {accessor_type} normalized={normalized}"
            )));
        }
    };
    colors
        .into_iter()
        .map(|color| {
            if color
                .iter()
                .any(|component| !component.is_finite() || !(0.0..=1.0).contains(component))
            {
                return Err(invalid(format!(
                    "COLOR_0 accessor {accessor_index} contains a component outside finite [0, 1]"
                )));
            }
            Ok(color)
        })
        .collect()
}

fn read_normalized_unsigned_arrays<const N: usize>(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
    accessor_type: &str,
    component_type: u32,
) -> CorpusResult<Vec<[f32; N]>> {
    let denominator = match component_type {
        COMPONENT_U8 => f32::from(u8::MAX),
        COMPONENT_U16 => f32::from(u16::MAX),
        _ => unreachable!("caller constrains normalized color component type"),
    };
    read_unsigned_arrays::<N>(
        root,
        buffers,
        accessor_index,
        semantic,
        accessor_type,
        &[component_type],
    )
    .map(|colors| {
        colors
            .into_iter()
            .map(|color| color.map(|component| component as f32 / denominator))
            .collect()
    })
}

fn read_direction_attribute<const N: usize>(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
    accessor_type: &str,
) -> CorpusResult<Vec<[f32; N]>> {
    let accessor = array(root, "accessors")?
        .get(accessor_index)
        .ok_or_else(|| invalid(format!("missing accessor {accessor_index}")))?;
    let component_type = u32_value(accessor, "componentType")?;
    let actual_type = accessor
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("accessor {accessor_index} has no type")))?;
    let normalized = match accessor.get("normalized") {
        None => false,
        Some(value) => value.as_bool().ok_or_else(|| {
            invalid(format!(
                "{semantic} accessor {accessor_index} normalized flag is not Boolean"
            ))
        })?,
    };
    match (component_type, actual_type, normalized) {
        (COMPONENT_F32, actual, false) if actual == accessor_type => {
            read_f32_arrays::<N>(root, buffers, accessor_index, semantic, accessor_type)
        }
        (COMPONENT_I8 | COMPONENT_I16, actual, true) if actual == accessor_type => {
            read_normalized_signed_arrays::<N>(
                root,
                buffers,
                accessor_index,
                semantic,
                accessor_type,
                component_type,
            )
        }
        _ => Err(CorpusError::UnsupportedAccessor(format!(
            "{semantic} accessor {accessor_index} must be FLOAT {accessor_type} without normalization or normalized byte/short {accessor_type}, got component {component_type} {actual_type} normalized={normalized}"
        ))),
    }
}

fn read_normalized_signed_arrays<const N: usize>(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
    accessor_type: &str,
    component_type: u32,
) -> CorpusResult<Vec<[f32; N]>> {
    let denominator = match component_type {
        COMPONENT_I8 => f32::from(i8::MAX),
        COMPONENT_I16 => f32::from(i16::MAX),
        _ => unreachable!("caller constrains normalized signed component type"),
    };
    read_signed_arrays::<N>(
        root,
        buffers,
        accessor_index,
        semantic,
        accessor_type,
        &[component_type],
    )
    .map(|vectors| {
        vectors
            .into_iter()
            .map(|vector| vector.map(|component| (component as f32 / denominator).max(-1.0)))
            .collect()
    })
}

fn read_scalar_f32(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
) -> CorpusResult<Vec<f32>> {
    Ok(
        read_f32_arrays::<1>(root, buffers, accessor_index, semantic, "SCALAR")?
            .into_iter()
            .map(|value| value[0])
            .collect(),
    )
}

fn read_indices(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
) -> CorpusResult<Vec<u32>> {
    read_unsigned_arrays::<1>(
        root,
        buffers,
        accessor_index,
        "index",
        "SCALAR",
        &[COMPONENT_U8, COMPONENT_U16, COMPONENT_U32],
    )
    .map(|values| values.into_iter().map(|value| value[0]).collect())
}

fn read_unsigned_arrays<const N: usize>(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
    expected_type: &str,
    allowed_components: &[u32],
) -> CorpusResult<Vec<[u32; N]>> {
    let accessor = array(root, "accessors")?
        .get(accessor_index)
        .ok_or_else(|| invalid(format!("missing accessor {accessor_index}")))?;
    let component_type = u32_value(accessor, "componentType")?;
    let accessor_type = accessor
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("accessor {accessor_index} has no type")))?;
    if !allowed_components.contains(&component_type) || accessor_type != expected_type {
        return Err(CorpusError::UnsupportedAccessor(format!(
            "{semantic} accessor {accessor_index} must use an admitted unsigned component and {expected_type}, got component {component_type} {accessor_type}"
        )));
    }

    let count = usize_value(accessor, "count")?;
    let component_size = component_size(component_type)?;
    let mut values = if accessor.get("bufferView").is_some() {
        let view = AccessorView::new_allowing_sparse(root, buffers, accessor_index)?;
        let decoded = view
            .elements(N * component_size)?
            .map(|element| decode_unsigned_array(element?, component_size))
            .collect::<CorpusResult<Vec<_>>>()?;
        decoded
    } else if accessor.get("sparse").is_some() {
        vec![[0; N]; count]
    } else {
        return Err(invalid(format!(
            "accessor {accessor_index} has neither bufferView nor sparse values"
        )));
    };

    if let Some(sparse) = accessor.get("sparse") {
        let sparse_count = usize_value(sparse, "count")?;
        let sparse_indices =
            validated_sparse_indices(root, buffers, accessor_index, sparse, sparse_count, count)?;
        let sparse_values = sparse
            .get("values")
            .ok_or_else(|| invalid(format!("sparse accessor {accessor_index} has no values")))?;
        let replacements = tightly_packed_elements(
            root,
            buffers,
            sparse_values,
            sparse_count,
            N * component_size,
            &format!("sparse accessor {accessor_index} values"),
        )?
        .into_iter()
        .map(|element| decode_unsigned_array(element, component_size))
        .collect::<CorpusResult<Vec<_>>>()?;
        for (index, replacement) in sparse_indices.into_iter().zip(replacements) {
            values[index as usize] = replacement;
        }
    }
    Ok(values)
}

fn decode_unsigned_array<const N: usize>(
    element: &[u8],
    component_size: usize,
) -> CorpusResult<[u32; N]> {
    let mut value = [0; N];
    for (component_index, component) in value.iter_mut().enumerate() {
        let offset = component_index * component_size;
        *component = match component_size {
            1 => u32::from(element[offset]),
            2 => u32::from(u16::from_le_bytes(
                element[offset..offset + 2]
                    .try_into()
                    .expect("component size is checked"),
            )),
            4 => u32::from_le_bytes(
                element[offset..offset + 4]
                    .try_into()
                    .expect("component size is checked"),
            ),
            _ => {
                return Err(CorpusError::UnsupportedAccessor(format!(
                    "unsigned accessor component width {component_size} is unsupported"
                )));
            }
        };
    }
    Ok(value)
}

fn read_signed_arrays<const N: usize>(
    root: &Value,
    buffers: &[Vec<u8>],
    accessor_index: usize,
    semantic: &str,
    expected_type: &str,
    allowed_components: &[u32],
) -> CorpusResult<Vec<[i32; N]>> {
    let accessor = array(root, "accessors")?
        .get(accessor_index)
        .ok_or_else(|| invalid(format!("missing accessor {accessor_index}")))?;
    let component_type = u32_value(accessor, "componentType")?;
    let accessor_type = accessor
        .get("type")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("accessor {accessor_index} has no type")))?;
    if !allowed_components.contains(&component_type) || accessor_type != expected_type {
        return Err(CorpusError::UnsupportedAccessor(format!(
            "{semantic} accessor {accessor_index} must use an admitted signed component and {expected_type}, got component {component_type} {accessor_type}"
        )));
    }

    let count = usize_value(accessor, "count")?;
    let component_size = component_size(component_type)?;
    let mut values = if accessor.get("bufferView").is_some() {
        let view = AccessorView::new_allowing_sparse(root, buffers, accessor_index)?;
        let decoded = view
            .elements(N * component_size)?
            .map(|element| decode_signed_array(element?, component_size))
            .collect::<CorpusResult<Vec<_>>>()?;
        decoded
    } else if accessor.get("sparse").is_some() {
        vec![[0; N]; count]
    } else {
        return Err(invalid(format!(
            "accessor {accessor_index} has neither bufferView nor sparse values"
        )));
    };

    if let Some(sparse) = accessor.get("sparse") {
        let sparse_count = usize_value(sparse, "count")?;
        let sparse_indices =
            validated_sparse_indices(root, buffers, accessor_index, sparse, sparse_count, count)?;
        let sparse_values = sparse
            .get("values")
            .ok_or_else(|| invalid(format!("sparse accessor {accessor_index} has no values")))?;
        let replacements = tightly_packed_elements(
            root,
            buffers,
            sparse_values,
            sparse_count,
            N * component_size,
            &format!("sparse accessor {accessor_index} values"),
        )?
        .into_iter()
        .map(|element| decode_signed_array(element, component_size))
        .collect::<CorpusResult<Vec<_>>>()?;
        for (index, replacement) in sparse_indices.into_iter().zip(replacements) {
            values[index as usize] = replacement;
        }
    }
    Ok(values)
}

fn decode_signed_array<const N: usize>(
    element: &[u8],
    component_size: usize,
) -> CorpusResult<[i32; N]> {
    let mut value = [0; N];
    for (component_index, component) in value.iter_mut().enumerate() {
        let offset = component_index * component_size;
        *component = match component_size {
            1 => i32::from(i8::from_le_bytes([element[offset]])),
            2 => i32::from(i16::from_le_bytes(
                element[offset..offset + 2]
                    .try_into()
                    .expect("component size is checked"),
            )),
            _ => {
                return Err(CorpusError::UnsupportedAccessor(format!(
                    "signed accessor component width {component_size} is unsupported"
                )));
            }
        };
    }
    Ok(value)
}

struct AccessorView<'a> {
    bytes: &'a [u8],
    start: usize,
    count: usize,
    stride: usize,
    view_end: usize,
}

impl<'a> AccessorView<'a> {
    fn new_allowing_sparse(
        root: &'a Value,
        buffers: &'a [Vec<u8>],
        accessor_index: usize,
    ) -> CorpusResult<Self> {
        let accessor = array(root, "accessors")?
            .get(accessor_index)
            .ok_or_else(|| invalid(format!("missing accessor {accessor_index}")))?;
        let view_index = usize_value(accessor, "bufferView")?;
        let view = array(root, "bufferViews")?
            .get(view_index)
            .ok_or_else(|| invalid(format!("missing bufferView {view_index}")))?;
        let buffer_index = usize_value(view, "buffer")?;
        let bytes = buffers
            .get(buffer_index)
            .ok_or_else(|| invalid(format!("missing buffer {buffer_index}")))?;
        let view_start = optional_usize(view, "byteOffset")?;
        let view_length = usize_value(view, "byteLength")?;
        let view_end = view_start
            .checked_add(view_length)
            .ok_or_else(|| range("bufferView range overflow"))?;
        if view_end > bytes.len() {
            return Err(range(format!(
                "bufferView {view_index} ends at {view_end}, buffer length is {}",
                bytes.len()
            )));
        }
        let accessor_offset = optional_usize(accessor, "byteOffset")?;
        let start = view_start
            .checked_add(accessor_offset)
            .ok_or_else(|| range("accessor offset overflow"))?;
        if start > view_end {
            return Err(range(format!(
                "accessor {accessor_index} starts at {start}, beyond bufferView end {view_end}"
            )));
        }
        let component_type = u32_value(accessor, "componentType")?;
        let component_size = component_size(component_type)?;
        let component_count = component_count(
            accessor
                .get("type")
                .and_then(Value::as_str)
                .ok_or_else(|| invalid(format!("accessor {accessor_index} has no type")))?,
        )?;
        let element_size = component_size
            .checked_mul(component_count)
            .ok_or_else(|| range("accessor element size overflow"))?;
        let stride = match view.get("byteStride") {
            Some(value) => usize_from_value(value, "byteStride")?,
            None => element_size,
        };
        if stride < element_size {
            return Err(range(format!(
                "accessor {accessor_index} stride {stride} is smaller than element size {element_size}"
            )));
        }

        Ok(Self {
            bytes,
            start,
            count: usize_value(accessor, "count")?,
            stride,
            view_end,
        })
    }

    fn elements(
        &'a self,
        element_size: usize,
    ) -> CorpusResult<impl Iterator<Item = CorpusResult<&'a [u8]>> + 'a> {
        if self.count > 0 {
            let final_offset = (self.count - 1)
                .checked_mul(self.stride)
                .ok_or_else(|| range("accessor iteration overflow"))?;
            let final_start = self
                .start
                .checked_add(final_offset)
                .ok_or_else(|| range("accessor iteration overflow"))?;
            let final_end = final_start
                .checked_add(element_size)
                .ok_or_else(|| range("accessor final element overflow"))?;
            if final_end > self.view_end || final_end > self.bytes.len() {
                return Err(range(format!(
                    "accessor final byte {final_end} exceeds view end {}",
                    self.view_end
                )));
            }
        }

        Ok((0..self.count).map(move |index| {
            let start = self
                .start
                .checked_add(
                    index
                        .checked_mul(self.stride)
                        .expect("the final accessor offset is checked above"),
                )
                .expect("the final accessor start is checked above");
            let end = start
                .checked_add(element_size)
                .expect("the final accessor end is checked above");
            self.bytes
                .get(start..end)
                .ok_or_else(|| range(format!("accessor element {index} is out of range")))
        }))
    }
}

fn bounds(positions: &[[f32; 3]]) -> CorpusResult<DecodedBounds> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for position in positions {
        for axis in 0..3 {
            min[axis] = min[axis].min(position[axis]);
            max[axis] = max[axis].max(position[axis]);
        }
    }
    if min
        .iter()
        .chain(max.iter())
        .any(|component| !component.is_finite())
    {
        return Err(invalid("decoded bounds are not finite"));
    }
    Ok(DecodedBounds { min, max })
}

fn array<'a>(value: &'a Value, key: &str) -> CorpusResult<&'a Vec<Value>> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| invalid(format!("missing `{key}` array")))
}

fn index_value(value: Option<&Value>, label: &str) -> CorpusResult<usize> {
    let value = value
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid(format!("missing or invalid {label}")))?;
    usize::try_from(value).map_err(|_| invalid(format!("{label} exceeds platform range")))
}

fn usize_value(value: &Value, key: &str) -> CorpusResult<usize> {
    value
        .get(key)
        .ok_or_else(|| invalid(format!("missing `{key}`")))
        .and_then(|value| usize_from_value(value, key))
}

fn optional_usize(value: &Value, key: &str) -> CorpusResult<usize> {
    value
        .get(key)
        .map_or(Ok(0), |value| usize_from_value(value, key))
}

fn usize_from_value(value: &Value, label: &str) -> CorpusResult<usize> {
    let value = value
        .as_u64()
        .ok_or_else(|| invalid(format!("`{label}` is not an unsigned integer")))?;
    usize::try_from(value).map_err(|_| invalid(format!("`{label}` exceeds platform range")))
}

fn u32_value(value: &Value, key: &str) -> CorpusResult<u32> {
    let value = value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| invalid(format!("missing or invalid `{key}`")))?;
    u32::try_from(value).map_err(|_| invalid(format!("`{key}` exceeds 32-bit range")))
}

fn component_size(component_type: u32) -> CorpusResult<usize> {
    match component_type {
        COMPONENT_I8 | COMPONENT_U8 => Ok(1),
        COMPONENT_I16 | COMPONENT_U16 => Ok(2),
        COMPONENT_U32 | COMPONENT_F32 => Ok(4),
        other => Err(CorpusError::UnsupportedAccessor(format!(
            "unknown component type {other}"
        ))),
    }
}

fn component_count(accessor_type: &str) -> CorpusResult<usize> {
    match accessor_type {
        "SCALAR" => Ok(1),
        "VEC2" => Ok(2),
        "VEC3" => Ok(3),
        "VEC4" | "MAT2" => Ok(4),
        "MAT3" => Ok(9),
        "MAT4" => Ok(16),
        other => Err(CorpusError::UnsupportedAccessor(format!(
            "unknown accessor type {other}"
        ))),
    }
}

fn read_f32(bytes: &[u8], offset: usize) -> CorpusResult<f32> {
    let value = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| range("truncated f32 component"))?;
    Ok(f32::from_le_bytes(
        value.try_into().expect("slice length is checked"),
    ))
}

fn invalid(message: impl Into<String>) -> CorpusError {
    CorpusError::InvalidDocument(message.into())
}

fn range(message: impl Into<String>) -> CorpusError {
    CorpusError::AccessorRange(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_required_extension_absent_from_used_inventory() {
        let root: Value =
            serde_json::from_str(r#"{"extensionsRequired":["VENDOR_required_but_unlisted"]}"#)
                .expect("fixture JSON");
        let error = validate_required_extensions(&root)
            .expect_err("required extension must also be listed as used");
        assert!(error.to_string().contains("absent from extensionsUsed"));
    }

    #[test]
    fn rejects_unknown_required_extension_before_document_decode() {
        let root: Value = serde_json::from_str(
            r#"{
                "extensionsUsed":["VENDOR_unknown"],
                "extensionsRequired":["VENDOR_unknown"]
            }"#,
        )
        .expect("fixture JSON");
        let error = validate_required_extensions(&root)
            .expect_err("unknown required extension must reject");
        assert!(matches!(
            error,
            CorpusError::UnsupportedRequiredExtension(extension)
                if extension == "VENDOR_unknown"
        ));
    }

    #[test]
    fn permits_unknown_used_extension_when_it_is_not_required() {
        let root: Value =
            serde_json::from_str(r#"{"extensionsUsed":["VENDOR_optional_and_unknown"]}"#)
                .expect("fixture JSON");
        validate_required_extensions(&root)
            .expect("unknown optional extension remains inspectable");
    }

    #[test]
    fn meshopt_required_support_tracks_decode_feature() {
        let root: Value = serde_json::from_str(
            r#"{
                "extensionsUsed":["EXT_meshopt_compression"],
                "extensionsRequired":["EXT_meshopt_compression"]
            }"#,
        )
        .expect("fixture JSON");
        let result = validate_required_extensions(&root);
        if cfg!(feature = "meshopt") {
            result.expect("meshopt feature admits its required extension");
        } else {
            assert!(matches!(
                result,
                Err(CorpusError::UnsupportedRequiredExtension(extension))
                    if extension == "EXT_meshopt_compression"
            ));
        }
    }

    #[test]
    fn directional_light_extension_is_supported_only_as_source_evidence() {
        let root = serde_json::json!({
            "extensionsUsed": ["KHR_lights_punctual"],
            "extensionsRequired": ["KHR_lights_punctual"]
        });
        validate_required_extensions(&root)
            .expect("the bounded directional source profile recognizes the extension");

        let point_root = serde_json::json!({
            "extensionsUsed": ["KHR_lights_punctual"],
            "extensions": {
                "KHR_lights_punctual": {
                    "lights": [{ "type": "point" }]
                }
            }
        });
        let error = decode_directional_lights(&point_root)
            .expect_err("point lights remain outside the directional source profile");
        assert!(matches!(error, CorpusError::UnsupportedSourceFeature(_)));
    }

    #[test]
    fn buffer_view_image_requires_mime_type() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":4}],
                "images":[{"bufferView":0}]
            }"#,
        )
        .expect("fixture JSON");
        let error = decode_texture_material_evidence(&root, &[vec![0_u8; 4]])
            .expect_err("embedded image without mime type must fail");
        assert!(error.to_string().contains("has no mimeType"));
    }

    #[test]
    fn texture_rejects_missing_image_reference() {
        let root: Value =
            serde_json::from_str(r#"{"textures":[{"source":0}]}"#).expect("fixture JSON");
        let error = decode_texture_material_evidence(&root, &[])
            .expect_err("missing image reference must fail");
        assert!(error.to_string().contains("references missing image 0"));
    }

    #[test]
    fn material_rejects_missing_base_color_texture_reference() {
        let root: Value = serde_json::from_str(
            r#"{
                "materials":[{
                    "pbrMetallicRoughness":{"baseColorTexture":{"index":0}}
                }]
            }"#,
        )
        .expect("fixture JSON");
        let error = decode_texture_material_evidence(&root, &[])
            .expect_err("missing texture reference must fail");
        assert!(error
            .to_string()
            .contains("references missing base color texture 0"));
    }

    #[test]
    fn material_defaults_are_retained_as_source_evidence() {
        let root: Value = serde_json::from_str(r#"{"materials":[{}]}"#).expect("fixture JSON");
        let evidence =
            decode_texture_material_evidence(&root, &[]).expect("material defaults should decode");

        assert_eq!(evidence.materials.len(), 1);
        assert_eq!(evidence.materials[0].base_color_factor, [1.0; 4]);
        assert_eq!(evidence.materials[0].metallic_factor, 1.0);
        assert_eq!(evidence.materials[0].roughness_factor, 1.0);
        assert_eq!(evidence.materials[0].base_color_texture, None);
        assert_eq!(evidence.materials[0].metallic_roughness_texture, None);
        assert_eq!(evidence.materials[0].normal_texture, None);
        assert!(!evidence.materials[0].double_sided);
    }

    #[test]
    fn material_rejects_factors_outside_unit_interval() {
        for pbr in [
            r#"{"baseColorFactor":[1.0,1.0,1.0,1.1]}"#,
            r#"{"metallicFactor":-0.1}"#,
            r#"{"roughnessFactor":1.1}"#,
        ] {
            let root: Value = serde_json::from_str(&format!(
                r#"{{"materials":[{{"pbrMetallicRoughness":{pbr}}}]}}"#
            ))
            .expect("fixture JSON");
            assert!(
                decode_texture_material_evidence(&root, &[]).is_err(),
                "out-of-range material factor must reject: {pbr}"
            );
        }
    }

    #[test]
    fn rejects_index_outside_position_range() {
        let json = br#"{
            "asset":{"version":"2.0"},
            "buffers":[{"uri":"mesh.bin","byteLength":39}],
            "bufferViews":[
                {"buffer":0,"byteOffset":0,"byteLength":36},
                {"buffer":0,"byteOffset":36,"byteLength":3}
            ],
            "accessors":[
                {"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"},
                {"bufferView":1,"componentType":5121,"count":3,"type":"SCALAR"}
            ],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1}]}]
        }"#;
        let root: Value = serde_json::from_slice(json).expect("fixture JSON");
        let mut bytes = vec![0_u8; 39];
        bytes[36..].copy_from_slice(&[0, 1, 3]);
        let error = decode_document(&root, &[bytes]).expect_err("index must fail");
        assert!(error.to_string().contains("exceeds vertex count"));
    }

    #[test]
    fn rejects_accessor_that_exceeds_its_buffer_view() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":12}],
                "accessors":[
                    {"bufferView":0,"componentType":5126,"count":2,"type":"VEC3"}
                ]
            }"#,
        )
        .expect("fixture JSON");
        let buffers = [vec![0_u8; 24]];

        let error = read_vec3_f32(&root, &buffers, 0, "POSITION")
            .expect_err("accessor must remain inside its buffer view");

        assert!(matches!(error, CorpusError::AccessorRange(_)));
    }

    #[test]
    fn rejects_stride_smaller_than_element_size() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":12,"byteStride":8}],
                "accessors":[
                    {"bufferView":0,"componentType":5126,"count":1,"type":"VEC3"}
                ]
            }"#,
        )
        .expect("fixture JSON");
        let buffers = [vec![0_u8; 12]];

        let error =
            read_vec3_f32(&root, &buffers, 0, "POSITION").expect_err("stride must be rejected");

        assert!(matches!(error, CorpusError::AccessorRange(_)));
        assert!(error.to_string().contains("smaller than element size"));
    }

    #[test]
    fn recognizes_all_core_component_widths() {
        assert_eq!(component_size(5_120).expect("BYTE"), 1);
        assert_eq!(component_size(COMPONENT_U8).expect("UNSIGNED_BYTE"), 1);
        assert_eq!(component_size(5_122).expect("SHORT"), 2);
        assert_eq!(component_size(COMPONENT_U16).expect("UNSIGNED_SHORT"), 2);
        assert_eq!(component_size(COMPONENT_U32).expect("UNSIGNED_INT"), 4);
        assert_eq!(component_size(COMPONENT_F32).expect("FLOAT"), 4);
    }

    #[test]
    fn primitive_modes_enforce_their_own_element_count_rules() {
        for (mode, count) in [(0, 1), (1, 2), (2, 2), (3, 2), (4, 3), (5, 3), (6, 3)] {
            validate_primitive_element_count(mode, count).expect("valid topology count");
        }
        for (mode, count) in [(0, 0), (1, 3), (2, 1), (3, 1), (4, 4), (5, 2), (6, 2)] {
            let error = validate_primitive_element_count(mode, count)
                .expect_err("invalid topology count must reject");
            assert!(error.to_string().contains("invalid element count"));
        }
    }

    #[test]
    fn animation_times_reject_negative_first_key() {
        let error = validate_animation_times(0, 0, &[-0.25, 0.5])
            .expect_err("negative animation time must reject");
        assert!(error.to_string().contains("nonnegative first key time"));
    }

    #[test]
    fn cubic_animation_output_requires_three_values_per_key() {
        let error = split_animation_vec3_output(
            0,
            0,
            &[0.0, 1.0],
            vec![[0.0; 3]; 5],
            "translations",
            AnimationInterpolation::CubicSpline,
        )
        .expect_err("incomplete cubic tangent triplet must reject");
        assert!(error.to_string().contains("expected 6 for CubicSpline"));
    }

    #[test]
    fn unknown_animation_interpolation_rejects_explicitly() {
        let error = parse_animation_interpolation(0, 0, "CATMULLROMSPLINE")
            .expect_err("unknown interpolation must reject");
        assert!(error.to_string().contains("unknown `CATMULLROMSPLINE`"));
    }

    #[test]
    fn rotation_output_rejects_non_unit_quaternion() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":16}],
                "accessors":[
                    {"bufferView":0,"componentType":5126,"count":1,"type":"VEC4"}
                ]
            }"#,
        )
        .expect("fixture JSON");
        let rotation = [0.0_f32, 0.0, 0.0, 0.5];
        let bytes = rotation
            .iter()
            .flat_map(|component| component.to_le_bytes())
            .collect::<Vec<_>>();

        let rotations = read_vec4_f32(&root, &[bytes], 0, "animation rotation output")
            .expect("VEC4 source values");
        let error =
            validate_unit_quaternions(0, &rotations).expect_err("non-unit quaternion must reject");
        assert!(error.to_string().contains("non-unit quaternion"));
    }

    #[test]
    fn color_vec4_preserves_authored_alpha() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":16}],
                "accessors":[
                    {"bufferView":0,"componentType":5126,"count":1,"type":"VEC4"}
                ]
            }"#,
        )
        .expect("fixture JSON");
        let color = [0.25_f32, 0.5, 0.75, 0.125];
        let bytes = color
            .iter()
            .flat_map(|component| component.to_le_bytes())
            .collect::<Vec<_>>();

        assert_eq!(read_color_0(&root, &[bytes], 0).expect("COLOR_0"), [color]);
    }

    #[test]
    fn normalized_unsigned_byte_color_vec3_uses_opaque_alpha() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":3}],
                "accessors":[{
                    "bufferView":0,"componentType":5121,"normalized":true,
                    "count":1,"type":"VEC3"
                }]
            }"#,
        )
        .expect("fixture JSON");

        let colors = read_color_0(&root, &[vec![0, 128, 255]], 0).expect("COLOR_0");
        assert_eq!(colors, [[0.0, 128.0 / 255.0, 1.0, 1.0]]);
    }

    #[test]
    fn normalized_unsigned_short_color_vec4_preserves_alpha() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":8}],
                "accessors":[{
                    "bufferView":0,"componentType":5123,"normalized":true,
                    "count":1,"type":"VEC4"
                }]
            }"#,
        )
        .expect("fixture JSON");
        let source = [0_u16, 16_384, 32_768, 65_535];
        let bytes = source
            .iter()
            .flat_map(|component| component.to_le_bytes())
            .collect::<Vec<_>>();

        let colors = read_color_0(&root, &[bytes], 0).expect("COLOR_0");
        assert_eq!(
            colors,
            [[0.0, 16_384.0 / 65_535.0, 32_768.0 / 65_535.0, 1.0,]]
        );
    }

    #[test]
    fn integer_color_requires_explicit_normalization() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":3}],
                "accessors":[{
                    "bufferView":0,"componentType":5121,"count":1,"type":"VEC3"
                }]
            }"#,
        )
        .expect("fixture JSON");

        let error = read_color_0(&root, &[vec![0, 128, 255]], 0)
            .expect_err("unnormalized integer color must reject");
        assert!(matches!(error, CorpusError::UnsupportedAccessor(_)));
        assert!(error.to_string().contains("normalized=false"));
    }

    #[test]
    fn color_rejects_component_outside_unit_interval() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":12}],
                "accessors":[
                    {"bufferView":0,"componentType":5126,"count":1,"type":"VEC3"}
                ]
            }"#,
        )
        .expect("fixture JSON");
        let color = [1.25_f32, 0.5, 0.75];
        let bytes = color
            .iter()
            .flat_map(|component| component.to_le_bytes())
            .collect::<Vec<_>>();

        let error = read_color_0(&root, &[bytes], 0).expect_err("range must reject");
        assert!(matches!(error, CorpusError::InvalidDocument(_)));
        assert!(error.to_string().contains("finite [0, 1]"));
    }

    #[test]
    fn weights_reject_vector_that_does_not_sum_to_one() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":16}],
                "accessors":[
                    {"bufferView":0,"componentType":5126,"count":1,"type":"VEC4"}
                ]
            }"#,
        )
        .expect("fixture JSON");
        let weights = [0.25_f32, 0.25, 0.25, 0.0];
        let bytes = weights
            .iter()
            .flat_map(|component| component.to_le_bytes())
            .collect::<Vec<_>>();

        let error =
            read_weights_0(&root, &[bytes], 0).expect_err("non-normalized weights must reject");
        assert!(error.to_string().contains("does not sum to 1"));
    }

    #[test]
    fn normalized_unsigned_byte_weights_decode_to_unit_sum() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":4}],
                "accessors":[{
                    "bufferView":0,"componentType":5121,"normalized":true,
                    "count":1,"type":"VEC4"
                }]
            }"#,
        )
        .expect("fixture JSON");

        let weights =
            read_weights_0(&root, &[vec![64, 64, 64, 63]], 0).expect("normalized WEIGHTS_0");
        assert_eq!(
            weights,
            [[64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 63.0 / 255.0]]
        );
        assert!((weights[0].iter().sum::<f32>() - 1.0).abs() <= 1.0e-4);
    }

    #[test]
    fn integer_weights_require_explicit_normalization() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":4}],
                "accessors":[{
                    "bufferView":0,"componentType":5121,"count":1,"type":"VEC4"
                }]
            }"#,
        )
        .expect("fixture JSON");

        let error = read_weights_0(&root, &[vec![64, 64, 64, 63]], 0)
            .expect_err("unnormalized integer weights must reject");
        assert!(matches!(error, CorpusError::UnsupportedAccessor(_)));
        assert!(error.to_string().contains("normalized=false"));
    }

    #[test]
    fn normalized_unsigned_short_tex_coords_decode_to_unit_interval() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":4}],
                "accessors":[{
                    "bufferView":0,"componentType":5123,"normalized":true,
                    "count":1,"type":"VEC2"
                }]
            }"#,
        )
        .expect("fixture JSON");
        let source = [16_384_u16, 65_535];
        let bytes = source
            .iter()
            .flat_map(|component| component.to_le_bytes())
            .collect::<Vec<_>>();

        assert_eq!(
            read_tex_coord_0(&root, &[bytes], 0).expect("TEXCOORD_0"),
            [[16_384.0 / 65_535.0, 1.0]]
        );
    }

    #[test]
    fn integer_tex_coords_require_explicit_normalization() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":2}],
                "accessors":[{
                    "bufferView":0,"componentType":5121,"count":1,"type":"VEC2"
                }]
            }"#,
        )
        .expect("fixture JSON");

        let error = read_tex_coord_0(&root, &[vec![0, 255]], 0)
            .expect_err("unnormalized integer texture coordinates must reject");
        assert!(matches!(error, CorpusError::UnsupportedAccessor(_)));
        assert!(error.to_string().contains("normalized=false"));
    }

    #[test]
    fn normalized_signed_byte_normal_clamps_minimum_to_negative_one() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":3}],
                "accessors":[{
                    "bufferView":0,"componentType":5120,"normalized":true,
                    "count":1,"type":"VEC3"
                }]
            }"#,
        )
        .expect("fixture JSON");

        assert_eq!(
            read_direction_attribute::<3>(&root, &[vec![128, 0, 127]], 0, "NORMAL", "VEC3")
                .expect("normalized NORMAL"),
            [[-1.0, 0.0, 1.0]]
        );
    }

    #[test]
    fn normalized_signed_short_tangent_preserves_handedness() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":8}],
                "accessors":[{
                    "bufferView":0,"componentType":5122,"normalized":true,
                    "count":1,"type":"VEC4"
                }]
            }"#,
        )
        .expect("fixture JSON");
        let source = [0_i16, 16_384, 32_767, -32_768];
        let bytes = source
            .iter()
            .flat_map(|component| component.to_le_bytes())
            .collect::<Vec<_>>();

        assert_eq!(
            read_direction_attribute::<4>(&root, &[bytes], 0, "TANGENT", "VEC4")
                .expect("normalized TANGENT"),
            [[0.0, 16_384.0 / 32_767.0, 1.0, -1.0]]
        );
    }

    #[test]
    fn signed_integer_direction_requires_explicit_normalization() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[{"buffer":0,"byteLength":3}],
                "accessors":[{
                    "bufferView":0,"componentType":5120,"count":1,"type":"VEC3"
                }]
            }"#,
        )
        .expect("fixture JSON");

        let error = read_direction_attribute::<3>(&root, &[vec![128, 0, 127]], 0, "NORMAL", "VEC3")
            .expect_err("unnormalized signed normal must reject");
        assert!(matches!(error, CorpusError::UnsupportedAccessor(_)));
        assert!(error.to_string().contains("normalized=false"));
    }

    #[test]
    fn sparse_vec3_decodes_over_an_implicit_zero_base() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[
                    {"buffer":0,"byteOffset":0,"byteLength":1},
                    {"buffer":0,"byteOffset":4,"byteLength":12}
                ],
                "accessors":[{
                    "componentType":5126,
                    "count":3,
                    "type":"VEC3",
                    "sparse":{
                        "count":1,
                        "indices":{"bufferView":0,"componentType":5121},
                        "values":{"bufferView":1}
                    }
                }]
            }"#,
        )
        .expect("fixture JSON");
        let mut bytes = vec![0_u8; 16];
        bytes[0] = 1;
        bytes[4..8].copy_from_slice(&2.0_f32.to_le_bytes());
        bytes[8..12].copy_from_slice(&3.0_f32.to_le_bytes());
        bytes[12..16].copy_from_slice(&4.0_f32.to_le_bytes());

        let values = read_vec3_f32(&root, &[bytes], 0, "POSITION").expect("sparse decode");
        assert_eq!(values, [[0.0; 3], [2.0, 3.0, 4.0], [0.0; 3]]);
    }

    #[test]
    fn sparse_vec2_decodes_over_an_explicit_base_with_u16_index() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[
                    {"buffer":0,"byteOffset":0,"byteLength":24},
                    {"buffer":0,"byteOffset":24,"byteLength":2},
                    {"buffer":0,"byteOffset":28,"byteLength":8}
                ],
                "accessors":[{
                    "bufferView":0,
                    "componentType":5126,
                    "count":3,
                    "type":"VEC2",
                    "sparse":{
                        "count":1,
                        "indices":{"bufferView":1,"componentType":5123},
                        "values":{"bufferView":2}
                    }
                }]
            }"#,
        )
        .expect("fixture JSON");
        let mut bytes = [0_u8; 36];
        for (index, value) in [1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0].into_iter().enumerate() {
            bytes[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[24..26].copy_from_slice(&1_u16.to_le_bytes());
        bytes[28..32].copy_from_slice(&9.0_f32.to_le_bytes());
        bytes[32..36].copy_from_slice(&8.0_f32.to_le_bytes());

        let values =
            read_vec2_f32(&root, &[bytes.to_vec()], 0, "TEXCOORD_0").expect("sparse VEC2 decode");
        assert_eq!(values, [[1.0, 2.0], [9.0, 8.0], [5.0, 6.0]]);
    }

    #[test]
    fn sparse_vec4_decodes_over_implicit_zero_base_with_u32_index() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[
                    {"buffer":0,"byteOffset":0,"byteLength":4},
                    {"buffer":0,"byteOffset":4,"byteLength":16}
                ],
                "accessors":[{
                    "componentType":5126,
                    "count":3,
                    "type":"VEC4",
                    "sparse":{
                        "count":1,
                        "indices":{"bufferView":0,"componentType":5125},
                        "values":{"bufferView":1}
                    }
                }]
            }"#,
        )
        .expect("fixture JSON");
        let mut bytes = [0_u8; 20];
        bytes[..4].copy_from_slice(&2_u32.to_le_bytes());
        for (index, value) in [0.0_f32, 0.0, 0.0, 1.0].into_iter().enumerate() {
            let start = 4 + index * 4;
            bytes[start..start + 4].copy_from_slice(&value.to_le_bytes());
        }

        let values =
            read_vec4_f32(&root, &[bytes.to_vec()], 0, "rotation").expect("sparse VEC4 decode");
        assert_eq!(values, [[0.0; 4], [0.0; 4], [0.0, 0.0, 0.0, 1.0]]);
    }

    #[test]
    fn sparse_scalar_and_mat4_use_the_same_overlay_rules() {
        let scalar_root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[
                    {"buffer":0,"byteLength":1},
                    {"buffer":0,"byteOffset":4,"byteLength":4}
                ],
                "accessors":[{
                    "componentType":5126,"count":2,"type":"SCALAR",
                    "sparse":{"count":1,"indices":{"bufferView":0,"componentType":5121},"values":{"bufferView":1}}
                }]
            }"#,
        )
        .expect("scalar fixture JSON");
        let mut scalar_bytes = [0_u8; 8];
        scalar_bytes[0] = 1;
        scalar_bytes[4..8].copy_from_slice(&3.5_f32.to_le_bytes());
        assert_eq!(
            read_scalar_f32(&scalar_root, &[scalar_bytes.to_vec()], 0, "time")
                .expect("sparse scalar"),
            [0.0, 3.5]
        );

        let matrix_root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[
                    {"buffer":0,"byteLength":1},
                    {"buffer":0,"byteOffset":4,"byteLength":64}
                ],
                "accessors":[{
                    "componentType":5126,"count":1,"type":"MAT4",
                    "sparse":{"count":1,"indices":{"bufferView":0,"componentType":5121},"values":{"bufferView":1}}
                }]
            }"#,
        )
        .expect("matrix fixture JSON");
        let mut matrix_bytes = [0_u8; 68];
        for index in 0..16 {
            let value = if index % 5 == 0 { 1.0_f32 } else { 0.0 };
            let start = 4 + index * 4;
            matrix_bytes[start..start + 4].copy_from_slice(&value.to_le_bytes());
        }
        let matrices = read_mat4_f32(
            &matrix_root,
            &[matrix_bytes.to_vec()],
            0,
            "inverse bind matrices",
        )
        .expect("sparse MAT4");
        assert_eq!(matrices[0][0], 1.0);
        assert_eq!(matrices[0][5], 1.0);
        assert_eq!(matrices[0][10], 1.0);
        assert_eq!(matrices[0][15], 1.0);
    }

    #[test]
    fn sparse_vec3_rejects_non_increasing_indices() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[
                    {"buffer":0,"byteOffset":0,"byteLength":2},
                    {"buffer":0,"byteOffset":4,"byteLength":24}
                ],
                "accessors":[{
                    "componentType":5126,
                    "count":3,
                    "type":"VEC3",
                    "sparse":{
                        "count":2,
                        "indices":{"bufferView":0,"componentType":5121},
                        "values":{"bufferView":1}
                    }
                }]
            }"#,
        )
        .expect("fixture JSON");
        let mut bytes = vec![0_u8; 28];
        bytes[..2].copy_from_slice(&[1, 1]);

        let error = read_vec3_f32(&root, &[bytes], 0, "POSITION")
            .expect_err("duplicate sparse indices must reject");
        assert!(matches!(error, CorpusError::InvalidDocument(_)));
        assert!(error.to_string().contains("not strictly increasing"));
    }

    #[test]
    fn sparse_vec3_rejects_truncated_replacement_values() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[
                    {"buffer":0,"byteOffset":0,"byteLength":1},
                    {"buffer":0,"byteOffset":4,"byteLength":8}
                ],
                "accessors":[{
                    "componentType":5126,
                    "count":2,
                    "type":"VEC3",
                    "sparse":{
                        "count":1,
                        "indices":{"bufferView":0,"componentType":5121},
                        "values":{"bufferView":1}
                    }
                }]
            }"#,
        )
        .expect("fixture JSON");
        let bytes = vec![0_u8; 12];

        let error = read_vec3_f32(&root, &[bytes], 0, "POSITION")
            .expect_err("truncated sparse values must reject");
        assert!(matches!(error, CorpusError::AccessorRange(_)));
        assert!(error.to_string().contains("beyond bufferView end"));
    }

    #[test]
    fn sparse_vec3_rejects_index_outside_base_accessor() {
        let root: Value = serde_json::from_str(
            r#"{
                "bufferViews":[
                    {"buffer":0,"byteOffset":0,"byteLength":1},
                    {"buffer":0,"byteOffset":4,"byteLength":12}
                ],
                "accessors":[{
                    "componentType":5126,
                    "count":2,
                    "type":"VEC3",
                    "sparse":{
                        "count":1,
                        "indices":{"bufferView":0,"componentType":5121},
                        "values":{"bufferView":1}
                    }
                }]
            }"#,
        )
        .expect("fixture JSON");
        let mut bytes = vec![0_u8; 16];
        bytes[0] = 2;

        let error = read_vec3_f32(&root, &[bytes], 0, "POSITION")
            .expect_err("sparse index outside base count must reject");
        assert!(matches!(error, CorpusError::InvalidDocument(_)));
        assert!(error.to_string().contains("index 2 exceeds base count 2"));
    }

    #[test]
    fn sparse_integer_joint_attribute_decodes_over_implicit_zero_base() {
        let root = serde_json::json!({
            "accessors": [{
                "componentType": COMPONENT_U8,
                "count": 3,
                "type": "VEC4",
                "sparse": {
                    "count": 1,
                    "indices": { "bufferView": 0, "componentType": COMPONENT_U8 },
                    "values": { "bufferView": 1 }
                }
            }],
            "bufferViews": [
                { "buffer": 0, "byteLength": 1 },
                { "buffer": 0, "byteOffset": 1, "byteLength": 4 }
            ]
        });
        let buffers = vec![vec![1, 4, 3, 2, 1]];

        assert_eq!(
            read_joints_0(&root, &buffers, 0).expect("sparse JOINTS_0 decode"),
            [[0; 4], [4, 3, 2, 1], [0; 4]]
        );
    }

    #[test]
    fn sparse_index_accessor_decodes_over_explicit_base() {
        let root = serde_json::json!({
            "accessors": [{
                "bufferView": 0,
                "componentType": COMPONENT_U16,
                "count": 3,
                "type": "SCALAR",
                "sparse": {
                    "count": 1,
                    "indices": { "bufferView": 1, "componentType": COMPONENT_U8 },
                    "values": { "bufferView": 2 }
                }
            }],
            "bufferViews": [
                { "buffer": 0, "byteLength": 6 },
                { "buffer": 0, "byteOffset": 6, "byteLength": 1 },
                { "buffer": 0, "byteOffset": 7, "byteLength": 2 }
            ]
        });
        let mut bytes = vec![0_u8; 9];
        bytes[..6].copy_from_slice(&[0, 0, 1, 0, 2, 0]);
        bytes[6] = 1;
        bytes[7..9].copy_from_slice(&5_u16.to_le_bytes());
        let buffers = vec![bytes];

        assert_eq!(
            read_indices(&root, &buffers, 0).expect("sparse index decode"),
            [0, 5, 2]
        );
    }

    #[test]
    fn perspective_camera_rejects_far_plane_before_near_plane() {
        let root = serde_json::json!({
            "cameras": [{
                "type": "perspective",
                "perspective": { "yfov": 0.7, "znear": 1.0, "zfar": 0.5 }
            }]
        });

        let error = decode_cameras(&root).expect_err("invalid camera depth range must reject");
        assert!(error.to_string().contains("zfar must exceed znear"));
    }

    #[test]
    fn embedded_buffer_profile_rejects_unknown_media_type_and_bad_base64() {
        let media_error = decode_embedded_buffer_uri("data:text/plain;base64,AA==")
            .expect_err("unknown embedded buffer media type must reject");
        assert!(matches!(media_error, CorpusError::UnsupportedBufferUri(_)));

        let base64_error =
            decode_embedded_buffer_uri("data:application/octet-stream;base64,this-is-not-base64")
                .expect_err("malformed embedded buffer payload must reject");
        assert!(base64_error.to_string().contains("invalid base64"));
    }

    #[test]
    fn supplied_buffer_parent_traversal_rejects_before_document_decode() {
        let json = br#"{
            "asset":{"version":"2.0"},
            "buffers":[{"uri":"../outside.bin","byteLength":1}]
        }"#;

        let error = decode_gltf_with_buffers(json, vec![vec![0]])
            .expect_err("parent traversal must reject before supplied bytes are decoded");

        assert!(matches!(
            error,
            CorpusError::UnsupportedBufferUri(uri) if uri == "../outside.bin"
        ));
    }
}
