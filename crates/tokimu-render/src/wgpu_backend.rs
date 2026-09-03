mod backend_init;
mod cpu_timer;
mod diagnostics;
mod error;
mod resource_set_staging;
pub use resource_set_staging::{
    WgpuResourceSetCommitObservation, WgpuResourceSetSession, WgpuResourceSetStage,
};
mod scoped_texture_update;
pub use scoped_texture_update::WgpuTextureContentUpdateCandidate;
mod scoped_mesh_update;
pub use scoped_mesh_update::WgpuMeshContentUpdateCandidate;
#[cfg(feature = "experimental-submission-local-geometry")]
mod experimental_submission_local_geometry;
mod material_resources;
mod material_support;
mod mesh_resources;
mod pipeline_registry_impl;
mod pipeline_support;
mod present_impl;
mod render_target_passes;
mod renderer_impl;
mod texture_resources;
mod texture_support;

use crate::resource_set::{RenderResourceSetAuthority, RenderResourceSetId};
use crate::{
    Camera, CameraHandle, Color, Instance2d, MaterialHandle, MaterialOverride, MeshHandle,
    PipelineHandle, PipelineRegistry, Renderable, RenderableHandle, Rgba8TextureDescriptor,
    TextureHandle,
};
use bytemuck::{Pod, Zeroable};
pub use error::WgpuBackendError;
use std::collections::HashMap;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use tokimu_core::math::{Mat4, Vec4};

#[cfg(not(target_arch = "wasm32"))]
type ProviderShared<T> = Arc<T>;
#[cfg(target_arch = "wasm32")]
type ProviderShared<T> = Rc<T>;

/// Reports the renderer-private consequences of replacing a render target.
///
/// Materials counted by `materials_requiring_rebind` still reference the old
/// texture view until their caller uploads them again. This makes target
/// replacement explicit rather than silently retaining stale bind groups.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RenderTargetReplacement {
    pub width: u32,
    pub height: u32,
    pub materials_requiring_rebind: u32,
    pub invalidated_derived_materials: u32,
}

/// Adapter-private evidence from the experimental whole-scene logical reset.
///
/// This does not promise immediate physical GPU reclamation. WGPU may retain
/// submitted resources until its own completion boundary. The experiment only
/// proves that the backend no longer resolves the retired scene's logical
/// handles while retaining its provider session and surface.
#[cfg(feature = "experimental-scene-resource-reset")]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExperimentalSceneResourceResetObservation {
    pub queued_draws: u32,
    pub renderables: u32,
    pub derived_materials: u32,
    pub materials: u32,
    pub textures: u32,
    pub meshes: u32,
    pub pipelines: u32,
    pub pipeline_labels: u32,
    pub cameras: u32,
    pub camera_bindings: u32,
    pub submission_local_meshes: u32,
    pub retained_instance_bindings: u32,
}

/// A backend-local snapshot of renderer-owned offscreen target storage.
///
/// The estimates count the RGBA8 color image and matching `Depth32Float`
/// image allocated for each live render target. They deliberately exclude
/// driver allocation overhead, surface buffers, samplers, views, mip levels,
/// caches, and GPU residency. This is diagnostic evidence, not a portable
/// memory budget or resource-management policy.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RenderTargetResourceObservation {
    /// Number of live renderer-owned offscreen targets.
    pub target_count: u32,
    /// Total color-image pixels across those targets.
    pub color_pixels: u64,
    /// Estimated bytes occupied by RGBA8 color images.
    pub estimated_color_bytes: u64,
    /// Estimated bytes occupied by matching `Depth32Float` images.
    pub estimated_depth_bytes: u64,
    /// Sum of the color and depth image estimates.
    pub estimated_total_bytes: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct GpuVertex {
    position: [f32; 3],
    normal: [f32; 3],
    texture_coordinates: [f32; 2],
}

struct GpuMesh {
    vertex_buffer: wgpu::Buffer,
    vertex_count: u32,
}

