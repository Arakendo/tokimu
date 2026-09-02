#[cfg(target_arch = "wasm32")]
use cgm_corpus::{
    inspect_binary_cgm, lower_picture_primitives, lower_primitive, CgmClipIndicator, CgmEdgeIntent,
    CgmFillIntent, CgmPrimitiveTopology, CgmStrokeIntent, DecodeLimits as CgmDecodeLimits,
};
#[cfg(test)]
use cgm_corpus::{CgmTextOrientation, CgmVdcExtent};
#[cfg(target_arch = "wasm32")]
use fbx_corpus::{
    decode_ascii_fbx, decode_binary_fbx, lower_static_geometry, resolve_source_scene,
    FbxGeometryEvidence, FbxLimits, FbxRecordDocument, FbxSourceScene, FbxStaticMesh,
};
#[cfg(any(target_arch = "wasm32", test))]
use gltf_corpus::TransformMatrix;
#[cfg(target_arch = "wasm32")]
use gltf_corpus::{decode_glb, DecodedPrimitive};
#[cfg(target_arch = "wasm32")]
use presentation_control::{
    PresentationColor, PresentationControl, PresentationEmphasis, PresentationLayer,
    PresentationOverride, PresentationTint, SourcePresentation,
};
#[cfg(any(target_arch = "wasm32", test))]
use presentation_control::{
    PresentationTargetDescriptor, PresentationTargetId, PresentationTargetKind,
};
#[cfg(target_arch = "wasm32")]
use raster_image_corpus::{decode_jpeg, decode_png, AlphaMode, DecodeLimits as RasterDecodeLimits};
#[cfg(any(target_arch = "wasm32", test))]
use serde::Serialize;
#[cfg(target_arch = "wasm32")]
use tokimu::math::Vec4;
#[cfg(any(target_arch = "wasm32", test))]
use tokimu::math::{try_view_look_at_rh, Mat4, Vec3};
#[cfg(any(target_arch = "wasm32", test))]
use tokimu::{BlendMode, Camera, ColorWriteMask, CullMode, DepthTest, PipelineRenderState};
#[cfg(target_arch = "wasm32")]
use tokimu::{
    CameraHandle, ClearCommand, Color, DrawMeshCommand, DrawMeshMaterialOverrideCommand,
    ExperimentalWorldDirectionalLight, Instance2d, Material, MaterialHandle, MaterialOverride,
    Mesh, MeshHandle, Pipeline, PipelineKind, RenderCommand, RenderResourceSetLifecycle,
    Rgba8TextureColorSpace, Rgba8TextureDescriptor, TextureHandle, WgpuBackend,
    WgpuResourceSetSession,
};
#[cfg(target_arch = "wasm32")]
use ui_tools::lowering::{
    tessellate_general_fill_with_rule, tessellate_stroke_with_style, VectorFillRule,
    VectorStrokeCap, VectorStrokeJoin, VectorStrokeStyle,
};
#[cfg(any(target_arch = "wasm32", test))]
use ui_tools::provider::SvgViewportSource;
#[cfg(target_arch = "wasm32")]
use ui_tools::provider::{parse_svg_document_vector_records_with_viewport, SvgColor, SvgFillRule};
#[cfg(test)]
use ui_tools::{layout_bitmap_text, UiRect, UiTextAlign, UiTextRole, UiTextSpec};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlCanvasElement;
#[cfg(any(target_arch = "wasm32", test))]
use xml_tools::{parse_xml_events, XmlEvent, XmlOptions, XmlSourceId};

pub const SURFACE_AUTHORITY: &str = "mvp1-tokimu-webgpu-host-surface-no-asset-or-model-authority";
#[cfg(target_arch = "wasm32")]
const RASTER_PREVIEW_BACKGROUND: Color = Color::rgb(0.025, 0.035, 0.05);
#[cfg(any(target_arch = "wasm32", test))]
const MANIFEST_SCHEMA_VERSION: &str = "tokimu-asset-viewer-manifest-mvp2-v2";
#[cfg(any(target_arch = "wasm32", test))]
const MANIFEST_AUTHORITY: &str =
    "mvp2-session-content-revision-presentation-manifest-not-durable-asset-identity";
#[cfg(any(target_arch = "wasm32", test))]
const CAMERA_OBSERVATION_AUTHORITY: &str =
    "mvp3-read-only-current-view-profile-not-provider-camera-handle";

#[cfg(target_arch = "wasm32")]
const MESH: MeshHandle = MeshHandle(1);
#[cfg(target_arch = "wasm32")]
const S1000D_FALLBACK_GLYPH_MESH: MeshHandle = MeshHandle(2);
#[cfg(target_arch = "wasm32")]
const MATERIAL: MaterialHandle = MaterialHandle(1);
#[cfg(target_arch = "wasm32")]
const S1000D_FALLBACK_TEXT_MATERIAL: MaterialHandle = MaterialHandle(2);
#[cfg(target_arch = "wasm32")]
const CAMERA: CameraHandle = CameraHandle(1);
#[cfg(target_arch = "wasm32")]
const TEXTURE: TextureHandle = TextureHandle(1);
#[cfg(target_arch = "wasm32")]
const MAX_SOURCE_BYTES: usize = 64 * 1024 * 1024;
#[cfg(target_arch = "wasm32")]
const MAX_FILE_NAME_BYTES: usize = 1_024;
#[cfg(target_arch = "wasm32")]
const MAX_TRIANGLES: usize = 20_000;
#[cfg(target_arch = "wasm32")]
const MAX_SVG_RECORDS: usize = 64;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_PRESENTED_PRIMITIVES: usize = 32;
#[cfg(target_arch = "wasm32")]
const CGM_DIAGNOSTIC_HALF_WIDTH: f32 = 0.001;
#[cfg(target_arch = "wasm32")]
const MAX_RASTER_DIMENSION: u32 = 16_384;
#[cfg(target_arch = "wasm32")]
const MAX_DECODED_RASTER_BYTES: usize = 256 * 1024 * 1024;

#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTIC_ELEMENTS: usize = 4_096;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTIC_PRIMITIVES: usize = 4_096;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTIC_CONTOURS: usize = 4_096;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTIC_POINTS: usize = 32_768;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTIC_VERTICES: usize = 524_288;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTIC_TRIANGLES: usize = 125_000;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTIC_MESH_BYTES: usize = 4 * 1024 * 1024;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTICS: usize = 256;
#[cfg(target_arch = "wasm32")]
const MAX_CGM_DIAGNOSTIC_SOURCE_BYTES: usize = 1024 * 1024;

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq)]
struct S1000dFallbackGlyphQuad {
    center: [f32; 2],
    size: [f32; 2],
    rotation: f32,
}

