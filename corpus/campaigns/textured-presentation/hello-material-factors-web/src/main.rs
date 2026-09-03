#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

#[cfg(target_arch = "wasm32")]
use tokimu::{
    Camera, CameraHandle, ClearCommand, Color, DrawMeshCommand, ExperimentalOpaqueMaterialFactors,
    ExperimentalWorldDirectionalLight, Instance2d, Material, MaterialHandle, Mesh, MeshHandle,
    Pipeline, PipelineKind, RenderCommand, RenderResourceSetLifecycle, WgpuBackend,
};
#[cfg(target_arch = "wasm32")]
use tokimu_core::math::{try_view_look_at_rh, Vec3};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{prelude::*, JsCast};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::spawn_local;
#[cfg(target_arch = "wasm32")]
use web_sys::{window, HtmlCanvasElement};

#[cfg(target_arch = "wasm32")]
const MESH: MeshHandle = MeshHandle(1);
#[cfg(target_arch = "wasm32")]
const CAMERA: CameraHandle = CameraHandle(1);

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("hello-material-factors-web is a browser/WASM corpus consumer");
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn start_fixture() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    let canvas = window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("material-canvas"))
        .ok_or_else(|| JsValue::from_str("material-canvas is unavailable"))?
        .dyn_into::<HtmlCanvasElement>()
        .map_err(|_| JsValue::from_str("material-canvas is not a canvas"))?;
    set_state("running");
    set_status("initializing browser WebGPU material-factor experiment");
    spawn_local(async move {
        match run(canvas).await {
            Ok(observation) => {
                set_status(&observation);
                set_state("complete");
            }
            Err(error) => {
                set_status(&format!("status=failed; error={error}"));
                set_state("failed");
            }
        }
    });
    Ok(())
}

#[cfg(target_arch = "wasm32")]
async fn run(canvas: HtmlCanvasElement) -> Result<String, String> {
    let width = canvas.width().max(1);
    let height = canvas.height().max(1);
    let backend = WgpuBackend::for_window(canvas, width, height)
        .await
        .map_err(|error| error.to_string())?;
    let adapter = backend.adapter_name().to_owned();
    let mut renderer = backend.into_resource_set_session();
    renderer
        .replace_resource_set(|stage| {
            stage.upload_mesh(MESH, &Mesh::cube());
            let mut camera = Camera::perspective_3d(width as f32, height as f32);
            camera.view = try_view_look_at_rh(Vec3::new(0.0, 0.7, 5.0), Vec3::ZERO, Vec3::Y)
                .expect("fixed camera basis is valid");
            stage.upload_camera(CAMERA, camera);
            stage.set_active_camera(CAMERA);
            let pipeline = stage.register_pipeline(&Pipeline::new(
                "ar-0040-browser-fixed-material-factors",
                PipelineKind::ExperimentalOpaqueMaterialFactors3d,
            ))?;
            let cases = [(0.0, 0.8), (0.0, 0.2), (0.45, 0.55), (1.0, 0.8), (1.0, 0.2)];
            let mut commands = vec![RenderCommand::Clear(ClearCommand {
                color: Color::rgb(0.025, 0.035, 0.055),
            })];
            for (index, (metallic, roughness)) in cases.into_iter().enumerate() {
                let handle = MaterialHandle(index as u64 + 1);
                let factors = ExperimentalOpaqueMaterialFactors::new(
                    Color::rgba(0.8, 0.25, 0.1, 1.0),
                    metallic,
                    roughness,
                )
                .expect("fixed browser matrix is valid");
                stage.upload_material(
                    handle,
                    &Material::new(format!("browser-case-{index}"), Color::BLACK)
                        .with_experimental_opaque_factors(factors),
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
            stage.begin_frame();
            stage.submit(&commands);
            Ok(())
        })
        .map_err(|error| error.to_string())?;
    renderer.update_experimental_world_directional_light(
        ExperimentalWorldDirectionalLight::new([0.35, 0.85, 0.45])
            .expect("fixed browser light is valid"),
    );
    let stats = renderer.present().map_err(|error| error.to_string())?;
    let diagnostics = renderer.drain_diagnostics();
    if !diagnostics.is_empty() {
        return Err(format!("provider-diagnostics={}", diagnostics.len()));
    }
    Ok(format!(
        "status=complete; review=AR-0040; alternative=C-feature-gated-fixed-binding; target=browser-webgpu-wasm; materials=5; committed-draws={}; extra-uniform-buffers-per-material=1; extra-bind-group-entries-per-material=1; experimental-pipelines=1; provider-diagnostics=0; physical-gpu-completion=unobserved; adapter={adapter}; authority=corpus-private-provider-experiment",
        stats.frame.draw_calls,
    ))
}

#[cfg(target_arch = "wasm32")]
fn set_status(message: &str) {
    if let Some(element) = window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("status"))
    {
        element.set_text_content(Some(message));
    }
}

#[cfg(target_arch = "wasm32")]
fn set_state(state: &str) {
    if let Some(element) = window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
    {
        let _ = element.set_attribute("data-state", state);
    }
}