struct GpuMaterial {
    base_color: Color,
    texture: Option<TextureHandle>,
    _uniform_buffer: wgpu::Buffer,
    #[cfg(feature = "experimental-material-factors")]
    experimental_opaque_factors: Option<crate::ExperimentalOpaqueMaterialFactors>,
    #[cfg(feature = "experimental-material-factors")]
    _experimental_factor_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    texture_view: Arc<wgpu::TextureView>,
    sampler: Arc<wgpu::Sampler>,
    _fallback_texture: Option<wgpu::Texture>,
    _fallback_view: Option<Arc<wgpu::TextureView>>,
    _fallback_sampler: Option<Arc<wgpu::Sampler>>,
}

#[cfg(feature = "experimental-material-factors")]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
struct GpuExperimentalMaterialFactorUniform {
    base_color_factor: [f32; 4],
    metallic_factor: f32,
    perceptual_roughness_factor: f32,
    _padding: [f32; 2],
}

#[cfg(feature = "experimental-material-factors")]
fn gpu_experimental_material_factor_uniform(
    material: &crate::Material,
) -> GpuExperimentalMaterialFactorUniform {
    gpu_experimental_material_factor_uniform_from(material.experimental_opaque_factors)
}

#[cfg(feature = "experimental-material-factors")]
fn gpu_experimental_material_factor_uniform_from(
    factors: Option<crate::ExperimentalOpaqueMaterialFactors>,
) -> GpuExperimentalMaterialFactorUniform {
    let Some(factors) = factors else {
        return GpuExperimentalMaterialFactorUniform {
            base_color_factor: [1.0; 4],
            metallic_factor: 0.0,
            perceptual_roughness_factor: 1.0,
            _padding: [0.0; 2],
        };
    };
    let color = factors.base_color_factor();
    GpuExperimentalMaterialFactorUniform {
        base_color_factor: [color.r, color.g, color.b, color.a],
        metallic_factor: factors.metallic_factor(),
        perceptual_roughness_factor: factors.perceptual_roughness_factor(),
        _padding: [0.0; 2],
    }
}