/// Maps one explicitly positioned, upright S1000D callout digit through the
/// built-in bitmap provider. This is product-private fallback placement, not
/// CGM text layout: the source point is treated as the left baseline anchor,
/// and unsupported text forms reject instead of inheriting guessed policy.
#[cfg(test)]
fn map_s1000d_fallback_callout(
    text: &str,
    position: [i32; 2],
    character_height: i32,
    orientation: CgmTextOrientation,
    extent: CgmVdcExtent,
) -> Result<Vec<S1000dFallbackGlyphQuad>, &'static str> {
    if !matches!(text, "1" | "2" | "3" | "4") {
        return Err("fallback-callout-requires-one-of-four-observed-digits");
    }
    if character_height <= 0
        || orientation.base != [character_height, 0]
        || orientation.up != [0, character_height]
    {
        return Err("fallback-callout-requires-observed-upright-orientation");
    }
    let anchor = extent
        .normalize(position)
        .ok_or("fallback-callout-requires-nondegenerate-vdc-extent")?;
    let delta_x = (extent.second[0] as f32) - (extent.first[0] as f32);
    let delta_y = (extent.second[1] as f32) - (extent.first[1] as f32);
    let base = [
        orientation.base[0] as f32 / delta_x,
        orientation.base[1] as f32 / delta_y,
    ];
    let up = [
        orientation.up[0] as f32 / delta_x,
        orientation.up[1] as f32 / delta_y,
    ];
    let base_length = base[0].hypot(base[1]);
    let up_length = up[0].hypot(up[1]);
    if !base_length.is_finite() || !up_length.is_finite() || base_length <= 0.0 || up_length <= 0.0
    {
        return Err("fallback-callout-produced-invalid-scale");
    }
    let base_unit = [base[0] / base_length, base[1] / base_length];
    let up_unit = [up[0] / up_length, up[1] / up_length];
    if (base_unit[0] * up_unit[0] + base_unit[1] * up_unit[1]).abs() > 0.0001 {
        return Err("fallback-callout-requires-orthogonal-orientation");
    }

    // The bitmap provider's visible glyph is seven cells high while its
    // requested line height is nine cells. Scale the request so visible ink
    // maps to the source character-height vector.
    let spec = UiTextSpec::new(text, UiRect::new([0.0, 0.0], [0.0, 0.0]), UiTextRole::Body)
        .with_alignment(UiTextAlign::Start, UiTextAlign::End);
    let local_quads = layout_bitmap_text(&spec, 9.0 / 7.0);
    if local_quads.is_empty() {
        return Err("fallback-callout-provider-produced-no-glyph-cells");
    }
    let rotation = base_unit[1].atan2(base_unit[0]);
    Ok(local_quads
        .into_iter()
        .map(|quad| S1000dFallbackGlyphQuad {
            center: [
                anchor[0]
                    + base_unit[0] * quad.center[0] * base_length
                    + up_unit[0] * quad.center[1] * up_length,
                anchor[1]
                    + base_unit[1] * quad.center[0] * base_length
                    + up_unit[1] * quad.center[1] * up_length,
            ],
            size: [quad.size[0] * base_length, quad.size[1] * up_length],
            rotation,
        })
        .collect())
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq)]
enum SurfaceCameraProfile {
    Flat {
        center: [f32; 2],
        zoom: f32,
    },
    RigidModel {
        center: [f32; 3],
        distance: f32,
        yaw: f32,
        pitch: f32,
    },
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "mode")]
enum ViewerCameraState {
    #[serde(rename = "2d")]
    Flat { center: [f32; 2], zoom: f32 },
    #[serde(rename = "3d")]
    RigidModel {
        center: [f32; 3],
        distance: f32,
        yaw: f32,
        pitch: f32,
    },
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ViewerCameraObservation {
    kind: &'static str,
    content_revision: u64,
    #[serde(flatten)]
    state: ViewerCameraState,
    authority: &'static str,
}

#[cfg(any(target_arch = "wasm32", test))]
fn camera_observation(
    profile: SurfaceCameraProfile,
    content_revision: u64,
) -> ViewerCameraObservation {
    let state = match profile {
        SurfaceCameraProfile::Flat { center, zoom } => ViewerCameraState::Flat { center, zoom },
        SurfaceCameraProfile::RigidModel {
            center,
            distance,
            yaw,
            pitch,
        } => ViewerCameraState::RigidModel {
            center,
            distance,
            yaw,
            pitch,
        },
    };
    ViewerCameraObservation {
        kind: "tokimu-asset-viewer-camera",
        content_revision,
        state,
        authority: CAMERA_OBSERVATION_AUTHORITY,
    }
}

#[cfg(any(target_arch = "wasm32", test))]
impl Default for SurfaceCameraProfile {
    fn default() -> Self {
        Self::Flat {
            center: [0.0, 0.0],
            zoom: 1.0,
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ViewerManifest {
    kind: &'static str,
    schema_version: &'static str,
    session_scope: u32,
    content_revision: u64,
    source: Option<ViewerManifestSource>,
    presentation_status: &'static str,
    warnings: Vec<ViewerManifestWarning>,
    targets: Vec<ViewerManifestTarget>,
    authority: &'static str,
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ViewerManifestSource {
    format: String,
    file_name: String,
    source_bytes: usize,
    importer_authority: &'static str,
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ViewerManifestTarget {
    id: String,
    kind: &'static str,
    source_name: Option<String>,
    hierarchy_path: Option<String>,
    source_span: Option<ViewerSourceSpan>,
    bounds: ViewerTargetBounds,
    supported_operations: Vec<&'static str>,
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ViewerManifestWarning {
    scope: ViewerManifestWarningScope,
    code: &'static str,
    stage: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_id: Option<String>,
    message: String,
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum ViewerManifestWarningScope {
    Source,
    Target,
}

#[cfg(any(target_arch = "wasm32", test))]
impl ViewerManifestWarning {
    fn source(code: &'static str, stage: &'static str, message: impl Into<String>) -> Self {
        Self {
            scope: ViewerManifestWarningScope::Source,
            code,
            stage,
            target_id: None,
            message: message.into(),
        }
    }

    fn target(
        code: &'static str,
        stage: &'static str,
        target_id: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            scope: ViewerManifestWarningScope::Target,
            code,
            stage,
            target_id: Some(target_id.into()),
            message: message.into(),
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ViewerSourceSpan {
    start: usize,
    end: usize,
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
struct ViewerTargetBounds {
    min: [f32; 3],
    max: [f32; 3],
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq)]
struct PickTarget {
    id: String,
    triangle_positions: Vec<[f32; 3]>,
}

#[cfg(target_arch = "wasm32")]
struct PresentationBinding {
    target: PresentationTargetId,
    draw: DrawMeshCommand,
}

#[cfg(target_arch = "wasm32")]
struct ScenePresentation {
    control: PresentationControl,
    bindings: Vec<PresentationBinding>,
    clear_color: Color,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ViewerPickObservation {
    kind: &'static str,
    session_scope: u32,
    content_revision: u64,
    framebuffer_x: f32,
    framebuffer_y: f32,
    target_id: Option<String>,
    authority: &'static str,
}

#[cfg(any(target_arch = "wasm32", test))]
impl ViewerManifest {
    const fn empty(session_scope: u32, content_revision: u64) -> Self {
        Self {
            kind: "tokimu-asset-viewer-manifest",
            schema_version: MANIFEST_SCHEMA_VERSION,
            session_scope,
            content_revision,
            source: None,
            presentation_status: "unavailable",
            warnings: Vec::new(),
            targets: Vec::new(),
            authority: MANIFEST_AUTHORITY,
        }
    }

    fn next_revision(&self) -> Result<u64, String> {
        self.content_revision
            .checked_add(1)
            .ok_or_else(|| "asset-viewer-content-revision-exhausted".to_owned())
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn presentation_target_id(
    session_scope: u32,
    content_revision: u64,
    kind: PresentationTargetKind,
    suffix: &str,
) -> Result<PresentationTargetId, String> {
    PresentationTargetId::new(
        kind,
        format!("session/{session_scope}/revision/{content_revision}/{suffix}"),
    )
    .map_err(|error| format!("asset-viewer-target-id-invalid:{error}"))
}

#[cfg(any(target_arch = "wasm32", test))]
fn bounded_source_name(
    id: &PresentationTargetId,
    source_name: Option<String>,
) -> (Option<String>, Option<ViewerManifestWarning>) {
    let Some(source_name) = source_name else {
        return (None, None);
    };
    match PresentationTargetDescriptor::new(id.clone()).with_source_name(source_name) {
        Ok(descriptor) => (descriptor.source_name().map(str::to_owned), None),
        Err(error) => (
            None,
            Some(ViewerManifestWarning::target(
                "source-name-omitted",
                "manifest",
                id.to_string(),
                error.to_string(),
            )),
        ),
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct AssetViewerSurface {
    renderer: Option<WgpuResourceSetSession>,
    width: u32,
    height: u32,
    camera_profile: SurfaceCameraProfile,
    fit_camera_profile: SurfaceCameraProfile,
    manifest: ViewerManifest,
    pick_targets: Vec<PickTarget>,
    presentation: Option<ScenePresentation>,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl AssetViewerSurface {
    #[wasm_bindgen(js_name = manifest)]
    pub fn manifest(&self) -> Result<String, JsValue> {
        serde_json::to_string(&self.manifest)
            .map_err(|error| JsValue::from_str(&format!("asset-viewer-manifest-encode:{error}")))
    }

    #[wasm_bindgen(js_name = cameraObservation)]
    pub fn camera_observation(&self) -> Result<String, JsValue> {
        serde_json::to_string(&camera_observation(
            self.camera_profile,
            self.manifest.content_revision,
        ))
        .map_err(|error| JsValue::from_str(&format!("asset-viewer-camera-encode:{error}")))
    }

    #[wasm_bindgen(js_name = pick)]
    pub fn pick(&self, framebuffer_x: f32, framebuffer_y: f32) -> Result<String, JsValue> {
        if !framebuffer_x.is_finite()
            || !framebuffer_y.is_finite()
            || framebuffer_x < 0.0
            || framebuffer_y < 0.0
            || framebuffer_x >= self.width as f32
            || framebuffer_y >= self.height as f32
        {
            return Err(JsValue::from_str(
                "asset-viewer-pick-coordinate-out-of-bounds",
            ));
        }
        let camera = camera_for_profile(self.camera_profile, self.width, self.height)
            .ok_or_else(|| JsValue::from_str("asset-viewer-pick-camera-invalid"))?;
        let target_id = pick_prepared_target(
            &self.pick_targets,
            camera,
            self.width,
            self.height,
            framebuffer_x,
            framebuffer_y,
        )?;
        serde_json::to_string(&ViewerPickObservation {
            kind: "tokimu-asset-viewer-pick",
            session_scope: self.manifest.session_scope,
            content_revision: self.manifest.content_revision,
            framebuffer_x,
            framebuffer_y,
            target_id,
            authority: "mvp2-cpu-ray-against-current-prepared-triangles",
        })
        .map_err(|error| JsValue::from_str(&format!("asset-viewer-pick-encode:{error}")))
    }

    #[wasm_bindgen(js_name = observe)]
    pub fn observe(&self) -> String {
        format!(
            "kind=tokimu-asset-viewer-surface; state={}; backend={}; device={}; adapter={}; canvas={}x{}; resource-set={:?}; authority={}",
            if self.renderer.is_some() { "ready" } else { "disposed" },
            self.renderer
                .as_ref()
                .map(WgpuResourceSetSession::backend_api)
                .unwrap_or("released"),
            self.renderer
                .as_ref()
                .map(WgpuResourceSetSession::device_kind)
                .unwrap_or("released"),
            self.renderer
                .as_ref()
                .map(WgpuResourceSetSession::adapter_name)
                .unwrap_or("released"),
            self.width,
            self.height,
            self.renderer
                .as_ref()
                .map(WgpuResourceSetSession::current_resource_set),
            SURFACE_AUTHORITY,
        )
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), JsValue> {
        self.width = width.max(1);
        self.height = height.max(1);
        let camera = camera_for_profile(self.camera_profile, self.width, self.height)
            .ok_or_else(|| JsValue::from_str("asset-viewer-camera-basis-invalid"))?;
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        renderer.resize_surface(self.width, self.height);
        renderer.upload_camera(CAMERA, camera);
        present(renderer)
    }

    #[wasm_bindgen(js_name = panView)]
    pub fn pan_view(&mut self, horizontal: f32, vertical: f32) -> Result<String, JsValue> {
        validate_view_delta(horizontal, vertical)?;
        self.camera_profile = match self.camera_profile {
            SurfaceCameraProfile::Flat { center, zoom } => SurfaceCameraProfile::Flat {
                center: [center[0] - horizontal / zoom, center[1] + vertical / zoom],
                zoom,
            },
            SurfaceCameraProfile::RigidModel {
                center,
                distance,
                yaw,
                pitch,
            } => {
                let center_vector = Vec3::from_array(center);
                let direction = orbit_direction(yaw, pitch);
                let right = direction.cross(Vec3::Y).normalize_or_zero();
                let up = right.cross(direction).normalize_or_zero();
                let shifted =
                    center_vector + (right * -horizontal + up * vertical) * distance.max(0.01);
                SurfaceCameraProfile::RigidModel {
                    center: shifted.to_array(),
                    distance,
                    yaw,
                    pitch,
                }
            }
        };
        self.commit_view("pan")
    }

    #[wasm_bindgen(js_name = zoomView)]
    pub fn zoom_view(&mut self, factor: f32) -> Result<String, JsValue> {
        if !factor.is_finite() || !(0.05..=20.0).contains(&factor) {
            return Err(JsValue::from_str(
                "asset-viewer-view-zoom-factor-out-of-range",
            ));
        }
        self.camera_profile = match self.camera_profile {
            SurfaceCameraProfile::Flat { center, zoom } => SurfaceCameraProfile::Flat {
                center,
                zoom: (zoom * factor).clamp(0.01, 100.0),
            },
            SurfaceCameraProfile::RigidModel {
                center,
                distance,
                yaw,
                pitch,
            } => SurfaceCameraProfile::RigidModel {
                center,
                distance: (distance / factor).clamp(0.01, 1_000_000.0),
                yaw,
                pitch,
            },
        };
        self.commit_view("zoom")
    }

    #[wasm_bindgen(js_name = orbitView)]
    pub fn orbit_view(&mut self, yaw_delta: f32, pitch_delta: f32) -> Result<String, JsValue> {
        validate_view_delta(yaw_delta, pitch_delta)?;
        let SurfaceCameraProfile::RigidModel {
            center,
            distance,
            yaw,
            pitch,
        } = self.camera_profile
        else {
            return Err(JsValue::from_str(
                "asset-viewer-view-orbit-requires-3d-content",
            ));
        };
        self.camera_profile = SurfaceCameraProfile::RigidModel {
            center,
            distance,
            yaw: yaw + yaw_delta,
            pitch: (pitch + pitch_delta).clamp(-1.45, 1.45),
        };
        self.commit_view("orbit")
    }

    #[wasm_bindgen(js_name = resetView)]
    pub fn reset_view(&mut self) -> Result<String, JsValue> {
        self.camera_profile = self.fit_camera_profile;
        self.commit_view("reset")
    }

    #[wasm_bindgen(js_name = fitView)]
    pub fn fit_view(&mut self) -> Result<String, JsValue> {
        self.camera_profile = self.fit_camera_profile;
        self.commit_view("fit")
    }

    fn commit_view(&mut self, operation: &str) -> Result<String, JsValue> {
        let camera = camera_for_profile(self.camera_profile, self.width, self.height)
            .ok_or_else(|| JsValue::from_str("asset-viewer-view-camera-invalid"))?;
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        renderer.upload_camera(CAMERA, camera);
        let light_observation = inspection_light_for_profile(self.camera_profile)?
            .map(|light| renderer.update_experimental_world_directional_light(light));
        present(renderer)?;
        let light_observation = light_observation.map_or_else(
            || "light=not-applicable".to_owned(),
            |observation| {
                format!(
                    "light=ar-0038-world-directional; light-direction={:?}; light-buffer-write={}; light-resource-set={:?}",
                    observation.current.direction_to_light(),
                    observation.provider_buffer_write,
                    observation.resource_set,
                )
            },
        );
        Ok(format!(
            "kind=tokimu-asset-viewer-view; operation={operation}; mode={}; content-revision={}; {light_observation}; authority=mvp2-product-private-camera-control-with-ar-0038-light-experiment",
            match self.camera_profile {
                SurfaceCameraProfile::Flat { .. } => "2d",
                SurfaceCameraProfile::RigidModel { .. } => "3d",
            },
            self.manifest.content_revision,
        ))
    }

    #[wasm_bindgen(js_name = setTargetTint)]
    pub fn set_target_tint(
        &mut self,
        target_id: &str,
        layer: &str,
        red: f32,
        green: f32,
        blue: f32,
    ) -> Result<String, JsValue> {
        let target = self.current_presentation_target(target_id)?;
        let color = PresentationColor::new(red, green, blue)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let override_value =
            PresentationOverride::default().with_tint(PresentationTint::replace(color));
        let mut candidate = self.presentation_control_candidate()?;
        candidate
            .set_override(&target, presentation_layer(layer)?, override_value)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        self.commit_presentation(candidate, "set-tint", target_id, layer)
    }

    #[wasm_bindgen(js_name = setTargetVisibility)]
    pub fn set_target_visibility(
        &mut self,
        target_id: &str,
        layer: &str,
        visible: bool,
    ) -> Result<String, JsValue> {
        let target = self.current_presentation_target(target_id)?;
        let mut candidate = self.presentation_control_candidate()?;
        candidate
            .set_override(
                &target,
                presentation_layer(layer)?,
                PresentationOverride::default().with_visibility(visible),
            )
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        self.commit_presentation(candidate, "set-visibility", target_id, layer)
    }

    #[wasm_bindgen(js_name = setTargetEmphasis)]
    pub fn set_target_emphasis(
        &mut self,
        target_id: &str,
        emphasis: &str,
    ) -> Result<String, JsValue> {
        let target = self.current_presentation_target(target_id)?;
        let (layer, emphasis, color) = presentation_emphasis(emphasis)?;
        let mut candidate = self.presentation_control_candidate()?;
        candidate
            .set_override(
                &target,
                layer,
                PresentationOverride::default()
                    .with_tint(PresentationTint::replace(color))
                    .with_emphasis(emphasis),
            )
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        self.commit_presentation(
            candidate,
            "set-emphasis",
            target_id,
            emphasis_name(emphasis),
        )
    }

    #[wasm_bindgen(js_name = clearTargetLayer)]
    pub fn clear_target_layer(&mut self, target_id: &str, layer: &str) -> Result<String, JsValue> {
        let target = self.current_presentation_target(target_id)?;
        let mut candidate = self.presentation_control_candidate()?;
        candidate
            .clear_override(&target, presentation_layer(layer)?)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        self.commit_presentation(candidate, "clear-layer", target_id, layer)
    }

    #[wasm_bindgen(js_name = resetTargetPresentation)]
    pub fn reset_target_presentation(&mut self, target_id: &str) -> Result<String, JsValue> {
        let target = self.current_presentation_target(target_id)?;
        let mut candidate = self.presentation_control_candidate()?;
        candidate
            .clear_target_overrides(&target)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        self.commit_presentation(candidate, "reset-target", target_id, "all")
    }

    #[wasm_bindgen(js_name = observeTargetPresentation)]
    pub fn observe_target_presentation(&self, target_id: &str) -> Result<String, JsValue> {
        let target = self.current_presentation_target(target_id)?;
        let presentation = self
            .presentation
            .as_ref()
            .ok_or_else(|| JsValue::from_str("asset-viewer-presentation-content-unavailable"))?;
        let state = presentation.control.target_state(&target).ok_or_else(|| {
            JsValue::from_str("asset-viewer-presentation-target-unknown-after-lookup")
        })?;
        let resolved = state.resolve();
        serde_json::to_string(&serde_json::json!({
            "kind": "tokimu-asset-viewer-target-presentation",
            "targetId": target_id,
            "contentRevision": self.manifest.content_revision,
            "resolved": resolved,
            "activeLayers": state
                .overrides()
                .keys()
                .copied()
                .map(presentation_layer_name)
                .collect::<Vec<_>>(),
            "opacityAuthority": "source-only-update-unavailable",
            "authority": "mvp2-presentation-control-resolved-observation",
        }))
        .map_err(|error| JsValue::from_str(&format!("asset-viewer-presentation-encode:{error}")))
    }

    fn current_presentation_target(
        &self,
        requested: &str,
    ) -> Result<PresentationTargetId, JsValue> {
        let presentation = self
            .presentation
            .as_ref()
            .ok_or_else(|| JsValue::from_str("asset-viewer-presentation-content-unavailable"))?;
        presentation
            .bindings
            .iter()
            .find(|binding| binding.target.to_string() == requested)
            .map(|binding| binding.target.clone())
            .ok_or_else(|| JsValue::from_str("asset-viewer-presentation-target-unknown"))
    }

    fn presentation_control_candidate(&self) -> Result<PresentationControl, JsValue> {
        self.presentation
            .as_ref()
            .map(|presentation| presentation.control.clone())
            .ok_or_else(|| JsValue::from_str("asset-viewer-presentation-content-unavailable"))
    }

    fn commit_presentation(
        &mut self,
        candidate: PresentationControl,
        operation: &str,
        target_id: &str,
        layer: &str,
    ) -> Result<String, JsValue> {
        let presentation = self
            .presentation
            .as_ref()
            .ok_or_else(|| JsValue::from_str("asset-viewer-presentation-content-unavailable"))?;
        let mut commands = vec![RenderCommand::Clear(ClearCommand {
            color: presentation.clear_color,
        })];
        for binding in &presentation.bindings {
            let resolved = candidate
                .resolve(&binding.target)
                .map_err(|error| JsValue::from_str(&error.to_string()))?;
            if !resolved.visible {
                continue;
            }
            let color = Color::rgba(
                resolved.color.red,
                resolved.color.green,
                resolved.color.blue,
                1.0,
            );
            let material_override = MaterialOverride::with_replacement_color(color)
                .map_err(|error| JsValue::from_str(&error.to_string()))?;
            commands.push(RenderCommand::DrawMeshMaterialOverride(
                DrawMeshMaterialOverrideCommand {
                    draw: binding.draw,
                    material_override,
                },
            ));
        }
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        let scoped = renderer.scope_render_commands(&commands);
        renderer.begin_frame();
        renderer
            .submit_render_command_set(&scoped)
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        present(renderer)?;
        self.presentation
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-presentation-content-unavailable"))?
            .control = candidate;
        Ok(format!(
            "kind=tokimu-asset-viewer-presentation; operation={operation}; target={target_id}; layer={layer}; content-revision={}; source-unchanged=true; opacity=unavailable; authority=mvp2-presentation-control-to-set-scoped-per-draw-override",
            self.manifest.content_revision,
        ))
    }

    #[wasm_bindgen(js_name = loadPng)]
    pub fn load_png(&mut self, file_name: &str, bytes: &[u8]) -> Result<String, JsValue> {
        validate_file_name(file_name)?;
        let limits = RasterDecodeLimits {
            max_source_bytes: MAX_SOURCE_BYTES,
            max_width: MAX_RASTER_DIMENSION,
            max_height: MAX_RASTER_DIMENSION,
            max_decoded_bytes: MAX_DECODED_RASTER_BYTES,
        };
        let image = decode_png(bytes, limits)
            .map_err(|error| JsValue::from_str(&format!("asset-viewer-png-decode:{error}")))?;
        let content_revision = self
            .manifest
            .next_revision()
            .map_err(|error| JsValue::from_str(&error))?;
        let candidate_manifest = ViewerManifest {
            kind: "tokimu-asset-viewer-manifest",
            schema_version: MANIFEST_SCHEMA_VERSION,
            session_scope: self.manifest.session_scope,
            content_revision,
            source: Some(ViewerManifestSource {
                format: "png".to_owned(),
                file_name: file_name.to_owned(),
                source_bytes: bytes.len(),
                importer_authority: "raster-image-corpus-bounded-png-decoder",
            }),
            presentation_status: "complete",
            warnings: Vec::new(),
            // A raster image has no independently addressable vector or mesh
            // parts. Keep this first profile targetless instead of inventing a
            // durable image/object identity for the provisional manifest.
            targets: Vec::new(),
            authority: MANIFEST_AUTHORITY,
        };
        let descriptor =
            Rgba8TextureDescriptor::new(image.width, image.height, Rgba8TextureColorSpace::Srgb);
        let scale = raster_fit_scale(image.width, image.height, self.width, self.height)?;
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        renderer
            .replace_resource_set(|candidate| {
                candidate.upload_mesh(MESH, &Mesh::quad());
                candidate.create_texture_rgba8(TEXTURE, descriptor, &image.pixels)?;
                candidate.upload_material(
                    MATERIAL,
                    &Material::new("asset-viewer-png", Color::rgb(1.0, 1.0, 1.0))
                        .with_texture(TEXTURE),
                )?;
                let pipeline = candidate.register_pipeline(&Pipeline::new(
                    "asset-viewer-png",
                    PipelineKind::Texture2d,
                ))?;
                candidate.upload_camera(CAMERA, Camera::default());
                candidate.begin_frame();
                candidate.submit(&[
                    RenderCommand::Clear(ClearCommand {
                        color: RASTER_PREVIEW_BACKGROUND,
                    }),
                    RenderCommand::DrawMesh(DrawMeshCommand {
                        mesh: MESH,
                        material: MATERIAL,
                        pipeline,
                        instance: Instance2d::new([0.0, 0.0], scale, 0.0),
                        camera: Some(CAMERA),
                        viewport: None,
                    }),
                ]);
                Ok(())
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        present(renderer)?;
        let resource_set = renderer.current_resource_set();
        self.camera_profile = SurfaceCameraProfile::default();
        self.fit_camera_profile = SurfaceCameraProfile::default();
        self.manifest = candidate_manifest;
        self.pick_targets.clear();
        self.presentation = None;
        let alpha_mode = match image.alpha_mode {
            AlphaMode::Opaque => "opaque",
            AlphaMode::Straight => "straight",
            AlphaMode::Unspecified => "unspecified",
        };
        Ok(format!(
            "kind=tokimu-asset-viewer-load; format=png; status=complete; file={file_name}; source-bytes={}; dimensions={}x{}; decoded-bytes={}; source-alpha={alpha_mode}; preview-background=rgb(0.025,0.035,0.05); targets=0; resource-set={resource_set:?}; authority=mvp7-targetless-bounded-png-presentation",
            bytes.len(),
            image.width,
            image.height,
            image.pixels.len(),
        ))
    }

    #[wasm_bindgen(js_name = loadJpeg)]
    pub fn load_jpeg(&mut self, file_name: &str, bytes: &[u8]) -> Result<String, JsValue> {
        validate_file_name(file_name)?;
        let limits = RasterDecodeLimits {
            max_source_bytes: MAX_SOURCE_BYTES,
            max_width: MAX_RASTER_DIMENSION,
            max_height: MAX_RASTER_DIMENSION,
            max_decoded_bytes: MAX_DECODED_RASTER_BYTES,
        };
        let image = decode_jpeg(bytes, limits)
            .map_err(|error| JsValue::from_str(&format!("asset-viewer-jpeg-decode:{error}")))?;
        let content_revision = self
            .manifest
            .next_revision()
            .map_err(|error| JsValue::from_str(&error))?;
        let candidate_manifest = ViewerManifest {
            kind: "tokimu-asset-viewer-manifest",
            schema_version: MANIFEST_SCHEMA_VERSION,
            session_scope: self.manifest.session_scope,
            content_revision,
            source: Some(ViewerManifestSource {
                format: "jpeg".to_owned(),
                file_name: file_name.to_owned(),
                source_bytes: bytes.len(),
                importer_authority: "raster-image-corpus-bounded-jpeg-decoder",
            }),
            presentation_status: "partial",
            warnings: vec![ViewerManifestWarning::source(
                "jpeg-colour-management-unavailable",
                "preparation",
                "The image is visible, but its exact colours may differ because this viewer does not apply JPEG colour profiles.",
            )],
            targets: Vec::new(),
            authority: MANIFEST_AUTHORITY,
        };
        let descriptor =
            Rgba8TextureDescriptor::new(image.width, image.height, Rgba8TextureColorSpace::Srgb);
        let scale = raster_fit_scale(image.width, image.height, self.width, self.height)?;
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        renderer
            .replace_resource_set(|candidate| {
                candidate.upload_mesh(MESH, &Mesh::quad());
                candidate.create_texture_rgba8(TEXTURE, descriptor, &image.pixels)?;
                candidate.upload_material(
                    MATERIAL,
                    &Material::new("asset-viewer-jpeg", Color::rgb(1.0, 1.0, 1.0))
                        .with_texture(TEXTURE),
                )?;
                let pipeline = candidate.register_pipeline(&Pipeline::new(
                    "asset-viewer-jpeg",
                    PipelineKind::Texture2d,
                ))?;
                candidate.upload_camera(CAMERA, Camera::default());
                candidate.begin_frame();
                candidate.submit(&[
                    RenderCommand::Clear(ClearCommand {
                        color: RASTER_PREVIEW_BACKGROUND,
                    }),
                    RenderCommand::DrawMesh(DrawMeshCommand {
                        mesh: MESH,
                        material: MATERIAL,
                        pipeline,
                        instance: Instance2d::new([0.0, 0.0], scale, 0.0),
                        camera: Some(CAMERA),
                        viewport: None,
                    }),
                ]);
                Ok(())
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        present(renderer)?;
        let resource_set = renderer.current_resource_set();
        self.camera_profile = SurfaceCameraProfile::default();
        self.fit_camera_profile = SurfaceCameraProfile::default();
        self.manifest = candidate_manifest;
        self.pick_targets.clear();
        self.presentation = None;
        Ok(format!(
            "kind=tokimu-asset-viewer-load; format=jpeg; status=partial; file={file_name}; source-bytes={}; dimensions={}x{}; decoded-bytes={}; source-alpha=opaque; source-color-space=unspecified; exif-orientation=absent-in-admitted-profile; icc-conversion=unavailable; warning-scope=source; preview-background=rgb(0.025,0.035,0.05); targets=0; resource-set={resource_set:?}; authority=mvp7-targetless-bounded-jpeg-presentation",
            bytes.len(),
            image.width,
            image.height,
            image.pixels.len(),
        ))
    }

    #[wasm_bindgen(js_name = loadCgm)]
    pub fn load_cgm(&mut self, file_name: &str, bytes: &[u8]) -> Result<String, JsValue> {
        validate_file_name(file_name)?;
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-source-byte-limit: actual={}; maximum={MAX_SOURCE_BYTES}",
                bytes.len()
            )));
        }
        if !matches!(file_name, "INTSTL01.cgm" | "COLVAL01.cgm" | "COLTAB01.cgm") {
            return self.load_cgm_diagnostic_outline(file_name, bytes);
        }
        let (profile, expected_elements, expected_edge, edge_warning) = match file_name {
            "INTSTL01.cgm" => (
                "explicit-solid-resolved-colour-hidden-edge",
                &[42_usize, 45, 48][..],
                CgmEdgeIntent::SourceHidden,
                None,
            ),
            "COLVAL01.cgm" => (
                "explicit-solid-resolved-colour-visible-edge-partial",
                &[34_usize, 36, 38, 40, 42, 44][..],
                CgmEdgeIntent::SourceVisible,
                Some((
                    "cgm-visible-edges-not-shown",
                    "The source requests visible edges; this preview shows its solid fills only.",
                )),
            ),
            "COLTAB01.cgm" => (
                "explicit-solid-palette-resolved-colour-edge-unresolved-partial",
                &[34_usize, 36][..],
                CgmEdgeIntent::Unspecified,
                Some((
                    "cgm-edge-appearance-unresolved",
                    "The source edge appearance is unresolved; this preview shows its solid fills only.",
                )),
            ),
            _ => {
                return Err(JsValue::from_str(
                    "asset-viewer-cgm-partial-fill-profile-unavailable-for-file",
                ));
            }
        };
        if expected_elements.len() > MAX_CGM_PRESENTED_PRIMITIVES {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-presented-primitive-limit",
            ));
        }
        let inspection = inspect_binary_cgm(bytes, CgmDecodeLimits::default())
            .map_err(|error| JsValue::from_str(&format!("asset-viewer-cgm-decode:{error}")))?;
        let content_revision = self
            .manifest
            .next_revision()
            .map_err(|error| JsValue::from_str(&error))?;
        let mut prepared = Vec::with_capacity(expected_elements.len());
        let mut target_identities = Vec::with_capacity(expected_elements.len());
        let mut targets = Vec::with_capacity(expected_elements.len());
        let mut warnings = Vec::new();
        let mut pick_targets = Vec::with_capacity(expected_elements.len());
        let mut total_triangles = 0usize;

        for &source_element in expected_elements {
            let source_record = inspection.elements.get(source_element).ok_or_else(|| {
                JsValue::from_str(&format!(
                    "asset-viewer-cgm-profile-source-element-missing:{source_element}"
                ))
            })?;
            let mut selected = None;
            for picture in &inspection.pictures {
                let Some(extent) = picture.descriptor.vdc_extent else {
                    continue;
                };
                let Some(source) = picture
                    .primitives
                    .iter()
                    .find(|primitive| primitive.source_element == source_element)
                else {
                    continue;
                };
                selected = Some(lower_primitive(source, extent).map_err(|error| {
                    JsValue::from_str(&format!("asset-viewer-cgm-vector:{error}"))
                })?);
                break;
            }
            let primitive = selected.ok_or_else(|| {
                JsValue::from_str(&format!(
                    "asset-viewer-cgm-profile-primitive-missing:{source_element}"
                ))
            })?;
            if primitive.topology != CgmPrimitiveTopology::Closed
                || primitive.presentation.fill != CgmFillIntent::SourceSolid
                || primitive.presentation.edge != expected_edge
                || primitive.controls.clip_rectangle.is_some()
            {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-cgm-partial-fill-profile-mismatch:{source_element}"
                )));
            }
            let fill_rgb = primitive
                .state
                .fill_color
                .as_ref()
                .and_then(|color| {
                    primitive
                        .state
                        .normalize_explicit_color(&inspection.metafile, color)
                })
                .ok_or_else(|| {
                    JsValue::from_str(&format!(
                        "asset-viewer-cgm-fill-colour-unresolved:{source_element}"
                    ))
                })?;
            let triangles =
                tessellate_general_fill_with_rule(&primitive.path, VectorFillRule::NonZero)
                    .map_err(|error| {
                        JsValue::from_str(&format!("asset-viewer-cgm-fill:{error}"))
                    })?;
            if triangles.is_empty() {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-cgm-fill-produced-no-triangles:{source_element}"
                )));
            }
            total_triangles += triangles.len() / 3;
            if total_triangles > MAX_TRIANGLES {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-triangle-limit: actual={total_triangles}; maximum={MAX_TRIANGLES}"
                )));
            }
            let positions = triangles
                .into_iter()
                .map(|[x, y]| [x, y, 0.0])
                .collect::<Vec<_>>();
            let (bounds_min, bounds_max) = bounds(&positions)?;
            let id = presentation_target_id(
                self.manifest.session_scope,
                content_revision,
                PresentationTargetKind::VectorRecord,
                &format!("cgm/element/{source_element}"),
            )
            .map_err(|error| JsValue::from_str(&error))?;
            if let Some((code, message)) = edge_warning {
                warnings.push(ViewerManifestWarning::target(
                    code,
                    "preparation",
                    id.to_string(),
                    message,
                ));
            }
            targets.push(ViewerManifestTarget {
                id: id.to_string(),
                kind: "vector-record",
                source_name: Some(format!("CGM element {source_element}")),
                hierarchy_path: None,
                source_span: Some(ViewerSourceSpan {
                    start: source_record.source_offset,
                    end: source_record.source_offset + source_record.encoded_length,
                }),
                bounds: ViewerTargetBounds {
                    min: bounds_min,
                    max: bounds_max,
                },
                supported_operations: vec!["inspect", "tint", "visibility", "emphasis", "reset"],
            });
            pick_targets.push(PickTarget {
                id: id.to_string(),
                triangle_positions: positions.clone(),
            });
            target_identities.push(id);
            prepared.push((
                Mesh::uniform_normal(positions, [0.0, 0.0, 1.0]),
                Color::rgb(fill_rgb[0], fill_rgb[1], fill_rgb[2]),
            ));
        }

        let presentation_status = if warnings.is_empty() {
            "complete"
        } else {
            "partial"
        };
        let candidate_manifest = ViewerManifest {
            kind: "tokimu-asset-viewer-manifest",
            schema_version: MANIFEST_SCHEMA_VERSION,
            session_scope: self.manifest.session_scope,
            content_revision,
            source: Some(ViewerManifestSource {
                format: "cgm".to_owned(),
                file_name: file_name.to_owned(),
                source_bytes: bytes.len(),
                importer_authority: "cgm-corpus-bounded-partial-fill-profile",
            }),
            presentation_status,
            warnings,
            targets,
            authority: MANIFEST_AUTHORITY,
        };
        let camera_profile = SurfaceCameraProfile::Flat {
            center: [0.5, 0.5],
            zoom: 1.7,
        };
        let camera = camera_for_profile(camera_profile, self.width, self.height)
            .ok_or_else(|| JsValue::from_str("asset-viewer-cgm-camera-invalid"))?;
        let mut source_material_colors = Vec::<Color>::new();
        let source_material_handles = prepared
            .iter()
            .map(|(_, color)| {
                let index = source_material_colors
                    .iter()
                    .position(|candidate| candidate == color)
                    .unwrap_or_else(|| {
                        source_material_colors.push(*color);
                        source_material_colors.len() - 1
                    });
                MaterialHandle((index + 1) as u64)
            })
            .collect::<Vec<_>>();
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        let mut presentation_draws = Vec::with_capacity(prepared.len());
        renderer
            .replace_resource_set(|candidate| {
                let pipeline = candidate.register_pipeline(&Pipeline::new(
                    "asset-viewer-cgm-partial-fill",
                    PipelineKind::SolidColor2d,
                ))?;
                candidate.upload_camera(CAMERA, camera);
                for (index, color) in source_material_colors.iter().enumerate() {
                    candidate.upload_material(
                        MaterialHandle((index + 1) as u64),
                        &Material::new(format!("asset-viewer-cgm-source-{index}"), *color),
                    )?;
                }
                let mut commands = vec![RenderCommand::Clear(ClearCommand {
                    color: Color::rgb(0.96, 0.97, 0.98),
                })];
                for (index, (mesh, _)) in prepared.iter().enumerate() {
                    let handle = (index + 1) as u64;
                    candidate.upload_mesh(MeshHandle(handle), mesh);
                    let draw = DrawMeshCommand {
                        mesh: MeshHandle(handle),
                        material: source_material_handles[index],
                        pipeline,
                        instance: Instance2d::identity(),
                        camera: Some(CAMERA),
                        viewport: None,
                    };
                    presentation_draws.push(draw);
                    commands.push(RenderCommand::DrawMesh(draw));
                }
                candidate.begin_frame();
                candidate.submit(&commands);
                Ok(())
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        present(renderer)?;
        let resource_set = renderer.current_resource_set();
        self.camera_profile = camera_profile;
        self.fit_camera_profile = camera_profile;
        self.manifest = candidate_manifest;
        self.pick_targets = pick_targets;
        let mut control = PresentationControl::default();
        let mut bindings = Vec::with_capacity(target_identities.len());
        for ((target, (_, color)), draw) in target_identities
            .into_iter()
            .zip(prepared.iter())
            .zip(presentation_draws)
        {
            control
                .register_target(
                    target.clone(),
                    SourcePresentation::new(
                        PresentationColor::new_unchecked(color.r, color.g, color.b),
                        1.0,
                        true,
                    )
                    .map_err(|error| JsValue::from_str(&error.to_string()))?,
                )
                .map_err(|error| JsValue::from_str(&error.to_string()))?;
            bindings.push(PresentationBinding { target, draw });
        }
        self.presentation = Some(ScenePresentation {
            control,
            bindings,
            clear_color: Color::rgb(0.96, 0.97, 0.98),
        });
        Ok(format!(
            "kind=tokimu-asset-viewer-load; format=cgm; status={presentation_status}; profile={profile}; file={file_name}; source-bytes={}; primitives={}; triangles={total_triangles}; warnings={}; resource-set={resource_set:?}; authority=ar-0034-bounded-partial-fill-presentation",
            bytes.len(),
            prepared.len(),
            self.manifest.warnings.len(),
        ))
    }

    fn load_cgm_diagnostic_outline(
        &mut self,
        file_name: &str,
        bytes: &[u8],
    ) -> Result<String, JsValue> {
        if bytes.len() > MAX_CGM_DIAGNOSTIC_SOURCE_BYTES {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-cgm-diagnostic-rejected:source-byte-limit; actual={}; maximum={MAX_CGM_DIAGNOSTIC_SOURCE_BYTES}",
                bytes.len()
            )));
        }
        let inspection = inspect_binary_cgm(
            bytes,
            CgmDecodeLimits {
                max_input_bytes: MAX_CGM_DIAGNOSTIC_SOURCE_BYTES,
                max_elements: MAX_CGM_DIAGNOSTIC_ELEMENTS,
                max_parameter_bytes: MAX_CGM_DIAGNOSTIC_SOURCE_BYTES,
                max_partitions_per_element: 256,
            },
        )
        .map_err(|error| JsValue::from_str(&format!("asset-viewer-cgm-decode:{error}")))?;
        if inspection.elements.len() > MAX_CGM_DIAGNOSTIC_ELEMENTS {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:decoded-element-limit",
            ));
        }
        if inspection.diagnostics.len() > MAX_CGM_DIAGNOSTICS {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:source-diagnostic-limit",
            ));
        }
        let deferred_text_records = inspection
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.class == 4 && matches!(diagnostic.id, 4..=6))
            .count();
        if !inspection.metafile_defaults_replacements.is_empty() {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:metafile-defaults-replacement-unexecuted",
            ));
        }
        let [picture] = inspection.pictures.as_slice() else {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:requires-exactly-one-picture",
            ));
        };
        if picture.primitives.is_empty() {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:no-lowerable-primitives",
            ));
        }
        if picture.primitives.len() > MAX_CGM_DIAGNOSTIC_PRIMITIVES {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:primitive-limit",
            ));
        }
        if !picture.text_records.is_empty() {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:source-text-requires-separate-reviewed-fallback",
            ));
        }
        if !picture.cell_arrays.is_empty()
            || !picture.pattern_tables.is_empty()
            || !picture.color_tables.is_empty()
        {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:source-raster-or-table-presentation-unexecuted",
            ));
        }
        let structural_match = picture.controls.clip_indicator == Some(CgmClipIndicator::Off)
            && picture
                .primitives
                .iter()
                .all(|primitive| primitive.controls.clip_rectangle.is_none());
        if !structural_match {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:source-clipping-or-coordinate-profile-unexecuted",
            ));
        }
        let fallback_callout_glyphs = Vec::<S1000dFallbackGlyphQuad>::new();
        let fallback_callout_color = None::<[f32; 3]>;
        let vectors = lower_picture_primitives(picture)
            .map_err(|error| JsValue::from_str(&format!("asset-viewer-cgm-vector:{error}")))?;
        if vectors.len() != picture.primitives.len() {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:primitive-lowering-not-complete",
            ));
        }
        let style = VectorStrokeStyle {
            half_width: CGM_DIAGNOSTIC_HALF_WIDTH,
            cap: VectorStrokeCap::Round,
            join: VectorStrokeJoin::Miter,
            miter_limit: 4.0,
        };
        let content_revision = self
            .manifest
            .next_revision()
            .map_err(|error| JsValue::from_str(&error))?;
        let mut grouped_positions = Vec::<[f32; 3]>::new();
        let mut pick_targets = Vec::with_capacity(vectors.len());
        let mut targets = Vec::with_capacity(vectors.len());
        let mut point_count = 0usize;
        let mut contour_count = 0usize;
        let mut degenerate_contours = 0usize;

        for primitive in &vectors {
            let topology_is_admitted = match primitive.topology {
                CgmPrimitiveTopology::Open => {
                    primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
                }
                CgmPrimitiveTopology::Closed => true,
            };
            let color_resolves = primitive
                .state
                .line_color
                .as_ref()
                .and_then(|color| {
                    primitive
                        .state
                        .normalize_explicit_color(&inspection.metafile, color)
                })
                .is_some();
            if !topology_is_admitted || !primitive.path.is_finite() {
                return Err(JsValue::from_str(
                    "asset-viewer-cgm-diagnostic-rejected:primitive-lowering-not-complete",
                ));
            }
            if !color_resolves {
                return Err(JsValue::from_str(
                    "asset-viewer-cgm-diagnostic-rejected:line-colour-unresolved-or-absent",
                ));
            }
            if primitive.state.line_width.is_none() {
                return Err(JsValue::from_str(
                    "asset-viewer-cgm-diagnostic-rejected:line-width-unresolved-or-absent",
                ));
            }
            if primitive.state.line_type.is_none() {
                return Err(JsValue::from_str(
                    "asset-viewer-cgm-diagnostic-rejected:line-type-unresolved-or-absent",
                ));
            }
            let mut target_positions = Vec::new();
            for contour in &primitive.path.contours {
                contour_count = contour_count
                    .checked_add(1)
                    .ok_or_else(|| JsValue::from_str("asset-viewer-s1000d-contour-overflow"))?;
                point_count = point_count
                    .checked_add(contour.points.len())
                    .ok_or_else(|| JsValue::from_str("asset-viewer-s1000d-point-count-overflow"))?;
                if contour_count > MAX_CGM_DIAGNOSTIC_CONTOURS {
                    return Err(JsValue::from_str(
                        "asset-viewer-cgm-diagnostic-rejected:contour-limit",
                    ));
                }
                if point_count > MAX_CGM_DIAGNOSTIC_POINTS {
                    return Err(JsValue::from_str(&format!(
                        "asset-viewer-cgm-diagnostic-rejected:point-limit; actual={point_count}; maximum={MAX_CGM_DIAGNOSTIC_POINTS}"
                    )));
                }
                let triangles = tessellate_stroke_with_style(contour, style).map_err(|error| {
                    JsValue::from_str(&format!("asset-viewer-s1000d-diagnostic-stroke:{error}"))
                })?;
                if triangles.is_empty() {
                    degenerate_contours += 1;
                    continue;
                }
                if triangles.len() % 3 != 0
                    || !triangles
                        .iter()
                        .flatten()
                        .all(|component| component.is_finite())
                {
                    return Err(JsValue::from_str(
                        "asset-viewer-s1000d-diagnostic-stroke-invalid-geometry",
                    ));
                }
                target_positions.extend(
                    triangles
                        .into_iter()
                        .map(|position| [position[0], position[1], 0.0]),
                );
            }
            let next_vertices = grouped_positions
                .len()
                .checked_add(target_positions.len())
                .ok_or_else(|| JsValue::from_str("asset-viewer-s1000d-vertex-count-overflow"))?;
            if next_vertices > MAX_CGM_DIAGNOSTIC_VERTICES {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-cgm-diagnostic-rejected:vertex-limit; actual={next_vertices}; maximum={MAX_CGM_DIAGNOSTIC_VERTICES}"
                )));
            }
            if next_vertices / 3 > MAX_CGM_DIAGNOSTIC_TRIANGLES {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-cgm-diagnostic-rejected:triangle-limit; actual={}; maximum={MAX_CGM_DIAGNOSTIC_TRIANGLES}",
                    next_vertices / 3
                )));
            }
            let mesh_bytes = next_vertices
                .checked_mul(3 * std::mem::size_of::<f32>())
                .ok_or_else(|| JsValue::from_str("asset-viewer-s1000d-mesh-byte-overflow"))?;
            if mesh_bytes > MAX_CGM_DIAGNOSTIC_MESH_BYTES {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-cgm-diagnostic-rejected:mesh-byte-limit; actual={mesh_bytes}; maximum={MAX_CGM_DIAGNOSTIC_MESH_BYTES}"
                )));
            }
            let source_element = primitive.source_element;
            let source_record = inspection
                .elements
                .get(source_element)
                .ok_or_else(|| JsValue::from_str("asset-viewer-s1000d-source-element-missing"))?;
            let id = presentation_target_id(
                self.manifest.session_scope,
                content_revision,
                PresentationTargetKind::VectorRecord,
                &format!("cgm/element/{source_element}"),
            )
            .map_err(|error| JsValue::from_str(&error))?;
            let bounds = if target_positions.is_empty() {
                ViewerTargetBounds {
                    min: [0.0, 0.0, 0.0],
                    max: [0.0, 0.0, 0.0],
                }
            } else {
                let (min, max) = bounds(&target_positions)?;
                ViewerTargetBounds { min, max }
            };
            targets.push(ViewerManifestTarget {
                id: id.to_string(),
                kind: "vector-record",
                source_name: Some(format!("CGM element {source_element}")),
                hierarchy_path: None,
                source_span: Some(ViewerSourceSpan {
                    start: source_record.source_offset,
                    end: source_record.source_offset + source_record.encoded_length,
                }),
                bounds,
                supported_operations: vec!["inspect"],
            });
            pick_targets.push(PickTarget {
                id: id.to_string(),
                triangle_positions: target_positions.clone(),
            });
            grouped_positions.extend(target_positions);
        }
        if grouped_positions.is_empty() {
            return Err(JsValue::from_str(
                "asset-viewer-cgm-diagnostic-rejected:produced-no-geometry",
            ));
        }
        let deferred_feature_kinds = inspection
            .diagnostics
            .iter()
            .map(|diagnostic| (diagnostic.class, diagnostic.id))
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let mut warnings = vec![ViewerManifestWarning::source(
            "cgm-diagnostic-outline-not-complete-presentation",
            "preparation",
            "This is an inspection outline, not a complete CGM image.",
        )];
        if deferred_feature_kinds > 0 {
            warnings.push(ViewerManifestWarning::source(
                "cgm-source-features-deferred",
                "preparation",
                format!(
                    "{deferred_feature_kinds} retained source feature kind(s) are not executed by this inspection outline."
                ),
            ));
        }
        if deferred_text_records > 0 {
            warnings.push(ViewerManifestWarning::source(
                "cgm-source-text-deferred",
                "preparation",
                format!(
                    "{deferred_text_records} source text record(s) are not shown in this inspection outline."
                ),
            ));
        }
        if fallback_callout_glyphs.is_empty() {
            warnings.push(ViewerManifestWarning::source(
                "cgm-source-appearance-not-reproduced",
                "preparation",
                "Text, exact line appearance, colours, background, and extended controls are not shown.",
            ));
        } else {
            warnings.push(ViewerManifestWarning::source(
                "s1000d-fallback-callout-text-approximate",
                "preparation",
                "Callout numbers are shown using Tokimu's built-in bitmap fallback font. Exact font, alignment, and text appearance are not reproduced.",
            ));
            warnings.push(ViewerManifestWarning::source(
                "s1000d-source-appearance-not-reproduced",
                "preparation",
                "Exact line appearance, colours, background, and extended controls are not shown.",
            ));
        }
        let candidate_manifest = ViewerManifest {
            kind: "tokimu-asset-viewer-manifest",
            schema_version: MANIFEST_SCHEMA_VERSION,
            session_scope: self.manifest.session_scope,
            content_revision,
            source: Some(ViewerManifestSource {
                format: "cgm".to_owned(),
                file_name: file_name.to_owned(),
                source_bytes: bytes.len(),
                importer_authority: "ar-0034-bounded-structural-cgm-diagnostic-outline-profile",
            }),
            presentation_status: "diagnostic-only",
            warnings,
            targets,
            authority: MANIFEST_AUTHORITY,
        };
        let camera_profile = SurfaceCameraProfile::Flat {
            center: [0.5, 0.5],
            zoom: 1.7,
        };
        let camera = camera_for_profile(camera_profile, self.width, self.height)
            .ok_or_else(|| JsValue::from_str("asset-viewer-cgm-diagnostic-camera-invalid"))?;
        let mesh = Mesh::uniform_normal(grouped_positions, [0.0, 0.0, 1.0]);
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        renderer
            .replace_resource_set(|candidate| {
                let pipeline = candidate.register_pipeline(&Pipeline::new(
                    "asset-viewer-cgm-diagnostic-outline",
                    PipelineKind::SolidColor2d,
                ))?;
                candidate.upload_camera(CAMERA, camera);
                candidate.upload_material(
                    MATERIAL,
                    &Material::new(
                        "asset-viewer-cgm-inspection-colour",
                        Color::rgb(0.04, 0.48, 0.68),
                    ),
                )?;
                candidate.upload_mesh(MESH, &mesh);
                if let Some(color) = fallback_callout_color {
                    candidate.upload_mesh(S1000D_FALLBACK_GLYPH_MESH, &Mesh::quad());
                    candidate.upload_material(
                        S1000D_FALLBACK_TEXT_MATERIAL,
                        &Material::new(
                            "asset-viewer-s1000d-fallback-callout-colour",
                            Color::rgb(color[0], color[1], color[2]),
                        ),
                    )?;
                }
                let mut commands = vec![
                    RenderCommand::Clear(ClearCommand {
                        color: Color::rgb(0.96, 0.97, 0.98),
                    }),
                    RenderCommand::DrawMesh(DrawMeshCommand {
                        mesh: MESH,
                        material: MATERIAL,
                        pipeline,
                        instance: Instance2d::identity(),
                        camera: Some(CAMERA),
                        viewport: None,
                    }),
                ];
                commands.extend(fallback_callout_glyphs.iter().map(|quad| {
                    RenderCommand::DrawMesh(DrawMeshCommand {
                        mesh: S1000D_FALLBACK_GLYPH_MESH,
                        material: S1000D_FALLBACK_TEXT_MATERIAL,
                        pipeline,
                        instance: Instance2d::new(quad.center, quad.size, quad.rotation),
                        camera: Some(CAMERA),
                        viewport: None,
                    })
                }));
                candidate.begin_frame();
                candidate.submit(&commands);
                Ok(())
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        present(renderer)?;
        let resource_set = renderer.current_resource_set();
        self.camera_profile = camera_profile;
        self.fit_camera_profile = camera_profile;
        self.manifest = candidate_manifest;
        self.pick_targets = pick_targets;
        self.presentation = None;
        Ok(format!(
            "kind=tokimu-asset-viewer-load; format=cgm; status=diagnostic-only; profile=bounded-structural-cgm-diagnostic-outline-v1; file={file_name}; source-bytes={}; primitives={}; triangles={}; degenerate-contours={degenerate_contours}; deferred-feature-kinds={deferred_feature_kinds}; deferred-text-records={deferred_text_records}; fallback-callouts={}; fallback-glyph-cells={}; fallback-provider={}; fallback-alignment={}; grouped-meshes={}; grouped-commands={}; resource-set={resource_set:?}; authority=ar-0034-bounded-structural-cgm-diagnostic-outline-profile",
            bytes.len(),
            picture.primitives.len(),
            mesh.positions.len() / 3,
            picture.text_records.len(),
            fallback_callout_glyphs.len(),
            if fallback_callout_glyphs.is_empty() { "none" } else { "ui-tools-builtin-bitmap" },
            if fallback_callout_glyphs.is_empty() { "none" } else { "approximate-left-baseline" },
            if fallback_callout_glyphs.is_empty() { 1 } else { 2 },
            1 + fallback_callout_glyphs.len(),
        ))
    }

    #[wasm_bindgen(js_name = loadGlb)]
    pub fn load_glb(&mut self, file_name: &str, bytes: &[u8]) -> Result<String, JsValue> {
        validate_file_name(file_name)?;
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-source-byte-limit: actual={}; maximum={MAX_SOURCE_BYTES}",
                bytes.len()
            )));
        }
        let decoded = decode_glb(bytes).map_err(|error| JsValue::from_str(&error.to_string()))?;
        if decoded.primitives.len() != 1 {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-mvp1-glb-profile-requires-one-primitive: actual={}",
                decoded.primitives.len()
            )));
        }
        let primitive = &decoded.primitives[0];
        if primitive.mode != 4 {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-mvp1-glb-profile-requires-triangle-list: mode={}",
                primitive.mode
            )));
        }
        if !primitive.colors_0.is_empty() {
            return Err(JsValue::from_str(
                "asset-viewer-glb-vertex-colour-presentation-deferred-by-ar-0036",
            ));
        }
        if !primitive.joints_0.is_empty()
            || !primitive.weights_0.is_empty()
            || !primitive.morph_targets.is_empty()
        {
            return Err(JsValue::from_str(
                "asset-viewer-mvp2-glb-deformation-presentation-unavailable",
            ));
        }
        let instance = one_scene_instance_for_primitive(&decoded, primitive)?;
        if !is_rigid_affine_transform(instance.transform) {
            return Err(JsValue::from_str(
                "asset-viewer-mvp1-glb-profile-requires-one-rigid-affine-scene-transform",
            ));
        }
        let mesh = prepare_triangle_mesh(primitive, instance.transform)?;
        let pick_positions = mesh.positions.clone();
        let triangle_count = mesh.positions.len() / 3;
        let (bounds_min, bounds_max) = bounds(&mesh.positions)?;
        let center = Vec3::new(
            (bounds_min[0] + bounds_max[0]) * 0.5,
            (bounds_min[1] + bounds_max[1]) * 0.5,
            (bounds_min[2] + bounds_max[2]) * 0.5,
        );
        let extent = Vec3::new(
            bounds_max[0] - bounds_min[0],
            bounds_max[1] - bounds_min[1],
            bounds_max[2] - bounds_min[2],
        );
        let distance = extent.length().max(1.0) * 1.6;
        let camera_profile = SurfaceCameraProfile::RigidModel {
            center: center.to_array(),
            distance,
            yaw: core::f32::consts::FRAC_PI_4,
            pitch: (0.65_f32 / 2.0_f32.sqrt()).atan(),
        };
        let camera = camera_for_profile(camera_profile, self.width, self.height)
            .ok_or_else(|| JsValue::from_str("asset-viewer-mvp1-glb-camera-basis-invalid"))?;
        let content_revision = self
            .manifest
            .next_revision()
            .map_err(|error| JsValue::from_str(&error))?;
        let target_identity = presentation_target_id(
            self.manifest.session_scope,
            content_revision,
            PresentationTargetKind::MeshPrimitive,
            &format!(
                "glb/mesh/{}/primitive/{}",
                primitive.location.mesh, primitive.location.primitive
            ),
        )
        .map_err(|error| JsValue::from_str(&error))?;
        let (source_name, source_name_warning) =
            bounded_source_name(&target_identity, instance.source_name);
        let mut warnings = source_name_warning.into_iter().collect::<Vec<_>>();
        if primitive.material.is_some() {
            warnings.push(ViewerManifestWarning::target(
                "glb-material-presentation-deferred",
                "preparation",
                target_identity.to_string(),
                "The shape is visible, but this viewer cannot show the file's material or texture appearance yet.",
            ));
        }
        let presentation_status = if warnings.is_empty() {
            "complete"
        } else {
            "partial"
        };
        let candidate_manifest = ViewerManifest {
            kind: "tokimu-asset-viewer-manifest",
            schema_version: MANIFEST_SCHEMA_VERSION,
            session_scope: self.manifest.session_scope,
            content_revision,
            source: Some(ViewerManifestSource {
                format: "glb".to_owned(),
                file_name: file_name.to_owned(),
                source_bytes: bytes.len(),
                importer_authority: "gltf-corpus-bounded-glb-decoder",
            }),
            presentation_status,
            warnings,
            targets: vec![ViewerManifestTarget {
                id: target_identity.to_string(),
                kind: "mesh-primitive",
                source_name,
                hierarchy_path: Some(format!(
                    "scene/{}/node/{}",
                    instance.scene_index, instance.node_index
                )),
                source_span: None,
                bounds: ViewerTargetBounds {
                    min: bounds_min,
                    max: bounds_max,
                },
                supported_operations: vec!["inspect", "tint", "visibility", "emphasis", "reset"],
            }],
            authority: MANIFEST_AUTHORITY,
        };
        let model_pipeline = Pipeline::new("asset-viewer-mvp1-glb", PipelineKind::LitColor3d)
            .with_render_state(opaque_model_render_state())
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        let model_color = PresentationColor::new_unchecked(0.72, 0.78, 0.84);
        let mut presentation_draw = None;
        renderer
            .replace_resource_set(|candidate| {
                candidate.upload_mesh(MESH, &mesh);
                candidate.upload_material(
                    MATERIAL,
                    &Material::new("asset-viewer-mvp1-glb", Color::rgb(0.72, 0.78, 0.84)),
                )?;
                candidate.upload_camera(CAMERA, camera);
                let pipeline = candidate.register_pipeline(&model_pipeline)?;
                candidate.begin_frame();
                let draw = DrawMeshCommand {
                    mesh: MESH,
                    material: MATERIAL,
                    pipeline,
                    instance: Instance2d::identity(),
                    camera: Some(CAMERA),
                    viewport: None,
                };
                presentation_draw = Some(draw);
                candidate.submit(&[
                    RenderCommand::Clear(ClearCommand {
                        color: Color::rgb(0.025, 0.035, 0.05),
                    }),
                    RenderCommand::DrawMesh(draw),
                ]);
                Ok(())
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        if let Some(light) = inspection_light_for_profile(camera_profile)? {
            renderer.update_experimental_world_directional_light(light);
        }
        present(renderer)?;
        let resource_set = renderer.current_resource_set();
        self.camera_profile = camera_profile;
        self.fit_camera_profile = camera_profile;
        self.manifest = candidate_manifest;
        self.pick_targets = vec![PickTarget {
            id: target_identity.to_string(),
            triangle_positions: pick_positions,
        }];
        let mut control = PresentationControl::default();
        control
            .register_target(
                target_identity.clone(),
                SourcePresentation::new(model_color, 1.0, true)
                    .map_err(|error| JsValue::from_str(&error.to_string()))?,
            )
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        self.presentation = Some(ScenePresentation {
            control,
            bindings: vec![PresentationBinding {
                target: target_identity,
                draw: presentation_draw
                    .ok_or_else(|| JsValue::from_str("asset-viewer-glb-draw-not-staged"))?,
            }],
            clear_color: Color::rgb(0.025, 0.035, 0.05),
        });
        Ok(format!(
            "kind=tokimu-asset-viewer-load; format=glb; status=complete; file={file_name}; source-bytes={}; triangles={triangle_count}; resource-set={:?}; authority=mvp1-single-static-rigid-affine-glb-incubating-adapter",
            bytes.len(),
            resource_set,
        ))
    }

    #[wasm_bindgen(js_name = loadFbx)]
    pub fn load_fbx(&mut self, file_name: &str, bytes: &[u8]) -> Result<String, JsValue> {
        validate_file_name(file_name)?;
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-source-byte-limit: actual={}; maximum={MAX_SOURCE_BYTES}",
                bytes.len()
            )));
        }
        let (expected_meshes, expected_triangles, binary, file_warning) = match file_name {
            "maya_cube_7500_ascii.fbx" => (
                1,
                12,
                false,
                "This preview shows the static shape only; the file's scene organization and appearance are not shown.",
            ),
            "max_edge_visibility_7500_ascii.fbx" => (
                2,
                48,
                false,
                "This preview shows the static shapes only; the file's visible-edge information is not shown.",
            ),
            "blender_suzanne_multimaterial_7400_binary.fbx" => (
                1,
                968,
                true,
                "This preview shows the static shape only; the file's multiple material appearances are not shown.",
            ),
            _ => {
                return Err(JsValue::from_str(
                    "asset-viewer-fbx-static-triangle-profile-unavailable-for-file",
                ));
            }
        };
        let limits = FbxLimits::default();
        let (scene, geometry) = if binary {
            let document = decode_binary_fbx(bytes, limits)
                .map_err(|error| JsValue::from_str(&format!("asset-viewer-fbx-decode:{error}")))?;
            prepare_fbx_source(&document)?
        } else {
            let document = decode_ascii_fbx(bytes, limits)
                .map_err(|error| JsValue::from_str(&format!("asset-viewer-fbx-decode:{error}")))?;
            prepare_fbx_source(&document)?
        };
        let triangle_count = geometry
            .meshes
            .iter()
            .map(|mesh| mesh.triangles.len())
            .sum::<usize>();
        if geometry.meshes.len() != expected_meshes || triangle_count != expected_triangles {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-fbx-selected-profile-mismatch: meshes={}; triangles={triangle_count}",
                geometry.meshes.len()
            )));
        }
        if triangle_count > MAX_TRIANGLES {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-triangle-limit: actual={triangle_count}; maximum={MAX_TRIANGLES}"
            )));
        }

        let content_revision = self
            .manifest
            .next_revision()
            .map_err(|error| JsValue::from_str(&error))?;
        let mut prepared = Vec::with_capacity(geometry.meshes.len());
        let mut targets = Vec::with_capacity(geometry.meshes.len());
        let mut target_ids = Vec::with_capacity(geometry.meshes.len());
        let mut pick_targets = Vec::with_capacity(geometry.meshes.len());
        let mut source_name_warnings = Vec::new();
        let mut all_positions = Vec::new();
        for mesh in &geometry.meshes {
            let prepared_mesh = prepare_fbx_triangle_mesh(mesh)?;
            let mesh_bounds = bounds(&prepared_mesh.positions)?;
            let target_id = presentation_target_id(
                self.manifest.session_scope,
                content_revision,
                PresentationTargetKind::MeshPrimitive,
                &format!("fbx/geometry/{}", mesh.source_id),
            )
            .map_err(|error| JsValue::from_str(&error))?;
            let (source_name, source_name_warning) = bounded_source_name(
                &target_id,
                (!mesh.name.is_empty()).then(|| mesh.name.clone()),
            );
            if let Some(warning) = source_name_warning {
                source_name_warnings.push(warning);
            }
            let hierarchy_path = scene
                .nodes
                .iter()
                .find(|node| node.geometry_ids.contains(&mesh.source_id))
                .map(|node| format!("fbx/model/{}/geometry/{}", node.source_id, mesh.source_id));
            targets.push(ViewerManifestTarget {
                id: target_id.to_string(),
                kind: "mesh-primitive",
                source_name,
                hierarchy_path,
                source_span: None,
                bounds: ViewerTargetBounds {
                    min: mesh_bounds.0,
                    max: mesh_bounds.1,
                },
                supported_operations: vec!["inspect", "tint", "visibility", "emphasis", "reset"],
            });
            all_positions.extend_from_slice(&prepared_mesh.positions);
            pick_targets.push(PickTarget {
                id: target_id.to_string(),
                triangle_positions: prepared_mesh.positions.clone(),
            });
            target_ids.push(target_id);
            prepared.push(prepared_mesh);
        }
        let (bounds_min, bounds_max) = bounds(&all_positions)?;
        let center = Vec3::new(
            (bounds_min[0] + bounds_max[0]) * 0.5,
            (bounds_min[1] + bounds_max[1]) * 0.5,
            (bounds_min[2] + bounds_max[2]) * 0.5,
        );
        let extent = Vec3::new(
            bounds_max[0] - bounds_min[0],
            bounds_max[1] - bounds_min[1],
            bounds_max[2] - bounds_min[2],
        );
        let camera_profile = SurfaceCameraProfile::RigidModel {
            center: center.to_array(),
            distance: extent.length().max(1.0) * 1.6,
            yaw: core::f32::consts::FRAC_PI_4,
            pitch: (0.65_f32 / 2.0_f32.sqrt()).atan(),
        };
        let camera = camera_for_profile(camera_profile, self.width, self.height)
            .ok_or_else(|| JsValue::from_str("asset-viewer-fbx-camera-basis-invalid"))?;
        let mut warnings = target_ids
            .iter()
            .map(|target| {
                ViewerManifestWarning::target(
                    "fbx-static-shape-preview-incomplete",
                    "preparation",
                    target.to_string(),
                    file_warning,
                )
            })
            .collect::<Vec<_>>();
        warnings.extend(source_name_warnings);
        let candidate_manifest = ViewerManifest {
            kind: "tokimu-asset-viewer-manifest",
            schema_version: MANIFEST_SCHEMA_VERSION,
            session_scope: self.manifest.session_scope,
            content_revision,
            source: Some(ViewerManifestSource {
                format: "fbx".to_owned(),
                file_name: file_name.to_owned(),
                source_bytes: bytes.len(),
                importer_authority: "fbx-corpus-bounded-source-to-static-triangle-evidence",
            }),
            presentation_status: "partial",
            warnings,
            targets,
            authority: MANIFEST_AUTHORITY,
        };

        let model_pipeline = Pipeline::new("asset-viewer-mvp7-fbx", PipelineKind::LitColor3d)
            .with_render_state(opaque_model_render_state())
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        let model_color = PresentationColor::new_unchecked(0.72, 0.78, 0.84);
        let mut presentation_draws = Vec::with_capacity(prepared.len());
        renderer
            .replace_resource_set(|candidate| {
                let pipeline = candidate.register_pipeline(&model_pipeline)?;
                candidate.upload_camera(CAMERA, camera);
                let mut commands = vec![RenderCommand::Clear(ClearCommand {
                    color: Color::rgb(0.025, 0.035, 0.05),
                })];
                for (index, mesh) in prepared.iter().enumerate() {
                    let handle = (index + 1) as u64;
                    let mesh_handle = MeshHandle(handle);
                    let material_handle = MaterialHandle(handle);
                    candidate.upload_mesh(mesh_handle, mesh);
                    candidate.upload_material(
                        material_handle,
                        &Material::new(
                            format!("asset-viewer-mvp7-fbx-{index}"),
                            Color::rgb(0.72, 0.78, 0.84),
                        ),
                    )?;
                    let draw = DrawMeshCommand {
                        mesh: mesh_handle,
                        material: material_handle,
                        pipeline,
                        instance: Instance2d::identity(),
                        camera: Some(CAMERA),
                        viewport: None,
                    };
                    presentation_draws.push(draw);
                    commands.push(RenderCommand::DrawMesh(draw));
                }
                candidate.begin_frame();
                candidate.submit(&commands);
                Ok(())
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        if let Some(light) = inspection_light_for_profile(camera_profile)? {
            renderer.update_experimental_world_directional_light(light);
        }
        present(renderer)?;
        let resource_set = renderer.current_resource_set();
        self.camera_profile = camera_profile;
        self.fit_camera_profile = camera_profile;
        self.manifest = candidate_manifest;
        self.pick_targets = pick_targets;
        let mut control = PresentationControl::default();
        let mut bindings = Vec::with_capacity(target_ids.len());
        for (target, draw) in target_ids.into_iter().zip(presentation_draws) {
            control
                .register_target(
                    target.clone(),
                    SourcePresentation::new(model_color, 1.0, true)
                        .map_err(|error| JsValue::from_str(&error.to_string()))?,
                )
                .map_err(|error| JsValue::from_str(&error.to_string()))?;
            bindings.push(PresentationBinding { target, draw });
        }
        self.presentation = Some(ScenePresentation {
            control,
            bindings,
            clear_color: Color::rgb(0.025, 0.035, 0.05),
        });
        Ok(format!(
            "kind=tokimu-asset-viewer-load; format=fbx; status=partial; file={file_name}; source-bytes={}; meshes={}; triangles={triangle_count}; warnings={}; resource-set={resource_set:?}; authority=mvp7-selected-static-fbx-source-to-prepared-triangle-adapter",
            bytes.len(),
            prepared.len(),
            self.manifest.warnings.len(),
        ))
    }

    #[wasm_bindgen(js_name = loadSvg)]
    pub fn load_svg(&mut self, file_name: &str, bytes: &[u8]) -> Result<String, JsValue> {
        validate_file_name(file_name)?;
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-source-byte-limit: actual={}; maximum={MAX_SOURCE_BYTES}",
                bytes.len()
            )));
        }
        let source = std::str::from_utf8(bytes)
            .map_err(|error| JsValue::from_str(&format!("asset-viewer-svg-not-utf8:{error}")))?;
        let viewport_source =
            asset_viewer_svg_viewport_source(source).map_err(|error| JsValue::from_str(&error))?;
        let records = parse_svg_document_vector_records_with_viewport(
            source,
            12,
            viewport_source,
            Default::default(),
        )
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
        if records.is_empty() || records.len() > MAX_SVG_RECORDS {
            return Err(JsValue::from_str(&format!(
                "asset-viewer-mvp1-svg-record-count: actual={}; maximum={MAX_SVG_RECORDS}",
                records.len()
            )));
        }

        let content_revision = self
            .manifest
            .next_revision()
            .map_err(|error| JsValue::from_str(&error))?;
        let mut prepared = Vec::with_capacity(records.len());
        let mut target_identities = Vec::with_capacity(records.len());
        let mut targets = Vec::with_capacity(records.len());
        let mut pick_targets = Vec::with_capacity(records.len());
        let mut total_triangles = 0usize;
        for (index, record) in records.iter().enumerate() {
            if !record.fill || record.stroke || record.clip_path.is_some() {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-mvp1-svg-profile-requires-fill-only-unclipped-record:index={index}"
                )));
            }
            let SvgColor::Rgba(rgba) = record
                .fill_color
                .ok_or_else(|| JsValue::from_str("asset-viewer-mvp1-svg-fill-color-required"))?;
            let alpha = rgba[3] * record.fill_opacity * record.opacity;
            if (alpha - 1.0).abs() > f32::EPSILON {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-mvp1-svg-profile-requires-opaque-fill:index={index}; alpha={alpha}"
                )));
            }
            let fill_rule = match record.fill_rule {
                SvgFillRule::NonZero => VectorFillRule::NonZero,
                SvgFillRule::EvenOdd => VectorFillRule::EvenOdd,
            };
            let fill_path = record.path_for_fill();
            let triangles = tessellate_general_fill_with_rule(&fill_path, fill_rule)
                .map_err(|error| JsValue::from_str(&error))?;
            total_triangles += triangles.len() / 3;
            if total_triangles > MAX_TRIANGLES {
                return Err(JsValue::from_str(&format!(
                    "asset-viewer-triangle-limit: actual={total_triangles}; maximum={MAX_TRIANGLES}"
                )));
            }
            let positions = triangles
                .into_iter()
                .map(|[x, y]| [x, y, 0.0])
                .collect::<Vec<_>>();
            let (bounds_min, bounds_max) = bounds(&positions)?;
            let id = presentation_target_id(
                self.manifest.session_scope,
                content_revision,
                PresentationTargetKind::VectorRecord,
                &format!("svg/record/{index}"),
            )
            .map_err(|error| JsValue::from_str(&error))?;
            targets.push(ViewerManifestTarget {
                id: id.to_string(),
                kind: "vector-record",
                source_name: None,
                hierarchy_path: None,
                source_span: Some(ViewerSourceSpan {
                    start: record.source_span.start,
                    end: record.source_span.end,
                }),
                bounds: ViewerTargetBounds {
                    min: bounds_min,
                    max: bounds_max,
                },
                supported_operations: vec!["inspect", "tint", "visibility", "emphasis", "reset"],
            });
            pick_targets.push(PickTarget {
                id: id.to_string(),
                triangle_positions: positions.clone(),
            });
            target_identities.push(id);
            prepared.push((
                Mesh::uniform_normal(positions, [0.0, 0.0, 1.0]),
                Color::rgb(rgba[0], rgba[1], rgba[2]),
            ));
        }

        let candidate_manifest = ViewerManifest {
            kind: "tokimu-asset-viewer-manifest",
            schema_version: MANIFEST_SCHEMA_VERSION,
            session_scope: self.manifest.session_scope,
            content_revision,
            source: Some(ViewerManifestSource {
                format: "svg".to_owned(),
                file_name: file_name.to_owned(),
                source_bytes: bytes.len(),
                importer_authority: "ui-tools-bounded-svg-vector-records",
            }),
            presentation_status: "complete",
            warnings: Vec::new(),
            targets,
            authority: MANIFEST_AUTHORITY,
        };

        let mut source_material_colors = Vec::<Color>::new();
        let source_material_handles = prepared
            .iter()
            .map(|(_, color)| {
                let index = source_material_colors
                    .iter()
                    .position(|candidate| candidate == color)
                    .unwrap_or_else(|| {
                        source_material_colors.push(*color);
                        source_material_colors.len() - 1
                    });
                MaterialHandle((index + 1) as u64)
            })
            .collect::<Vec<_>>();

        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        let mut presentation_draws = Vec::with_capacity(prepared.len());
        renderer
            .replace_resource_set(|candidate| {
                let pipeline = candidate.register_pipeline(&Pipeline::new(
                    "asset-viewer-mvp1-svg",
                    PipelineKind::SolidColor2d,
                ))?;
                candidate.upload_camera(CAMERA, Camera::default());
                for (index, color) in source_material_colors.iter().enumerate() {
                    candidate.upload_material(
                        MaterialHandle((index + 1) as u64),
                        &Material::new(format!("asset-viewer-mvp1-svg-source-{index}"), *color),
                    )?;
                }
                let mut commands = vec![RenderCommand::Clear(ClearCommand {
                    color: Color::rgb(0.96, 0.97, 0.98),
                })];
                for (index, (mesh, _)) in prepared.iter().enumerate() {
                    let handle = (index + 1) as u64;
                    candidate.upload_mesh(MeshHandle(handle), mesh);
                    let draw = DrawMeshCommand {
                        mesh: MeshHandle(handle),
                        material: source_material_handles[index],
                        pipeline,
                        instance: Instance2d::identity(),
                        camera: Some(CAMERA),
                        viewport: None,
                    };
                    presentation_draws.push(draw);
                    commands.push(RenderCommand::DrawMesh(draw));
                }
                candidate.begin_frame();
                candidate.submit(&commands);
                Ok(())
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        present(renderer)?;
        let resource_set = renderer.current_resource_set();
        self.camera_profile = SurfaceCameraProfile::default();
        self.fit_camera_profile = SurfaceCameraProfile::default();
        self.manifest = candidate_manifest;
        self.pick_targets = pick_targets;
        let mut control = PresentationControl::default();
        let mut bindings = Vec::with_capacity(target_identities.len());
        for ((target, (_, color)), draw) in target_identities
            .into_iter()
            .zip(prepared.iter())
            .zip(presentation_draws)
        {
            control
                .register_target(
                    target.clone(),
                    SourcePresentation::new(
                        PresentationColor::new_unchecked(color.r, color.g, color.b),
                        1.0,
                        true,
                    )
                    .map_err(|error| JsValue::from_str(&error.to_string()))?,
                )
                .map_err(|error| JsValue::from_str(&error.to_string()))?;
            bindings.push(PresentationBinding { target, draw });
        }
        self.presentation = Some(ScenePresentation {
            control,
            bindings,
            clear_color: Color::rgb(0.96, 0.97, 0.98),
        });
        Ok(format!(
            "kind=tokimu-asset-viewer-load; format=svg; status=complete; file={file_name}; source-bytes={}; records={}; source-materials={}; triangles={total_triangles}; resource-set={:?}; authority=mvp1-opaque-fill-only-svg-incubating-adapter",
            bytes.len(),
            records.len(),
            source_material_colors.len(),
            resource_set,
        ))
    }

    pub fn unload(&mut self) -> Result<String, JsValue> {
        let content_revision = self
            .manifest
            .next_revision()
            .map_err(|error| JsValue::from_str(&error))?;
        let renderer = self
            .renderer
            .as_mut()
            .ok_or_else(|| JsValue::from_str("asset-viewer-surface-disposed"))?;
        renderer
            .replace_resource_set(|candidate| {
                candidate.begin_frame();
                candidate.submit(&[RenderCommand::Clear(ClearCommand {
                    color: Color::rgb(0.025, 0.035, 0.05),
                })]);
                Ok(())
            })
            .map_err(|error| JsValue::from_str(&error.to_string()))?;
        present(renderer)?;
        let resource_set = renderer.current_resource_set();
        self.camera_profile = SurfaceCameraProfile::default();
        self.fit_camera_profile = SurfaceCameraProfile::default();
        self.manifest = ViewerManifest::empty(self.manifest.session_scope, content_revision);
        self.pick_targets.clear();
        self.presentation = None;
        Ok(format!(
            "kind=tokimu-asset-viewer-unload; state=empty; resource-set={:?}; authority=mvp1-atomic-empty-resource-set",
            resource_set,
        ))
    }

    pub fn dispose(&mut self) {
        self.renderer = None;
    }
}

