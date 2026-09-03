use std::sync::Arc;
use std::time::Instant;

use gltf_corpus::decode_gltf;
use tokimu::{
    run_window_with_app, Camera, CameraHandle, ClearCommand, Color, DrawMeshCommand,
    ExperimentalOpaqueMaterialFactors, ExperimentalWorldDirectionalLight, FrameOutcome, Instance2d,
    Material, MaterialHandle, Mesh, MeshHandle, NativeWindow, Pipeline, PipelineKind,
    PlatformEventHandler, PlatformInputEvent, PlatformResult, RenderCommand, RenderCommandSet,
    RenderResourceSetLifecycle, WgpuBackend, WgpuBackendError, WgpuResourceSetSession,
    WgpuResourceSetStage, WindowConfig,
};
use tokimu_core::math::{try_view_look_at_rh, Vec3};

const MESH: MeshHandle = MeshHandle(1);
const CAMERA: CameraHandle = CameraHandle(1);

fn main() -> PlatformResult<()> {
    run_window_with_app(
        WindowConfig {
            title: "Tokimu AR-0040 material-factor experiment".into(),
            width: 1100,
            height: 520,
        },
        MaterialFactorApp::default(),
    )
}

#[derive(Default)]
struct MaterialFactorApp {
    renderer: Option<WgpuResourceSetSession>,
    commands: Option<RenderCommandSet>,
    reported: bool,
    stage_prepare_commit_us: u128,
    rejected_successor_us: u128,
}

impl PlatformEventHandler for MaterialFactorApp {
    fn on_native_window_created(&mut self, window: Arc<NativeWindow>) -> PlatformResult<()> {
        let size = window.inner_size();
        let backend = WgpuBackend::for_window(window, size.width, size.height)?;
        let mut renderer = backend.into_resource_set_session();
        let mut commands = None;
        let stage_started = Instant::now();
        let commit = renderer.replace_resource_set(|stage| {
            let staged_commands = populate_valid_stage(stage, size.width, size.height)?;
            commands = Some(stage.scope_render_commands(&staged_commands));
            stage.begin_frame();
            stage.submit(&staged_commands);
            Ok(())
        })?;
        self.stage_prepare_commit_us = stage_started.elapsed().as_micros();
        let commands = commands.expect("successful stage retains scoped commands");

        let prior_set = renderer.current_resource_set();
        let rejection_started = Instant::now();
        let rejected = renderer
            .replace_resource_set(populate_incompatible_stage)
            .expect_err("an experimental draw without factors must reject");
        self.rejected_successor_us = rejection_started.elapsed().as_micros();
        assert!(matches!(
            rejected,
            WgpuBackendError::MissingExperimentalMaterialFactors(99)
        ));
        assert_eq!(renderer.current_resource_set(), prior_set);

        let light = ExperimentalWorldDirectionalLight::new([0.35, 0.85, 0.45])
            .expect("fixed corpus light is valid");
        let light_observation = renderer.update_experimental_world_directional_light(light);
        println!(
            "status=ready; review=AR-0040; alternative=C-feature-gated-fixed-binding; target=native-wgpu; materials=5; factors-per-material=6-f32-plus-padding; extra-uniform-buffers-per-material=1; extra-bind-group-entries-per-material=1; experimental-pipelines=1; resource-set={}; stage-prepare-commit-us={}; rejected-successor={rejected:?}; rejected-successor-us={}; prior-preserved=true; light-space=world; light-buffer-write={}; dynamic-material-updates=false; textures=false; timing=local-call-observation-not-performance-proof; authority=corpus-private-provider-experiment",
            prior_set.diagnostic_value(),
            self.stage_prepare_commit_us,
            self.rejected_successor_us,
            light_observation.provider_buffer_write,
        );
        println!("resource-set-commit={commit:?}");
        self.renderer = Some(renderer);
        self.commands = Some(commands);
        Ok(())
    }

    fn on_platform_event(&mut self, event: PlatformInputEvent) -> PlatformResult<()> {
        if let PlatformInputEvent::Resized { width, height } = event {
            if let Some(renderer) = self.renderer.as_mut() {
                renderer.resize_surface(width, height);
                renderer.upload_camera(CAMERA, camera(width, height));
            }
        }
        Ok(())
    }

    fn on_frame(&mut self, _delta_seconds: f64) -> PlatformResult<FrameOutcome> {
        let (Some(renderer), Some(commands)) = (self.renderer.as_mut(), self.commands.as_ref())
        else {
            return Ok(FrameOutcome::Continue);
        };
        renderer.begin_frame();
        renderer.submit_render_command_set(commands)?;
        let present_started = Instant::now();
        let stats = renderer.present()?;
        let present_call_us = present_started.elapsed().as_micros();
        if !self.reported {
            println!(
                "status=complete; review=AR-0040; target=native-wgpu; committed-draws={}; first-present-call-us={present_call_us}; stage-prepare-commit-us={}; rejected-successor-us={}; provider-diagnostics={}; timing=local-call-observation-not-performance-proof; physical-gpu-completion=unobserved; authority=corpus-private-provider-experiment",
                stats.frame.draw_calls,
                self.stage_prepare_commit_us,
                self.rejected_successor_us,
                renderer.drain_diagnostics().len(),
            );
            self.reported = true;
        }
        Ok(FrameOutcome::Continue)
    }
}