struct GpuTexture {
    texture: wgpu::Texture,
    view: Arc<wgpu::TextureView>,
    _depth_texture: Option<wgpu::Texture>,
    depth_view: Option<Arc<wgpu::TextureView>>,
    descriptor: Rgba8TextureDescriptor,
    role: GpuTextureRole,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum GpuTextureRole {
    Source,
    RenderTarget,
}

#[derive(Clone, Copy)]
enum QueuedGeometry {
    Persistent(MeshHandle),
    #[cfg(feature = "experimental-submission-local-geometry")]
    SubmissionLocal(usize),
}

#[derive(Clone, Copy)]
struct QueuedDraw {
    geometry: QueuedGeometry,
    material: MaterialHandle,
    pipeline: PipelineHandle,
    instance: Instance2d,
    camera: Option<CameraHandle>,
    viewport: Option<crate::commands::ViewportRect>,
    material_override: Option<MaterialOverride>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct DerivedMaterialKey {
    source: MaterialHandle,
    replacement_color: Option<[u32; 4]>,
    opacity_multiplier: u32,
}

struct SurfaceState {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    clear_color: Color,
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    camera_bind_group_layout: ProviderShared<wgpu::BindGroupLayout>,
    material_bind_group_layout: ProviderShared<wgpu::BindGroupLayout>,
    instance_bind_group_layout: ProviderShared<wgpu::BindGroupLayout>,
    directional_light_bind_group_layout: ProviderShared<wgpu::BindGroupLayout>,
}

struct ResourceSetStageContext {
    surface_format: wgpu::TextureFormat,
    camera_bind_group_layout: ProviderShared<wgpu::BindGroupLayout>,
    material_bind_group_layout: ProviderShared<wgpu::BindGroupLayout>,
    instance_bind_group_layout: ProviderShared<wgpu::BindGroupLayout>,
    directional_light_bind_group_layout: ProviderShared<wgpu::BindGroupLayout>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
struct GpuInstanceUniform {
    translation: [f32; 2],
    scale: [f32; 2],
    rotation: [f32; 2],
    _padding: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
struct GpuCameraUniform {
    view_projection: [[f32; 4]; 4],
}

/// Converts Tokimu's GL-style `[-1, 1]` clip depth to WGPU's `[0, 1]` depth.
///
/// Camera projection matrices remain Tokimu-owned values. The WGPU provider
/// adapts those values only while constructing its private GPU uniform.
fn wgpu_camera_uniform(camera: Camera) -> GpuCameraUniform {
    let tokimu_to_wgpu_clip = Mat4::from_cols(
        Vec4::X,
        Vec4::Y,
        Vec4::new(0.0, 0.0, 0.5, 0.0),
        Vec4::new(0.0, 0.0, 0.5, 1.0),
    );
    GpuCameraUniform {
        view_projection: (tokimu_to_wgpu_clip * camera.projection * camera.view).to_cols_array_2d(),
    }
}

struct GpuInstanceBinding {
    uniform: GpuInstanceUniform,
    _buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

struct GpuCameraBinding {
    uniform: GpuCameraUniform,
    _buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

#[cfg(feature = "experimental-directional-light")]
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
struct GpuDirectionalLightUniform {
    direction_to_light: [f32; 3],
    _padding: f32,
}

#[cfg(feature = "experimental-directional-light")]
struct GpuDirectionalLightBinding {
    uniform: GpuDirectionalLightUniform,
    _buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

pub struct WgpuBackend {
    stats: crate::renderer::RenderStatsTracker,
    queued_draws: Vec<QueuedDraw>,
    instance_bindings: Vec<GpuInstanceBinding>,
    camera_bindings: HashMap<CameraHandle, GpuCameraBinding>,
    meshes: HashMap<MeshHandle, GpuMesh>,
    #[cfg(feature = "experimental-submission-local-geometry")]
    submission_local_meshes: Vec<GpuMesh>,
    materials: HashMap<MaterialHandle, GpuMaterial>,
    derived_materials: HashMap<DerivedMaterialKey, GpuMaterial>,
    pipelines: HashMap<PipelineHandle, wgpu::RenderPipeline>,
    #[cfg(feature = "experimental-directional-light")]
    lit_pipelines: std::collections::HashSet<PipelineHandle>,
    #[cfg(feature = "experimental-material-factors")]
    experimental_material_factor_pipelines: std::collections::HashSet<PipelineHandle>,
    pipeline_registry: PipelineRegistry,
    renderables: HashMap<RenderableHandle, Renderable>,
    textures: HashMap<TextureHandle, GpuTexture>,
    cameras: HashMap<crate::resources::CameraHandle, Camera>,
    active_camera: crate::resources::CameraHandle,
    #[cfg(feature = "experimental-directional-light")]
    directional_light: crate::ExperimentalWorldDirectionalLight,
    #[cfg(feature = "experimental-directional-light")]
    directional_light_binding: Option<GpuDirectionalLightBinding>,
    _instance: ProviderShared<wgpu::Instance>,
    _device: ProviderShared<wgpu::Device>,
    _queue: ProviderShared<wgpu::Queue>,
    adapter_info: wgpu::AdapterInfo,
    surface_state: Option<SurfaceState>,
    backend_diagnostic_messages: Arc<Mutex<Vec<String>>>,
    resource_set_stage_context: Option<ResourceSetStageContext>,
    resource_set_authority: Arc<RenderResourceSetAuthority>,
    current_resource_set: RenderResourceSetId,
}

impl WgpuBackend {
    fn material_bind_group_layout(&self) -> Option<&wgpu::BindGroupLayout> {
        self.surface_state
            .as_ref()
            .map(|state| state.material_bind_group_layout.as_ref())
            .or_else(|| {
                self.resource_set_stage_context
                    .as_ref()
                    .map(|context| context.material_bind_group_layout.as_ref())
            })
    }