/// Selects the bounded product viewport without changing shared SVG meaning.
///
/// Documents with `viewBox` retain the established importer-owned policy. The
/// only fallback is a positive finite pair of unqualified, unitless root
/// `width` and `height` values, lowered through the existing caller-viewport
/// seam. CSS/physical units, percentages, partial dimensions, and root aspect
/// policy without `viewBox` remain explicit product-profile exclusions.
#[cfg(any(target_arch = "wasm32", test))]
fn asset_viewer_svg_viewport_source(source: &str) -> Result<SvgViewportSource, String> {
    let events = parse_xml_events(XmlSourceId::new(0), source, XmlOptions::default())
        .map_err(|error| error.to_string())?;
    let attributes = events
        .iter()
        .find_map(|event| match event {
            XmlEvent::StartElement {
                name, attributes, ..
            } if name.local_name == "svg" => Some(attributes),
            XmlEvent::StartElement { .. } => None,
            _ => None,
        })
        .ok_or_else(|| "asset-viewer-svg-unitless-size-profile-requires-svg-root".to_owned())?;
    let attribute = |name: &str| {
        attributes.iter().find_map(|attribute| {
            (attribute.name.namespace_uri.is_none() && attribute.name.local_name == name)
                .then(|| attribute.value.trim())
        })
    };
    if attribute("viewBox").is_some() {
        return Ok(SvgViewportSource::DocumentViewBox);
    }
    if attribute("preserveAspectRatio").is_some() {
        return Err(
            "asset-viewer-svg-unitless-size-profile-does-not-admit-preserve-aspect-ratio-without-viewbox"
                .into(),
        );
    }
    let width = attribute("width").ok_or_else(|| {
        "asset-viewer-svg-unitless-size-profile-requires-root-width-and-height".to_owned()
    })?;
    let height = attribute("height").ok_or_else(|| {
        "asset-viewer-svg-unitless-size-profile-requires-root-width-and-height".to_owned()
    })?;
    let parse_dimension = |name: &str, value: &str| {
        let dimension = value.parse::<f32>().map_err(|_| {
            format!("asset-viewer-svg-unitless-size-profile-requires-unitless-numeric-{name}")
        })?;
        if !dimension.is_finite() || dimension <= 0.0 {
            return Err(format!(
                "asset-viewer-svg-unitless-size-profile-requires-positive-finite-{name}"
            ));
        }
        Ok(dimension)
    };
    Ok(SvgViewportSource::Caller([
        0.0,
        0.0,
        parse_dimension("width", width)?,
        parse_dimension("height", height)?,
    ]))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(js_name = createAssetViewerSurface)]