fn populate_valid_stage(
    stage: &mut WgpuResourceSetStage,
    width: u32,
    height: u32,
) -> Result<Vec<RenderCommand>, WgpuBackendError> {
    stage.upload_mesh(MESH, &Mesh::cube());
    stage.upload_camera(CAMERA, camera(width, height));
    stage.set_active_camera(CAMERA);
    let pipeline = stage.register_pipeline(&Pipeline::new(
        "ar-0040-fixed-material-factors",
        PipelineKind::ExperimentalOpaqueMaterialFactors3d,
    ))?;
    let cases = [
        (
            "rough-dielectric",
            fixed_factors([0.8, 0.25, 0.1, 1.0], 0.0, 0.8),
        ),
        (
            "smooth-dielectric",
            fixed_factors([0.8, 0.25, 0.1, 1.0], 0.0, 0.2),
        ),
        ("gltf-simple-material", simple_material_factors()),
        (
            "rough-metal",
            fixed_factors([0.8, 0.25, 0.1, 1.0], 1.0, 0.8),
        ),
        (
            "smooth-metal",
            fixed_factors([0.8, 0.25, 0.1, 1.0], 1.0, 0.2),
        ),
    ];
    let mut commands = vec![RenderCommand::Clear(ClearCommand {
        color: Color::rgb(0.025, 0.035, 0.055),
    })];
    for (index, (label, factors)) in cases.into_iter().enumerate() {
        let handle = MaterialHandle(index as u64 + 1);
        stage.upload_material(
            handle,
            &Material::new(label, Color::BLACK).with_experimental_opaque_factors(factors),
        )?;
        commands.push(RenderCommand::DrawMesh(DrawMeshCommand {
            mesh: MESH,
            material: handle,
            pipeline,
            instance: Instance2d::translated(-1.8 + index as f32 * 0.9, 0.0)
                .with_scale([0.34, 0.34]),
            camera: Some(CAMERA),
            viewport: None,
        }));
    }
    Ok(commands)
}

fn fixed_factors(
    color: [f32; 4],
    metallic: f32,
    roughness: f32,
) -> ExperimentalOpaqueMaterialFactors {
    ExperimentalOpaqueMaterialFactors::new(
        Color::rgba(color[0], color[1], color[2], color[3]),
        metallic,
        roughness,
    )
    .expect("fixed factor matrix is valid")
}

fn simple_material_factors() -> ExperimentalOpaqueMaterialFactors {
    const SIMPLE_MATERIAL: &[u8] = include_bytes!(
        "../../../../../third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/SimpleMaterial/glTF-Embedded/SimpleMaterial.gltf"
    );
    let model = decode_gltf(SIMPLE_MATERIAL, ".")
        .expect("pinned embedded SimpleMaterial should decode without external resources");
    let source = model
        .materials
        .first()
        .expect("pinned SimpleMaterial has one material");
    fixed_factors(
        source.base_color_factor,
        source.metallic_factor,
        source.roughness_factor,
    )
}

fn populate_incompatible_stage(stage: &mut WgpuResourceSetStage) -> Result<(), WgpuBackendError> {
    stage.upload_mesh(MESH, &Mesh::cube());
    stage.upload_camera(CAMERA, camera(1100, 520));
    let pipeline = stage.register_pipeline(&Pipeline::new(
        "ar-0040-missing-factor-control",
        PipelineKind::ExperimentalOpaqueMaterialFactors3d,
    ))?;
    stage.upload_material(
        MaterialHandle(99),
        &Material::new("missing-factor-control", Color::rgb(0.8, 0.25, 0.1)),
    )?;
    stage.begin_frame();
    stage.submit(&[RenderCommand::DrawMesh(DrawMeshCommand {
        mesh: MESH,
        material: MaterialHandle(99),
        pipeline,
        instance: Instance2d::identity(),
        camera: Some(CAMERA),
        viewport: None,
    })]);
    Ok(())
}

fn camera(width: u32, height: u32) -> Camera {
    let mut camera = Camera::perspective_3d(width.max(1) as f32, height.max(1) as f32);
    camera.view = try_view_look_at_rh(Vec3::new(0.0, 0.7, 5.0), Vec3::ZERO, Vec3::Y)
        .expect("fixed camera basis is valid");
    camera
}