    #[allow(clippy::type_complexity)]
    fn pipeline_compilation_context(
        &self,
    ) -> Option<(
        wgpu::TextureFormat,
        &wgpu::BindGroupLayout,
        &wgpu::BindGroupLayout,
        &wgpu::BindGroupLayout,
        &wgpu::BindGroupLayout,
    )> {
        if let Some(state) = self.surface_state.as_ref() {
            return Some((
                state.config.format,
                state.material_bind_group_layout.as_ref(),
                state.instance_bind_group_layout.as_ref(),
                state.camera_bind_group_layout.as_ref(),
                state.directional_light_bind_group_layout.as_ref(),
            ));
        }
        self.resource_set_stage_context.as_ref().map(|context| {
            (
                context.surface_format,
                context.material_bind_group_layout.as_ref(),
                context.instance_bind_group_layout.as_ref(),
                context.camera_bind_group_layout.as_ref(),
                context.directional_light_bind_group_layout.as_ref(),
            )
        })
    }

    pub fn upload_renderable(&mut self, handle: RenderableHandle, renderable: Renderable) {
        self.renderables.insert(handle, renderable);
    }

    pub fn upload_camera(&mut self, handle: crate::resources::CameraHandle, camera: Camera) {
        self.cameras.insert(handle, camera);
    }

    pub fn set_active_camera(&mut self, handle: crate::resources::CameraHandle) {
        self.active_camera = handle;
    }

    #[cfg(feature = "experimental-directional-light")]
    pub fn update_experimental_world_directional_light(
        &mut self,
        light: crate::ExperimentalWorldDirectionalLight,
    ) -> crate::ExperimentalDirectionalLightUpdateObservation {
        let previous = self.directional_light;
        self.directional_light = light;
        let mut provider_buffer_write = false;
        if let Some(binding) = self.directional_light_binding.as_mut() {
            let uniform = GpuDirectionalLightUniform {
                direction_to_light: light.direction_to_light(),
                _padding: 0.0,
            };
            if binding.uniform != uniform {
                self._queue
                    .write_buffer(&binding._buffer, 0, bytemuck::bytes_of(&uniform));
                binding.uniform = uniform;
                self.stats.record_uniform_buffer_write();
                provider_buffer_write = true;
            }
        }
        crate::ExperimentalDirectionalLightUpdateObservation {
            resource_set: self.current_resource_set,
            previous,
            current: light,
            provider_buffer_write,
        }
    }

    /// Retires all logical resources owned by the current scene while keeping
    /// this backend's adapter, device, queue, surface, diagnostics, and
    /// provider-session instance-binding cache.
    ///
    /// This is a corpus-only experiment. In particular, it is not an atomic
    /// replacement contract: callers cannot stage a successor scene here
    /// before the current scene is retired.
    #[cfg(feature = "experimental-scene-resource-reset")]
    #[doc(hidden)]
    pub fn experimental_reset_scene_resources(
        &mut self,
    ) -> ExperimentalSceneResourceResetObservation {
        let observation = ExperimentalSceneResourceResetObservation {
            queued_draws: self.queued_draws.len() as u32,
            renderables: self.renderables.len() as u32,
            derived_materials: self.derived_materials.len() as u32,
            materials: self.materials.len() as u32,
            textures: self.textures.len() as u32,
            meshes: self.meshes.len() as u32,
            pipelines: self.pipelines.len() as u32,
            pipeline_labels: self.pipeline_registry.label_count() as u32,
            cameras: self.cameras.len() as u32,
            camera_bindings: self.camera_bindings.len() as u32,
            #[cfg(feature = "experimental-submission-local-geometry")]
            submission_local_meshes: self.submission_local_meshes.len() as u32,
            #[cfg(not(feature = "experimental-submission-local-geometry"))]
            submission_local_meshes: 0,
            retained_instance_bindings: self.instance_bindings.len() as u32,
        };

        // Clear owners before dependencies. Materials retain texture views,
        // queued draws retain logical handles, and the registry owns pipeline
        // label identity independently from compiled provider pipelines.
        self.queued_draws.clear();
        self.renderables.clear();
        self.derived_materials.clear();
        self.materials.clear();
        self.textures.clear();
        self.meshes.clear();
        self.pipelines.clear();
        self.pipeline_registry = PipelineRegistry::new();
        self.cameras.clear();
        self.camera_bindings.clear();
        #[cfg(feature = "experimental-submission-local-geometry")]
        self.submission_local_meshes.clear();
        self.active_camera = CameraHandle::default();

        observation
    }
}

#[cfg(test)]
mod tests;