pub async fn create_asset_viewer_surface(
    canvas: HtmlCanvasElement,
    session_scope: u32,
) -> Result<AssetViewerSurface, JsValue> {
    console_error_panic_hook::set_once();
    let width = canvas.width().max(1);
    let height = canvas.height().max(1);
    let renderer = WgpuBackend::for_window(canvas, width, height)
        .await
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    let mut renderer = renderer.into_resource_set_session();
    renderer
        .replace_resource_set(|candidate| {
            candidate.upload_mesh(MESH, &Mesh::triangle());
            candidate.upload_material(
                MATERIAL,
                &Material::new("asset-viewer-mvp1-surface", Color::rgb(0.23, 0.76, 0.88)),
            )?;
            candidate.upload_camera(CAMERA, Camera::default());
            let pipeline = candidate.register_pipeline(&Pipeline::new(
                "asset-viewer-mvp1-surface",
                PipelineKind::SolidColor2d,
            ))?;
            candidate.begin_frame();
            candidate.submit(&[
                RenderCommand::Clear(ClearCommand {
                    color: Color::rgb(0.025, 0.035, 0.05),
                }),
                RenderCommand::DrawMesh(DrawMeshCommand {
                    mesh: MESH,
                    material: MATERIAL,
                    pipeline,
                    instance: Instance2d::identity(),
                    camera: Some(CAMERA),
                    viewport: None,
                }),
            ]);
            Ok(())
        })
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    present(&mut renderer)?;
    Ok(AssetViewerSurface {
        renderer: Some(renderer),
        width,
        height,
        camera_profile: SurfaceCameraProfile::default(),
        fit_camera_profile: SurfaceCameraProfile::default(),
        manifest: ViewerManifest::empty(session_scope, 0),
        pick_targets: Vec::new(),
        presentation: None,
    })
}

