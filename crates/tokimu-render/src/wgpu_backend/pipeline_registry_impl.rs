use crate::{Pipeline, PipelineHandle, PipelineKind};

use super::{
    pipeline_support::{create_custom_pipeline, create_solid_color_pipeline},
    WgpuBackend, WgpuBackendError, DEPTH_FORMAT,
};

impl WgpuBackend {
    pub fn upload_pipeline(
        &mut self,
        handle: PipelineHandle,
        pipeline: &Pipeline,
    ) -> Result<(), WgpuBackendError> {
        if let Err(error) = pipeline.validate() {
            self.record_backend_diagnostic(format!(
                "pipeline `{}` declaration was rejected before backend compilation: {error}",
                pipeline.label
            ));
            return Err(error.into());
        }
        let Some((
            surface_format,
            material_layout,
            instance_layout,
            camera_layout,
            _directional_light_layout,
        )) = self.pipeline_compilation_context()
        else {
            return Ok(());
        };
        let shader_label = pipeline.backend_shader_label();

        let compiled = match pipeline.kind {
            PipelineKind::SolidColor2d => create_solid_color_pipeline(
                &self._device,
                surface_format,
                DEPTH_FORMAT,
                material_layout,
                instance_layout,
                camera_layout,
                pipeline.render_state,
                pipeline.stencil_mode,
            ),
            PipelineKind::Texture2d => create_custom_pipeline(
                &self._device,
                surface_format,
                DEPTH_FORMAT,
                material_layout,
                instance_layout,
                camera_layout,
                None,
                &pipeline.label,
                &shader_label,
                pipeline
                    .shader_source
                    .as_deref()
                    .or_else(|| pipeline.kind.default_shader_source())
                    .unwrap(),
                &pipeline.vertex_entry_point,
                &pipeline.fragment_entry_point,
                pipeline.render_state,
                pipeline.stencil_mode,
            ),
            PipelineKind::LitColor3d => create_custom_pipeline(
                &self._device,
                surface_format,
                DEPTH_FORMAT,
                material_layout,
                instance_layout,
                camera_layout,
                {
                    #[cfg(feature = "experimental-directional-light")]
                    {
                        Some(_directional_light_layout)
                    }
                    #[cfg(not(feature = "experimental-directional-light"))]
                    {
                        None
                    }
                },
                &pipeline.label,
                &shader_label,
                pipeline
                    .shader_source
                    .as_deref()
                    .or_else(|| pipeline.kind.default_shader_source())
                    .unwrap_or(Pipeline::default_2d_shader_source()),
                &pipeline.vertex_entry_point,
                &pipeline.fragment_entry_point,
                pipeline.render_state,
                pipeline.stencil_mode,
            ),
            #[cfg(feature = "experimental-material-factors")]
            PipelineKind::ExperimentalOpaqueMaterialFactors3d => create_custom_pipeline(
                &self._device,
                surface_format,
                DEPTH_FORMAT,
                material_layout,
                instance_layout,
                camera_layout,
                Some(_directional_light_layout),
                &pipeline.label,
                &shader_label,
                pipeline.kind.default_shader_source().unwrap(),
                &pipeline.vertex_entry_point,
                &pipeline.fragment_entry_point,
                pipeline.render_state,
                pipeline.stencil_mode,
            ),
            PipelineKind::Textured3d | PipelineKind::Textured3dCutout => create_custom_pipeline(
                &self._device,
                surface_format,
                DEPTH_FORMAT,
                material_layout,
                instance_layout,
                camera_layout,
                None,
                &pipeline.label,
                &shader_label,
                pipeline
                    .shader_source
                    .as_deref()
                    .or_else(|| pipeline.kind.default_shader_source())
                    .unwrap_or(Pipeline::default_2d_shader_source()),
                &pipeline.vertex_entry_point,
                &pipeline.fragment_entry_point,
                pipeline.render_state,
                pipeline.stencil_mode,
            ),
            PipelineKind::CustomWgsl2d => create_custom_pipeline(
                &self._device,
                surface_format,
                DEPTH_FORMAT,
                material_layout,
                instance_layout,
                camera_layout,
                None,
                &pipeline.label,
                &shader_label,
                pipeline
                    .shader_source
                    .as_deref()
                    .expect("validated custom WGSL pipelines always contain shader source"),
                &pipeline.vertex_entry_point,
                &pipeline.fragment_entry_point,
                pipeline.render_state,
                pipeline.stencil_mode,
            ),
        };

        let replaced_existing = self.pipelines.contains_key(&handle);
        self.pipeline_registry
            .register_with_handle(handle, pipeline);
        self.pipelines.insert(handle, compiled);
        #[cfg(feature = "experimental-directional-light")]
        #[allow(unused_mut)]
        let mut uses_directional_light = pipeline.kind == PipelineKind::LitColor3d;
        #[cfg(feature = "experimental-material-factors")]
        {
            uses_directional_light |=
                pipeline.kind == PipelineKind::ExperimentalOpaqueMaterialFactors3d;
        }
        #[cfg(feature = "experimental-directional-light")]
        {
            if uses_directional_light {
                self.lit_pipelines.insert(handle);
            } else {
                self.lit_pipelines.remove(&handle);
            }
        }
        #[cfg(feature = "experimental-material-factors")]
        if pipeline.kind == PipelineKind::ExperimentalOpaqueMaterialFactors3d {
            self.experimental_material_factor_pipelines.insert(handle);
        } else {
            self.experimental_material_factor_pipelines.remove(&handle);
        }
        self.stats.record_pipeline_creation(replaced_existing);
        Ok(())
    }

    pub fn register_pipeline(
        &mut self,
        pipeline: &Pipeline,
    ) -> Result<PipelineHandle, WgpuBackendError> {
        if let Err(error) = pipeline.validate() {
            self.record_backend_diagnostic(format!(
                "pipeline `{}` declaration was rejected before backend compilation: {error}",
                pipeline.label
            ));
            return Err(error.into());
        }
        let handle = self.pipeline_registry.register(pipeline);
        self.upload_pipeline(handle, pipeline)?;
        Ok(handle)
    }

    pub fn pipeline_handle(&self, label: &str) -> Option<PipelineHandle> {
        self.pipeline_registry.handle_for_label(label)
    }
}
