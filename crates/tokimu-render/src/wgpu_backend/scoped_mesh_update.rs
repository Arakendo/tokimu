//! WGPU realization of atomic, set-scoped mesh-content replacement.

use std::sync::Arc;

use crate::{
    Mesh, MeshContentUpdateCommitObservation, MeshHandle, RenderMeshContentUpdateLifecycle,
    RenderResourceSetId,
};

use super::mesh_resources::create_gpu_mesh;
use super::{
    GpuMesh, RenderResourceSetAuthority, WgpuBackend, WgpuBackendError, WgpuResourceSetSession,
};

/// Isolated provider candidate. Dropping it preserves the current mesh.
pub struct WgpuMeshContentUpdateCandidate {
    authority: Arc<RenderResourceSetAuthority>,
    resource_set: RenderResourceSetId,
    handle: MeshHandle,
    mesh: GpuMesh,
    vertices: u32,
}

impl WgpuMeshContentUpdateCandidate {
    pub const fn resource_set(&self) -> RenderResourceSetId {
        self.resource_set
    }

    pub const fn mesh(&self) -> MeshHandle {
        self.handle
    }
}

impl RenderMeshContentUpdateLifecycle for WgpuResourceSetSession {
    type Candidate = WgpuMeshContentUpdateCandidate;
    type Error = WgpuBackendError;

    fn prepare_mesh_content_update(
        &self,
        handle: MeshHandle,
        content: &Mesh,
    ) -> Result<Self::Candidate, Self::Error> {
        self.backend().prepare_mesh_content_update(handle, content)
    }

    fn commit_mesh_content_update(
        &mut self,
        candidate: Self::Candidate,
    ) -> Result<MeshContentUpdateCommitObservation, Self::Error> {
        self.backend_mut().commit_mesh_content_update(candidate)
    }
}

impl WgpuBackend {
    fn prepare_mesh_content_update(
        &self,
        handle: MeshHandle,
        content: &Mesh,
    ) -> Result<WgpuMeshContentUpdateCandidate, WgpuBackendError> {
        if !self.meshes.contains_key(&handle) {
            return Err(WgpuBackendError::MissingMesh(handle.0));
        }
        Ok(WgpuMeshContentUpdateCandidate {
            authority: Arc::clone(&self.resource_set_authority),
            resource_set: self.current_resource_set,
            handle,
            mesh: create_gpu_mesh(
                &self._device,
                content,
                "tokimu-mesh-content-update-candidate",
            ),
            vertices: content.vertex_count(),
        })
    }

    fn commit_mesh_content_update(
        &mut self,
        candidate: WgpuMeshContentUpdateCandidate,
    ) -> Result<MeshContentUpdateCommitObservation, WgpuBackendError> {
        if !Arc::ptr_eq(&self.resource_set_authority, &candidate.authority) {
            return Err(WgpuBackendError::MeshContentUpdateWrongProviderSession);
        }
        if candidate.resource_set != self.current_resource_set {
            return Err(WgpuBackendError::MeshContentUpdateStaleResourceSet {
                requested: candidate.resource_set,
                current: self.current_resource_set,
            });
        }
        if !self.meshes.contains_key(&candidate.handle) {
            return Err(WgpuBackendError::MissingMesh(candidate.handle.0));
        }

        self.meshes.insert(candidate.handle, candidate.mesh);
        self.stats.record_mesh_upload(true);
        Ok(MeshContentUpdateCommitObservation {
            resource_set: self.current_resource_set,
            mesh: candidate.handle,
            vertices: candidate.vertices,
        })
    }
}