#[cfg(target_arch = "wasm32")]
fn pick_prepared_target(
    targets: &[PickTarget],
    camera: Camera,
    width: u32,
    height: u32,
    framebuffer_x: f32,
    framebuffer_y: f32,
) -> Result<Option<String>, JsValue> {
    let ndc_x = framebuffer_x.mul_add(2.0 / width as f32, -1.0);
    let ndc_y = 1.0 - framebuffer_y * (2.0 / height as f32);
    let inverse = (camera.projection * camera.view).inverse();
    if !inverse.is_finite() {
        return Err(JsValue::from_str("asset-viewer-pick-camera-not-invertible"));
    }
    let near = homogeneous_point(inverse * Vec4::new(ndc_x, ndc_y, -1.0, 1.0))?;
    let far = homogeneous_point(inverse * Vec4::new(ndc_x, ndc_y, 1.0, 1.0))?;
    let direction = far - near;
    if !direction.is_finite() || direction.length_squared() <= f32::EPSILON {
        return Err(JsValue::from_str("asset-viewer-pick-ray-degenerate"));
    }

    let mut closest: Option<(f32, &str)> = None;
    for target in targets {
        for triangle in target.triangle_positions.chunks_exact(3) {
            if let Some(distance) = ray_triangle_distance(
                near,
                direction,
                Vec3::from_array(triangle[0]),
                Vec3::from_array(triangle[1]),
                Vec3::from_array(triangle[2]),
            ) {
                if closest.is_none_or(|(current, _)| distance < current) {
                    closest = Some((distance, target.id.as_str()));
                }
            }
        }
    }
    Ok(closest.map(|(_, id)| id.to_owned()))
}

#[cfg(target_arch = "wasm32")]
fn homogeneous_point(point: Vec4) -> Result<Vec3, JsValue> {
    if !point.is_finite() || point.w.abs() <= f32::EPSILON {
        return Err(JsValue::from_str(
            "asset-viewer-pick-homogeneous-point-invalid",
        ));
    }
    Ok(point.truncate() / point.w)
}

#[cfg(target_arch = "wasm32")]
fn ray_triangle_distance(origin: Vec3, direction: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    const EPSILON: f32 = 1.0e-6;
    let edge_1 = b - a;
    let edge_2 = c - a;
    let cross = direction.cross(edge_2);
    let determinant = edge_1.dot(cross);
    if determinant.abs() <= EPSILON {
        return None;
    }
    let inverse = determinant.recip();
    let offset = origin - a;
    let u = offset.dot(cross) * inverse;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = offset.cross(edge_1);
    let v = direction.dot(q) * inverse;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let distance = edge_2.dot(q) * inverse;
    (0.0..=1.0).contains(&distance).then_some(distance)
}

#[cfg(target_arch = "wasm32")]
fn present(renderer: &mut WgpuResourceSetSession) -> Result<(), JsValue> {
    renderer
        .present()
        .map(|_| ())
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[cfg(target_arch = "wasm32")]
fn validate_file_name(file_name: &str) -> Result<(), JsValue> {
    if file_name.is_empty()
        || file_name.len() > MAX_FILE_NAME_BYTES
        || file_name.chars().any(char::is_control)
    {
        return Err(JsValue::from_str(&format!(
            "asset-viewer-file-name-invalid:bytes={};maximum={MAX_FILE_NAME_BYTES}",
            file_name.len()
        )));
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn validate_view_delta(horizontal: f32, vertical: f32) -> Result<(), JsValue> {
    if !horizontal.is_finite()
        || !vertical.is_finite()
        || horizontal.abs() > 2.0
        || vertical.abs() > 2.0
    {
        return Err(JsValue::from_str("asset-viewer-view-delta-out-of-range"));
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn presentation_layer(layer: &str) -> Result<PresentationLayer, JsValue> {
    match layer {
        "application" => Ok(PresentationLayer::Application),
        "selection" => Ok(PresentationLayer::Selection),
        "hover" => Ok(PresentationLayer::Hover),
        "warning" => Ok(PresentationLayer::Warning),
        "hotspot" => Ok(PresentationLayer::Hotspot),
        _ => Err(JsValue::from_str(
            "asset-viewer-presentation-layer-unsupported",
        )),
    }
}

#[cfg(target_arch = "wasm32")]
const fn presentation_layer_name(layer: PresentationLayer) -> &'static str {
    match layer {
        PresentationLayer::Theme => "theme",
        PresentationLayer::Application => "application",
        PresentationLayer::Selection => "selection",
        PresentationLayer::Hover => "hover",
        PresentationLayer::Warning => "warning",
        PresentationLayer::Hotspot => "hotspot",
    }
}

#[cfg(target_arch = "wasm32")]
fn presentation_emphasis(
    emphasis: &str,
) -> Result<(PresentationLayer, PresentationEmphasis, PresentationColor), JsValue> {
    match emphasis {
        "selected" => Ok((
            PresentationLayer::Selection,
            PresentationEmphasis::Selected,
            PresentationColor::new_unchecked(0.15, 0.75, 1.0),
        )),
        "hovered" => Ok((
            PresentationLayer::Hover,
            PresentationEmphasis::Hovered,
            PresentationColor::new_unchecked(1.0, 0.9, 0.25),
        )),
        "warning" => Ok((
            PresentationLayer::Warning,
            PresentationEmphasis::Warning,
            PresentationColor::new_unchecked(1.0, 0.2, 0.1),
        )),
        "hotspot" => Ok((
            PresentationLayer::Hotspot,
            PresentationEmphasis::Hotspot,
            PresentationColor::new_unchecked(1.0, 0.45, 0.05),
        )),
        _ => Err(JsValue::from_str(
            "asset-viewer-presentation-emphasis-unsupported",
        )),
    }
}

#[cfg(target_arch = "wasm32")]
const fn emphasis_name(emphasis: PresentationEmphasis) -> &'static str {
    match emphasis {
        PresentationEmphasis::Selected => "selected",
        PresentationEmphasis::Hovered => "hovered",
        PresentationEmphasis::Warning => "warning",
        PresentationEmphasis::Hotspot => "hotspot",
    }
}

#[cfg(any(target_arch = "wasm32", test))]
const fn opaque_model_render_state() -> PipelineRenderState {
    PipelineRenderState {
        blend: BlendMode::Opaque,
        depth_test: DepthTest::LessEqual,
        depth_write: true,
        cull_mode: CullMode::Back,
        color_write: ColorWriteMask::ALL,
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn camera_for_profile(profile: SurfaceCameraProfile, width: u32, height: u32) -> Option<Camera> {
    match profile {
        SurfaceCameraProfile::Flat { center, zoom } => {
            if !zoom.is_finite() || zoom <= 0.0 {
                return None;
            }
            let mut camera = Camera::orthographic_2d_with_height(width as f32, height as f32, 2.0);
            camera.view = Mat4::from_scale(Vec3::new(zoom, zoom, 1.0))
                * Mat4::from_translation(Vec3::new(-center[0], -center[1], 0.0));
            camera.view.is_finite().then_some(camera)
        }
        SurfaceCameraProfile::RigidModel {
            center,
            distance,
            yaw,
            pitch,
        } => {
            let center = Vec3::from_array(center);
            let mut camera = Camera::perspective_3d(width as f32, height as f32);
            let radius = distance * (2.0_f32 + 0.65_f32.powi(2)).sqrt();
            camera.view = try_view_look_at_rh(
                center + orbit_direction(yaw, pitch) * radius,
                center,
                Vec3::Y,
            )?;
            Some(camera)
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn raster_fit_scale(
    image_width: u32,
    image_height: u32,
    surface_width: u32,
    surface_height: u32,
) -> Result<[f32; 2], JsValue> {
    if image_width == 0 || image_height == 0 || surface_width == 0 || surface_height == 0 {
        return Err(JsValue::from_str(
            "asset-viewer-png-fit-requires-nonzero-dimensions",
        ));
    }
    let image_aspect = image_width as f32 / image_height as f32;
    let surface_aspect = surface_width as f32 / surface_height as f32;
    let display_ratio = image_aspect / surface_aspect;
    let maximum_extent = 1.7;
    let scale = if display_ratio >= 1.0 {
        [maximum_extent, maximum_extent / display_ratio]
    } else {
        [maximum_extent * display_ratio, maximum_extent]
    };
    scale
        .iter()
        .all(|value| value.is_finite() && *value > 0.0)
        .then_some(scale)
        .ok_or_else(|| JsValue::from_str("asset-viewer-png-fit-scale-invalid"))
}

#[cfg(any(target_arch = "wasm32", test))]
fn orbit_direction(yaw: f32, pitch: f32) -> Vec3 {
    Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        yaw.cos() * pitch.cos(),
    )
}

#[cfg(target_arch = "wasm32")]
fn inspection_light_for_profile(
    profile: SurfaceCameraProfile,
) -> Result<Option<ExperimentalWorldDirectionalLight>, JsValue> {
    let SurfaceCameraProfile::RigidModel { yaw, pitch, .. } = profile else {
        return Ok(None);
    };
    ExperimentalWorldDirectionalLight::new(orbit_direction(yaw, pitch).to_array())
        .map(Some)
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

/// Product-private semantic shadow for AR-0038.
///
/// This deliberately returns only the bounded ambient-plus-Lambert calculation
/// already used by `LitColor3d`. It does not declare a renderer light resource,
/// coordinate-space contract, or imported material meaning.
#[cfg(test)]
fn inspection_light_intensity(normal: Vec3, direction_to_light: Vec3) -> Option<f32> {
    if !normal.is_finite() || !direction_to_light.is_finite() {
        return None;
    }
    let normal = normal.normalize_or_zero();
    let direction_to_light = direction_to_light.normalize_or_zero();
    if normal.length_squared() == 0.0 || direction_to_light.length_squared() == 0.0 {
        return None;
    }
    Some(0.20 + normal.dot(direction_to_light).max(0.0) * 0.80)
}

#[cfg(test)]
fn rotate_direction_about_y(direction: Vec3, angle: f32) -> Option<Vec3> {
    if !direction.is_finite() || !angle.is_finite() {
        return None;
    }
    let (sin, cos) = angle.sin_cos();
    Some(Vec3::new(
        direction.x * cos + direction.z * sin,
        direction.y,
        -direction.x * sin + direction.z * cos,
    ))
}

#[cfg(target_arch = "wasm32")]
struct GlbSceneInstance {
    transform: TransformMatrix,
    scene_index: usize,
    node_index: usize,
    source_name: Option<String>,
}

#[cfg(target_arch = "wasm32")]
fn one_scene_instance_for_primitive(
    decoded: &gltf_corpus::DecodedModel,
    primitive: &DecodedPrimitive,
) -> Result<GlbSceneInstance, JsValue> {
    let scene = decoded
        .scenes
        .first()
        .ok_or_else(|| JsValue::from_str("asset-viewer-mvp1-glb-scene-unavailable"))?;
    let mut matches = scene.traversal.iter().filter_map(|instance| {
        decoded.nodes.get(instance.node).and_then(|node| {
            (node.mesh == Some(primitive.location.mesh)).then(|| GlbSceneInstance {
                transform: instance.world_transform,
                scene_index: scene.index,
                node_index: node.index,
                source_name: node.name.clone(),
            })
        })
    });
    let first = matches
        .next()
        .ok_or_else(|| JsValue::from_str("asset-viewer-mvp1-glb-scene-instance-unavailable"))?;
    if matches.next().is_some() {
        return Err(JsValue::from_str(
            "asset-viewer-mvp1-glb-profile-requires-one-scene-instance",
        ));
    }
    Ok(first)
}

#[cfg(target_arch = "wasm32")]
fn prepare_triangle_mesh(
    primitive: &DecodedPrimitive,
    transform: TransformMatrix,
) -> Result<Mesh, JsValue> {
    let triangle_count = primitive.indices.len() / 3;
    if !primitive.indices.len().is_multiple_of(3) || triangle_count == 0 {
        return Err(JsValue::from_str(
            "asset-viewer-mvp1-glb-profile-requires-nonempty-complete-triangles",
        ));
    }
    if triangle_count > MAX_TRIANGLES {
        return Err(JsValue::from_str(&format!(
            "asset-viewer-triangle-limit: actual={triangle_count}; maximum={MAX_TRIANGLES}"
        )));
    }

    let mut positions = Vec::with_capacity(primitive.indices.len());
    let mut normals = Vec::with_capacity(primitive.indices.len());
    for triangle in primitive.indices.chunks_exact(3) {
        let points = triangle
            .iter()
            .map(|index| {
                primitive
                    .positions
                    .get(*index as usize)
                    .copied()
                    .map(|position| transform_point(transform, position))
                    .ok_or_else(|| JsValue::from_str("asset-viewer-glb-index-outside-positions"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let face_normal = normalized_cross(points[0], points[1], points[2])?;
        for (index, position) in triangle.iter().zip(points) {
            positions.push(position);
            normals.push(
                primitive
                    .normals
                    .get(*index as usize)
                    .copied()
                    .map(|normal| transform_direction(transform, normal))
                    .unwrap_or(face_normal),
            );
        }
    }
    Ok(Mesh::new(positions, normals))
}

#[cfg(target_arch = "wasm32")]
fn prepare_fbx_source(
    document: &impl FbxRecordDocument,
) -> Result<(FbxSourceScene, FbxGeometryEvidence), JsValue> {
    let scene = resolve_source_scene(document)
        .map_err(|error| JsValue::from_str(&format!("asset-viewer-fbx-source-scene:{error}")))?;
    let geometry = lower_static_geometry(document, &scene)
        .map_err(|error| JsValue::from_str(&format!("asset-viewer-fbx-geometry:{error}")))?;
    Ok((scene, geometry))
}

#[cfg(target_arch = "wasm32")]
fn prepare_fbx_triangle_mesh(source: &FbxStaticMesh) -> Result<Mesh, JsValue> {
    if source.triangles.is_empty() {
        return Err(JsValue::from_str(
            "asset-viewer-fbx-profile-requires-nonempty-triangles",
        ));
    }
    let mut positions = Vec::with_capacity(source.triangles.len() * 3);
    let mut normals = Vec::with_capacity(source.triangles.len() * 3);
    for triangle in &source.triangles {
        let [a, b, c] = triangle.map(|index| {
            let point = source.control_points.get(index as usize).ok_or_else(|| {
                JsValue::from_str("asset-viewer-fbx-index-outside-control-points")
            })?;
            let converted = [point[0] as f32, point[1] as f32, point[2] as f32];
            converted
                .into_iter()
                .all(f32::is_finite)
                .then_some(converted)
                .ok_or_else(|| JsValue::from_str("asset-viewer-fbx-coordinate-outside-f32"))
        });
        let points = [a?, b?, c?];
        let normal = normalized_cross(points[0], points[1], points[2])?;
        positions.extend(points);
        normals.extend([normal; 3]);
    }
    Ok(Mesh::new(positions, normals))
}

#[cfg(target_arch = "wasm32")]
fn normalized_cross(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> Result<[f32; 3], JsValue> {
    let ab = Vec3::new(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let ac = Vec3::new(c[0] - a[0], c[1] - a[1], c[2] - a[2]);
    let normal = ab.cross(ac).normalize_or_zero();
    if normal.length_squared() == 0.0 || !normal.is_finite() {
        return Err(JsValue::from_str(
            "asset-viewer-degenerate-prepared-triangle",
        ));
    }
    Ok(normal.to_array())
}

#[cfg(target_arch = "wasm32")]
fn bounds(positions: &[[f32; 3]]) -> Result<([f32; 3], [f32; 3]), JsValue> {
    let first = positions
        .first()
        .copied()
        .ok_or_else(|| JsValue::from_str("asset-viewer-glb-empty-prepared-mesh"))?;
    let mut min = first;
    let mut max = first;
    for position in &positions[1..] {
        for axis in 0..3 {
            min[axis] = min[axis].min(position[axis]);
            max[axis] = max[axis].max(position[axis]);
        }
    }
    Ok((min, max))
}

#[cfg(any(target_arch = "wasm32", test))]
fn is_rigid_affine_transform(matrix: TransformMatrix) -> bool {
    const EPSILON: f32 = 1.0e-5;
    if !matrix.iter().all(|value| value.is_finite())
        || matrix[3].abs() > EPSILON
        || matrix[7].abs() > EPSILON
        || matrix[11].abs() > EPSILON
        || (matrix[15] - 1.0).abs() > EPSILON
    {
        return false;
    }
    let x = [matrix[0], matrix[1], matrix[2]];
    let y = [matrix[4], matrix[5], matrix[6]];
    let z = [matrix[8], matrix[9], matrix[10]];
    let dot = |left: [f32; 3], right: [f32; 3]| {
        left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
    };
    let cross = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    (dot(x, x) - 1.0).abs() <= EPSILON
        && (dot(y, y) - 1.0).abs() <= EPSILON
        && (dot(z, z) - 1.0).abs() <= EPSILON
        && dot(x, y).abs() <= EPSILON
        && dot(x, z).abs() <= EPSILON
        && dot(y, z).abs() <= EPSILON
        && (dot(cross, z) - 1.0).abs() <= EPSILON
}

#[cfg(any(target_arch = "wasm32", test))]
fn transform_point(matrix: TransformMatrix, point: [f32; 3]) -> [f32; 3] {
    [
        matrix[0] * point[0] + matrix[4] * point[1] + matrix[8] * point[2] + matrix[12],
        matrix[1] * point[0] + matrix[5] * point[1] + matrix[9] * point[2] + matrix[13],
        matrix[2] * point[0] + matrix[6] * point[1] + matrix[10] * point[2] + matrix[14],
    ]
}

#[cfg(any(target_arch = "wasm32", test))]
fn transform_direction(matrix: TransformMatrix, direction: [f32; 3]) -> [f32; 3] {
    [
        matrix[0] * direction[0] + matrix[4] * direction[1] + matrix[8] * direction[2],
        matrix[1] * direction[0] + matrix[5] * direction[1] + matrix[9] * direction[2],
        matrix[2] * direction[0] + matrix[6] * direction[1] + matrix[10] * direction[2],
    ]
}

#[cfg(test)]
mod tests {
    use super::{
        asset_viewer_svg_viewport_source, bounded_source_name, camera_for_profile,
        camera_observation, inspection_light_intensity, is_rigid_affine_transform,
        map_s1000d_fallback_callout, opaque_model_render_state, orbit_direction,
        presentation_target_id, rotate_direction_about_y, transform_direction, transform_point,
        SurfaceCameraProfile, ViewerManifest, ViewerManifestSource, ViewerManifestTarget,
        ViewerManifestWarning, ViewerSourceSpan, ViewerTargetBounds, CAMERA_OBSERVATION_AUTHORITY,
        MANIFEST_AUTHORITY, MANIFEST_SCHEMA_VERSION, SURFACE_AUTHORITY,
    };
    use cgm_corpus::{CgmTextOrientation, CgmVdcExtent};
    use presentation_control::PresentationTargetKind;
    use tokimu::math::Vec3;
    use tokimu::{BlendMode, Camera, CullMode, DepthTest};
    use ui_tools::provider::SvgViewportSource;

    #[test]
    fn svg_product_viewport_uses_view_box_or_strict_unitless_root_size() {
        assert_eq!(
            asset_viewer_svg_viewport_source(
                r#"<svg viewBox="0 0 10 20" width="100%" height="2px"/>"#,
            ),
            Ok(SvgViewportSource::DocumentViewBox),
        );
        assert_eq!(
            asset_viewer_svg_viewport_source(r#"<svg width="70" height="35.5"/>"#),
            Ok(SvgViewportSource::Caller([0.0, 0.0, 70.0, 35.5])),
        );
    }

    #[test]
    fn svg_product_unitless_size_rejects_units_missing_and_conflicting_policy() {
        for source in [
            r#"<svg width="70px" height="70"/>"#,
            r#"<svg width="70" height="100%"/>"#,
            r#"<svg width="70"/>"#,
            r#"<svg width="0" height="70"/>"#,
            r#"<svg width="70" height="70" preserveAspectRatio="none"/>"#,
        ] {
            let error = asset_viewer_svg_viewport_source(source)
                .expect_err("non-unitless or conflicting viewport meaning must reject");
            assert!(error.contains("asset-viewer-svg-unitless-size-profile"));
        }
    }

    #[test]
    fn surface_authority_does_not_claim_asset_or_model_meaning() {
        assert!(SURFACE_AUTHORITY.contains("no-asset-or-model-authority"));
    }

    #[test]
    fn s1000d_fallback_callout_maps_source_anchor_height_and_axis_order() {
        let quads = map_s1000d_fallback_callout(
            "4",
            [100, 800],
            100,
            CgmTextOrientation {
                up: [0, 100],
                base: [100, 0],
            },
            CgmVdcExtent {
                first: [0, 1000],
                second: [1000, 0],
            },
        )
        .expect("the observed upright single-digit profile should map");

        assert!(!quads.is_empty());
        assert!(quads.iter().all(|quad| {
            quad.center.iter().all(|value| value.is_finite())
                && quad
                    .size
                    .iter()
                    .all(|value| value.is_finite() && *value > 0.0)
                && quad.rotation.is_finite()
        }));
        assert!(quads.iter().all(|quad| quad.center[0] >= 0.1));
        assert!(
            quads.iter().all(|quad| quad.center[1] <= 0.2),
            "descending source Y must remain descending after normalization"
        );
    }

    #[test]
    fn s1000d_fallback_callout_rejects_unobserved_text_and_orientation() {
        let extent = CgmVdcExtent {
            first: [0, 1000],
            second: [1000, 0],
        };
        assert!(map_s1000d_fallback_callout(
            "A",
            [100, 800],
            100,
            CgmTextOrientation {
                up: [0, 100],
                base: [100, 0],
            },
            extent,
        )
        .is_err());
        assert!(map_s1000d_fallback_callout(
            "1",
            [100, 800],
            100,
            CgmTextOrientation {
                up: [100, 0],
                base: [0, -100],
            },
            extent,
        )
        .is_err());
    }

    #[test]
    fn s1000d_observed_digits_have_a_bounded_fallback_cell_count() {
        let extent = CgmVdcExtent {
            first: [0, 1000],
            second: [1000, 0],
        };
        let orientation = CgmTextOrientation {
            up: [0, 100],
            base: [100, 0],
        };
        let cells = ["1", "2", "3", "4"]
            .into_iter()
            .map(|text| {
                map_s1000d_fallback_callout(text, [100, 800], 100, orientation, extent)
                    .expect("observed callout digit should map")
                    .len()
            })
            .sum::<usize>();
        assert_eq!(cells, 53);
    }

    #[test]
    fn manifest_identity_is_explicitly_session_and_revision_scoped() {
        let mut manifest = ViewerManifest::empty(7, 0);
        assert_eq!(manifest.next_revision().unwrap(), 1);
        let id = presentation_target_id(7, 1, PresentationTargetKind::VectorRecord, "svg/record/0")
            .unwrap();
        assert_eq!(
            id.to_string(),
            "vector-record:session/7/revision/1/svg/record/0"
        );
        let (valid_name, warnings) = bounded_source_name(&id, Some("source-name".to_owned()));
        assert_eq!(valid_name.as_deref(), Some("source-name"));
        assert!(warnings.is_none());
        let (invalid_name, warnings) = bounded_source_name(&id, Some("bad\nname".to_owned()));
        assert!(invalid_name.is_none());
        assert_eq!(warnings.unwrap().code, "source-name-omitted");
        manifest.content_revision = 1;
        manifest.source = Some(ViewerManifestSource {
            format: "svg".to_owned(),
            file_name: "shape.svg".to_owned(),
            source_bytes: 5,
            importer_authority: "test-svg",
        });
        manifest.presentation_status = "complete";
        manifest.targets.push(ViewerManifestTarget {
            id: id.to_string(),
            kind: "vector-record",
            source_name: None,
            hierarchy_path: None,
            source_span: Some(ViewerSourceSpan { start: 0, end: 5 }),
            bounds: ViewerTargetBounds {
                min: [0.0, 0.0, 0.0],
                max: [1.0, 1.0, 0.0],
            },
            supported_operations: vec!["inspect"],
        });
        let source_warning =
            ViewerManifestWarning::source("source-warning", "preparation", "source-scoped warning");
        let source_warning_json = serde_json::to_string(&source_warning).unwrap();
        assert!(source_warning_json.contains("\"scope\":\"source\""));
        assert!(!source_warning_json.contains("targetId"));
        let target_warning = ViewerManifestWarning::target(
            "target-warning",
            "preparation",
            id.to_string(),
            "target-scoped warning",
        );
        let target_warning_json = serde_json::to_string(&target_warning).unwrap();
        assert!(target_warning_json.contains("\"scope\":\"target\""));
        assert!(target_warning_json.contains(&format!("\"targetId\":\"{id}\"")));
        let encoded = serde_json::to_string(&manifest).unwrap();
        assert!(encoded.contains(MANIFEST_SCHEMA_VERSION));
        assert!(encoded.contains(MANIFEST_AUTHORITY));
        assert!(encoded.contains("vector-record:session/7/revision/1/svg/record/0"));
    }

    #[test]
    fn khronos_box_axis_conversion_is_a_rigid_transform() {
        let transform = [
            1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        assert!(is_rigid_affine_transform(transform));
        assert_eq!(
            transform_point(transform, [1.0, 2.0, 3.0]),
            [1.0, 3.0, -2.0]
        );
        assert_eq!(
            transform_direction(transform, [0.0, 1.0, 0.0]),
            [0.0, 0.0, -1.0]
        );
    }

    #[test]
    fn scale_shear_reflection_and_projection_are_not_in_the_mvp1_profile() {
        let identity = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        assert!(is_rigid_affine_transform(identity));
        for (index, value) in [(0, 2.0), (4, 0.5), (10, -1.0), (3, 0.25)] {
            let mut unsupported = identity;
            unsupported[index] = value;
            assert!(!is_rigid_affine_transform(unsupported));
        }
    }

    #[test]
    fn glb_profile_uses_opaque_depth_writing_back_face_culling() {
        let state = opaque_model_render_state();
        assert_eq!(state.blend, BlendMode::Opaque);
        assert_eq!(state.depth_test, DepthTest::LessEqual);
        assert!(state.depth_write);
        assert_eq!(state.cull_mode, CullMode::Back);
    }

    #[test]
    fn rigid_model_resize_rebuilds_perspective_camera_instead_of_flat_camera() {
        let profile = SurfaceCameraProfile::RigidModel {
            center: [0.0, 0.0, 0.0],
            distance: 3.0,
            yaw: core::f32::consts::FRAC_PI_4,
            pitch: (0.65_f32 / 2.0_f32.sqrt()).atan(),
        };
        let wide = camera_for_profile(profile, 689, 240).expect("valid model camera");
        let square = camera_for_profile(profile, 240, 240).expect("valid model camera");
        assert_ne!(wide.projection, Camera::default().projection);
        assert_ne!(wide.projection, square.projection);
        assert_eq!(wide.view, square.view);
    }

    #[test]
    fn flat_camera_preserves_equal_world_distances_across_wide_pixels() {
        let profile = SurfaceCameraProfile::Flat {
            center: [0.5, 0.5],
            zoom: 1.7,
        };
        let width = 960.0;
        let height = 600.0;
        let camera = camera_for_profile(profile, width as u32, height as u32)
            .expect("valid aspect-aware flat camera");
        let projection = camera.projection.to_cols_array_2d();
        let x_pixels_per_world_unit = projection[0][0].abs() * width * 0.5;
        let y_pixels_per_world_unit = projection[1][1].abs() * height * 0.5;
        assert!((x_pixels_per_world_unit - y_pixels_per_world_unit).abs() < 0.000_1);
        assert_ne!(camera.projection, Camera::default().projection);
    }

    #[test]
    fn camera_observation_reports_current_profile_without_provider_identity() {
        let observation = camera_observation(
            SurfaceCameraProfile::RigidModel {
                center: [1.0, 2.0, 3.0],
                distance: 4.0,
                yaw: 0.5,
                pitch: -0.25,
            },
            7,
        );
        let encoded = serde_json::to_string(&observation).unwrap();
        assert!(encoded.contains("\"mode\":\"3d\""));
        assert!(encoded.contains("\"contentRevision\":7"));
        assert!(encoded.contains("\"center\":[1.0,2.0,3.0]"));
        assert!(encoded.contains(CAMERA_OBSERVATION_AUTHORITY));
        assert!(!encoded.contains("CameraHandle"));
    }

    #[test]
    fn ar_0038_separates_world_light_camera_light_and_object_rotation() {
        let normal = Vec3::Z;
        let world_light = Vec3::new(0.35, 0.85, 0.45);
        let first_yaw = 0.0;
        let second_yaw = core::f32::consts::FRAC_PI_2;

        let stationary_world_first = inspection_light_intensity(normal, world_light).unwrap();
        let stationary_world_second = inspection_light_intensity(normal, world_light).unwrap();
        assert_eq!(stationary_world_first, stationary_world_second);

        let camera_light_first =
            inspection_light_intensity(normal, orbit_direction(first_yaw, 0.0)).unwrap();
        let camera_light_second =
            inspection_light_intensity(normal, orbit_direction(second_yaw, 0.0)).unwrap();
        assert!(camera_light_first > camera_light_second);

        let rotated_normal = rotate_direction_about_y(normal, second_yaw).unwrap();
        let object_rotation_first = inspection_light_intensity(normal, world_light).unwrap();
        let object_rotation_second =
            inspection_light_intensity(rotated_normal, world_light).unwrap();
        assert_ne!(object_rotation_first, object_rotation_second);

        for intensity in [
            stationary_world_first,
            camera_light_first,
            camera_light_second,
            object_rotation_first,
            object_rotation_second,
        ] {
            assert!(intensity.is_finite());
            assert!((0.20..=1.0).contains(&intensity));
        }
    }
}
