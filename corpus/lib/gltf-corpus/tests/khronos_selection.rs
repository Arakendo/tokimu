use std::path::{Path, PathBuf};

use gltf_corpus::{
    decode_glb_file, decode_gltf_file, inspect_glb_file, inspect_gltf, inspect_gltf_file,
    AnimationInterpolation, DecodedCameraProjection, GlbChunkKind,
};

#[test]
fn triangle_json_and_external_buffer_are_structurally_valid() {
    let root = fixture_root();
    let path = root.join("upstream/Models/Triangle/glTF/Triangle.gltf");
    let inspection = inspect_gltf_file(path).expect("Triangle should inspect");

    assert_eq!(inspection.summary.asset_version, "2.0");
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 1);
    assert_eq!(inspection.summary.meshes, 1);
    assert_eq!(inspection.summary.primitives, 1);
    assert_eq!(inspection.summary.accessors, 2);
    assert_eq!(inspection.summary.buffer_views, 2);
    assert_eq!(inspection.summary.buffers, 1);
    assert_eq!(inspection.resolved_buffers.len(), 1);
    assert_eq!(inspection.resolved_buffers[0].declared_byte_length, 44);
    assert_eq!(inspection.resolved_buffers[0].actual_byte_length, 44);
}

#[test]
fn box_glb_has_valid_json_and_binary_chunks() {
    let root = fixture_root();
    let path = root.join("upstream/Models/Box/glTF-Binary/Box.glb");
    let inspection = inspect_glb_file(path).expect("Box GLB should inspect");

    assert_eq!(inspection.version, 2);
    assert_eq!(inspection.declared_byte_length, 1_664);
    assert_eq!(inspection.chunks.len(), 2);
    assert_eq!(inspection.chunks[0].kind, GlbChunkKind::Json);
    assert_eq!(inspection.chunks[1].kind, GlbChunkKind::Binary);
    assert_eq!(inspection.chunks[1].byte_length, 648);
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 2);
    assert_eq!(inspection.summary.meshes, 1);
    assert_eq!(inspection.summary.primitives, 1);
    assert_eq!(inspection.summary.accessors, 3);
    assert_eq!(inspection.summary.buffer_views, 2);
    assert_eq!(inspection.summary.materials, 1);
    let material_path = root.join("upstream/Models/Box/glTF/Box.gltf");
    let material_inspection = inspect_gltf_file(material_path).expect("Box glTF should inspect");
    assert_eq!(material_inspection.materials.len(), 1);
    assert_eq!(
        material_inspection.materials[0].name.as_deref(),
        Some("Red")
    );
    assert_eq!(
        material_inspection.materials[0].base_color_factor,
        Some([0.8, 0.0, 0.0, 1.0])
    );
    assert_eq!(material_inspection.materials[0].base_color_texture, None);
}

#[test]
fn triangle_positions_and_indices_decode() {
    let root = fixture_root();
    let path = root.join("upstream/Models/Triangle/glTF/Triangle.gltf");
    let model = decode_gltf_file(path).expect("Triangle should decode");

    assert_eq!(model.primitives.len(), 1);
    let primitive = &model.primitives[0];
    assert_eq!(primitive.positions.len(), 3);
    assert!(primitive.normals.is_empty());
    assert!(primitive.tex_coords_0.is_empty());
    assert_eq!(primitive.indices, [0, 1, 2]);
    assert_eq!(primitive.bounds.min, [0.0, 0.0, 0.0]);
    assert_eq!(primitive.bounds.max, [1.0, 1.0, 0.0]);
}

#[test]
fn triangle_without_indices_preserves_source_omission_and_prepares_sequential_indices() {
    let root = fixture_root();
    let path = root
        .join("upstream/Models/TriangleWithoutIndices/glTF-Embedded/TriangleWithoutIndices.gltf");
    let source_bytes = std::fs::read(&path).expect("TriangleWithoutIndices source should read");
    let source: serde_json::Value = serde_json::from_slice(&source_bytes)
        .expect("TriangleWithoutIndices source should parse as JSON");
    let source_primitive = &source["meshes"][0]["primitives"][0];
    assert!(
        source_primitive.get("indices").is_none(),
        "the Khronos witness must omit authored indices"
    );

    let inspection = inspect_gltf(&source_bytes).expect("TriangleWithoutIndices should inspect");
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 1);
    assert_eq!(inspection.summary.meshes, 1);
    assert_eq!(inspection.summary.primitives, 1);
    assert_eq!(inspection.summary.accessors, 1);
    assert_eq!(inspection.primitive_topologies[0].mode, 4);

    let model = decode_gltf_file(path).expect("TriangleWithoutIndices should decode");
    assert_eq!(model.primitives.len(), 1);
    let primitive = &model.primitives[0];
    assert_eq!(primitive.positions.len(), 3);
    assert_eq!(primitive.indices, [0, 1, 2]);
    assert_eq!(primitive.indices.len() / 3, 1);
    assert_eq!(primitive.bounds.min, [0.0, 0.0, 0.0]);
    assert_eq!(primitive.bounds.max, [1.0, 1.0, 0.0]);
}

#[test]
fn box_positions_normals_and_indices_decode() {
    let root = fixture_root();
    let path = root.join("upstream/Models/Box/glTF-Binary/Box.glb");
    let model = decode_glb_file(path).expect("Box should decode");

    assert_eq!(model.primitives.len(), 1);
    let primitive = &model.primitives[0];
    assert_eq!(primitive.positions.len(), 24);
    assert_eq!(primitive.normals.len(), 24);
    assert!(primitive.tex_coords_0.is_empty());
    assert_eq!(primitive.indices.len(), 36);
    assert_eq!(primitive.bounds.min, [-0.5, -0.5, -0.5]);
    assert_eq!(primitive.bounds.max, [0.5, 0.5, 0.5]);
    assert!(primitive
        .normals
        .iter()
        .flatten()
        .all(|component| component.is_finite()));
    for indices in primitive.indices.chunks_exact(3) {
        let a = primitive.positions[indices[0] as usize];
        let b = primitive.positions[indices[1] as usize];
        let c = primitive.positions[indices[2] as usize];
        let geometric_normal = cross(subtract(b, a), subtract(c, a));
        for index in indices {
            let authored_normal = primitive.normals[*index as usize];
            assert!(
                dot(geometric_normal, authored_normal) > 0.0,
                "Box triangle {indices:?} winding disagrees with normal at vertex {index}"
            );
        }
    }
}

#[test]
fn box_with_spaces_resolves_buffer_and_retains_encoded_image_uris() {
    let root = fixture_root();
    let path = root.join("upstream/Models/Box With Spaces/glTF/Box With Spaces.gltf");
    let inspection = inspect_gltf_file(&path).expect("Box With Spaces should inspect");

    assert_eq!(inspection.resolved_buffers.len(), 1);
    assert_eq!(inspection.resolved_buffers[0].actual_byte_length, 840);
    assert_eq!(
        inspection.resolved_buffers[0]
            .path
            .file_name()
            .and_then(|name| name.to_str()),
        Some("Box With Spaces.bin")
    );
    assert_eq!(inspection.images.len(), 3);
    assert_eq!(inspection.materials[0].base_color_texture, Some(1));
    assert_eq!(inspection.materials[0].metallic_roughness_texture, Some(2));
    assert_eq!(inspection.materials[0].normal_texture, Some(0));
    assert_eq!(
        inspection.images[0].uri.as_deref(),
        Some("Normal%20Map.png")
    );
    assert_eq!(
        inspection.images[1].uri.as_deref(),
        Some("glTF%20Logo%20With%20Spaces.png")
    );
    assert_eq!(
        inspection.images[2].uri.as_deref(),
        Some("Roughness%20Metallic.png")
    );

    let model = decode_gltf_file(path).expect("Box With Spaces should decode");
    assert_eq!(model.primitives.len(), 1);
    assert_eq!(model.primitives[0].positions.len(), 24);
    assert_eq!(model.primitives[0].indices.len(), 36);
    assert_eq!(model.textures.len(), 3);
    assert_eq!(model.images.len(), 3);
    assert_eq!(model.materials[0].base_color_texture, Some(1));
    assert_eq!(model.materials[0].metallic_roughness_texture, Some(2));
    assert_eq!(model.materials[0].normal_texture, Some(0));
    assert!(model
        .images
        .iter()
        .all(|image| image.encoded_bytes.is_empty()));
}

#[test]
fn unicode_fixture_preserves_source_names_and_resolves_unicode_buffer_path() {
    let root = fixture_root();
    let path = root.join("upstream/Models/Unicode❤♻Test/glTF/Unicode❤♻Test.gltf");
    let source_bytes = std::fs::read(&path).expect("Unicode source should read");
    let source: serde_json::Value =
        serde_json::from_slice(&source_bytes).expect("Unicode source should parse as JSON");
    assert_eq!(source["meshes"][0]["name"], "Unicode❤♻Mesh");

    let inspection = inspect_gltf_file(&path).expect("Unicode fixture should inspect");
    assert_eq!(inspection.resolved_buffers.len(), 1);
    assert_eq!(
        inspection.resolved_buffers[0]
            .path
            .file_name()
            .and_then(|name| name.to_str()),
        Some("Unicode❤♻Binary.bin")
    );
    assert_eq!(
        inspection.materials[0].name.as_deref(),
        Some("Unicode❤♻Material")
    );
    assert_eq!(
        inspection.images[0].uri.as_deref(),
        Some("Unicode❤♻Texture.png")
    );

    let model = decode_gltf_file(path).expect("Unicode fixture should decode");
    assert_eq!(model.primitives.len(), 1);
    assert_eq!(model.primitives[0].positions.len(), 4);
    assert_eq!(model.primitives[0].indices.len(), 6);
    assert_eq!(
        model.materials[0].name.as_deref(),
        Some("Unicode❤♻Material")
    );
    assert_eq!(model.images[0].uri.as_deref(), Some("Unicode❤♻Texture.png"));
}

#[test]
fn simple_material_retains_explicit_pbr_factors_without_evaluating_them() {
    let root = fixture_root();
    let path = root.join("upstream/Models/SimpleMaterial/glTF-Embedded/SimpleMaterial.gltf");
    let model = decode_gltf_file(path).expect("SimpleMaterial should decode");

    assert_eq!(model.primitives.len(), 1);
    assert_eq!(model.primitives[0].material, Some(0));
    assert_eq!(model.materials.len(), 1);
    let material = &model.materials[0];
    assert_eq!(material.base_color_factor, [1.0, 0.766, 0.336, 1.0]);
    assert_eq!(material.metallic_factor, 0.5);
    assert_eq!(material.roughness_factor, 0.1);
    assert_eq!(material.base_color_texture, None);
    assert_eq!(material.metallic_roughness_texture, None);
    assert_eq!(material.normal_texture, None);
    assert!(!material.double_sided);
}

#[test]
fn box_animated_glb_decodes_linear_rotation_and_translation_channels() {
    let root = fixture_root();
    let path = root.join("upstream/Models/BoxAnimated/glTF-Binary/BoxAnimated.glb");
    let inspection = inspect_glb_file(&path).expect("BoxAnimated should inspect");

    assert_eq!(inspection.version, 2);
    assert_eq!(inspection.declared_byte_length, 11_944);
    assert_eq!(inspection.chunks.len(), 2);
    assert_eq!(inspection.chunks[0].kind, GlbChunkKind::Json);
    assert_eq!(inspection.chunks[1].kind, GlbChunkKind::Binary);
    assert_eq!(inspection.chunks[1].byte_length, 9_308);
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 4);
    assert_eq!(inspection.summary.meshes, 2);
    assert_eq!(inspection.summary.animations, 1);
    assert_eq!(inspection.summary.accessors, 10);
    assert_eq!(inspection.summary.buffer_views, 5);

    let model = decode_glb_file(path).expect("BoxAnimated should decode");
    assert_eq!(model.primitives.len(), 2);
    assert_eq!(model.primitives[0].positions.len(), 96);
    assert_eq!(model.primitives[0].indices.len(), 186);
    assert_eq!(model.primitives[1].positions.len(), 224);
    assert_eq!(model.primitives[1].indices.len(), 576);
    assert_eq!(model.animations.len(), 1);
    let animation = &model.animations[0];
    assert_eq!(animation.rotation_channels.len(), 1);
    assert_eq!(animation.channels.len(), 1);

    let rotation = &animation.rotation_channels[0];
    assert_eq!(rotation.node, 2);
    assert_eq!(rotation.interpolation, AnimationInterpolation::Linear);
    assert_eq!(rotation.times, [1.25, 2.5]);
    assert_eq!(rotation.rotations.len(), 2);
    assert!(rotation.rotations.iter().all(|quaternion| {
        let length_squared = quaternion
            .iter()
            .map(|component| component * component)
            .sum::<f32>();
        (length_squared - 1.0).abs() <= 1.0e-4
    }));

    let translation = &animation.channels[0];
    assert_eq!(translation.node, 0);
    assert_eq!(translation.interpolation, AnimationInterpolation::Linear);
    assert_eq!(translation.times, [0.0, 1.25, 2.5, 3.70833]);
    assert_eq!(translation.translations.len(), 4);
}

#[test]
fn interpolation_test_glb_retains_all_source_key_shapes_without_sampling() {
    let root = fixture_root();
    let path = root.join("upstream/Models/InterpolationTest/glTF-Binary/InterpolationTest.glb");
    let inspection = inspect_glb_file(&path).expect("InterpolationTest should inspect");

    assert_eq!(inspection.version, 2);
    assert_eq!(inspection.declared_byte_length, 7_952);
    assert_eq!(inspection.chunks.len(), 2);
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 10);
    assert_eq!(inspection.summary.meshes, 2);
    assert_eq!(inspection.summary.animations, 9);
    assert_eq!(inspection.summary.accessors, 15);
    assert_eq!(inspection.summary.buffer_views, 5);

    let model = decode_glb_file(path).expect("InterpolationTest source keys should decode");
    assert_eq!(model.primitives.len(), 2);
    assert_eq!(model.animations.len(), 9);

    let step_scale = &model.animations[0].scale_channels[0];
    assert_eq!(step_scale.node, 0);
    assert_eq!(step_scale.interpolation, AnimationInterpolation::Step);
    assert_eq!(step_scale.times, [0.0, 0.5, 1.0, 1.5, 2.0]);
    assert_eq!(step_scale.scales.len(), 5);
    assert!(step_scale.in_tangents.is_empty());
    assert!(step_scale.out_tangents.is_empty());

    let linear_scale = &model.animations[1].scale_channels[0];
    assert_eq!(linear_scale.interpolation, AnimationInterpolation::Linear);
    assert_eq!(linear_scale.scales, step_scale.scales);

    let cubic_scale = &model.animations[2].scale_channels[0];
    assert_eq!(
        cubic_scale.interpolation,
        AnimationInterpolation::CubicSpline
    );
    assert_eq!(cubic_scale.scales.len(), 5);
    assert_eq!(cubic_scale.in_tangents.len(), 5);
    assert_eq!(cubic_scale.out_tangents.len(), 5);

    let step_rotation = &model.animations[3].rotation_channels[0];
    assert_eq!(step_rotation.interpolation, AnimationInterpolation::Step);
    assert_eq!(step_rotation.rotations.len(), 5);
    let cubic_rotation = &model.animations[4].rotation_channels[0];
    assert_eq!(
        cubic_rotation.interpolation,
        AnimationInterpolation::CubicSpline
    );
    assert_eq!(cubic_rotation.rotations.len(), 5);
    assert_eq!(cubic_rotation.in_tangents.len(), 5);
    assert_eq!(cubic_rotation.out_tangents.len(), 5);
    assert!(cubic_rotation.rotations.iter().all(|quaternion| {
        let length_squared = quaternion
            .iter()
            .map(|component| component * component)
            .sum::<f32>();
        (length_squared - 1.0).abs() <= 1.0e-4
    }));

    let step_translation = &model.animations[6].channels[0];
    assert_eq!(step_translation.interpolation, AnimationInterpolation::Step);
    let cubic_translation = &model.animations[7].channels[0];
    assert_eq!(
        cubic_translation.interpolation,
        AnimationInterpolation::CubicSpline
    );
    assert_eq!(cubic_translation.translations.len(), 5);
    assert_eq!(cubic_translation.in_tangents.len(), 5);
    assert_eq!(cubic_translation.out_tangents.len(), 5);
    let linear_translation = &model.animations[8].channels[0];
    assert_eq!(
        linear_translation.interpolation,
        AnimationInterpolation::Linear
    );
    assert_eq!(linear_translation.translations.len(), 5);
}

#[test]
fn rigged_simple_glb_decodes_bounded_skin_source_evidence() {
    let root = fixture_root();
    let path = root.join("upstream/Models/RiggedSimple/glTF-Binary/RiggedSimple.glb");
    let inspection = inspect_glb_file(&path).expect("RiggedSimple should inspect");

    assert_eq!(inspection.version, 2);
    assert_eq!(inspection.declared_byte_length, 15_104);
    assert_eq!(inspection.chunks.len(), 2);
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 5);
    assert_eq!(inspection.summary.meshes, 1);
    assert_eq!(inspection.summary.primitives, 1);
    assert_eq!(inspection.summary.animations, 1);
    assert_eq!(inspection.summary.skins, 1);
    assert_eq!(inspection.summary.accessors, 10);

    let model = decode_glb_file(path).expect("RiggedSimple skin source evidence should decode");
    assert_eq!(model.primitives.len(), 1);
    let primitive = &model.primitives[0];
    assert_eq!(primitive.positions.len(), 160);
    assert_eq!(primitive.normals.len(), 160);
    assert_eq!(primitive.joints_0.len(), 160);
    assert_eq!(primitive.weights_0.len(), 160);
    assert_eq!(primitive.indices.len(), 564);
    assert!(primitive.joints_0.iter().flatten().all(|joint| *joint <= 1));
    assert!(primitive
        .weights_0
        .iter()
        .all(|weights| (weights.iter().sum::<f32>() - 1.0).abs() <= 1.0e-4));

    assert_eq!(model.nodes[2].mesh, Some(0));
    assert_eq!(model.nodes[2].skin, Some(0));
    assert_eq!(model.skins.len(), 1);
    let skin = &model.skins[0];
    assert_eq!(skin.name.as_deref(), Some("Armature"));
    assert_eq!(skin.skeleton, Some(3));
    assert_eq!(skin.joints, [3, 4]);
    assert_eq!(skin.inverse_bind_matrices.len(), 2);
    assert!(skin
        .inverse_bind_matrices
        .iter()
        .flatten()
        .all(|component| component.is_finite()));

    assert_eq!(model.animations.len(), 1);
    assert_eq!(model.animations[0].channels.len(), 1);
    assert_eq!(model.animations[0].rotation_channels.len(), 1);
    assert_eq!(model.animations[0].scale_channels.len(), 1);
    assert_eq!(model.animations[0].channels[0].times.len(), 50);
}

#[test]
fn morph_primitives_glb_decodes_per_primitive_position_deltas() {
    let root = fixture_root();
    let path = root.join("upstream/Models/MorphPrimitivesTest/glTF-Binary/MorphPrimitivesTest.glb");
    let inspection = inspect_glb_file(&path).expect("MorphPrimitivesTest should inspect");

    assert_eq!(inspection.version, 2);
    assert_eq!(inspection.declared_byte_length, 53_656);
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 2);
    assert_eq!(inspection.summary.meshes, 1);
    assert_eq!(inspection.summary.primitives, 2);
    assert_eq!(inspection.summary.accessors, 10);
    assert_eq!(inspection.summary.animations, 0);

    let model = decode_glb_file(path).expect("morph source evidence should decode");
    assert_eq!(model.primitives.len(), 2);
    assert_eq!(model.primitives[0].positions.len(), 21);
    assert_eq!(model.primitives[1].positions.len(), 9);
    assert_eq!(model.primitives[0].morph_targets.len(), 1);
    assert_eq!(model.primitives[1].morph_targets.len(), 1);
    assert_eq!(
        model.primitives[0].morph_targets[0].position_deltas.len(),
        21
    );
    assert_eq!(
        model.primitives[1].morph_targets[0].position_deltas.len(),
        9
    );
    assert_eq!(model.primitives[0].morph_default_weights, [0.5]);
    assert_eq!(model.primitives[1].morph_default_weights, [0.5]);
    assert!(model
        .primitives
        .iter()
        .flat_map(|primitive| &primitive.morph_targets)
        .flat_map(|target| &target.position_deltas)
        .flatten()
        .all(|component| component.is_finite()));
    assert!(model.primitives.iter().all(|primitive| {
        primitive.morph_targets[0]
            .position_deltas
            .iter()
            .any(|delta| delta[1] > 0.0)
    }));
}

#[test]
fn box_interleaved_glb_decodes_strided_positions_normals_and_indices() {
    let root = fixture_root();
    let interleaved_path =
        root.join("upstream/Models/BoxInterleaved/glTF-Binary/BoxInterleaved.glb");
    let inspection = inspect_glb_file(&interleaved_path).expect("BoxInterleaved should inspect");

    assert_eq!(inspection.version, 2);
    assert_eq!(inspection.declared_byte_length, 1_632);
    assert_eq!(inspection.chunks.len(), 2);
    assert_eq!(inspection.chunks[0].kind, GlbChunkKind::Json);
    assert_eq!(inspection.chunks[1].kind, GlbChunkKind::Binary);
    assert_eq!(inspection.chunks[1].byte_length, 648);
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 2);
    assert_eq!(inspection.summary.meshes, 1);
    assert_eq!(inspection.summary.primitives, 1);
    assert_eq!(inspection.summary.accessors, 3);
    assert_eq!(inspection.summary.buffer_views, 2);

    let interleaved = decode_glb_file(interleaved_path).expect("BoxInterleaved should decode");
    let ordinary = decode_glb_file(root.join("upstream/Models/Box/glTF-Binary/Box.glb"))
        .expect("Box control should decode");

    assert_eq!(interleaved.primitives.len(), 1);
    assert_eq!(ordinary.primitives.len(), 1);
    let interleaved_primitive = &interleaved.primitives[0];
    let ordinary_primitive = &ordinary.primitives[0];
    assert_eq!(interleaved_primitive.positions.len(), 24);
    assert_eq!(interleaved_primitive.normals.len(), 24);
    assert!(interleaved_primitive.tex_coords_0.is_empty());
    assert_eq!(interleaved_primitive.indices.len(), 36);
    assert_eq!(interleaved_primitive.bounds.min, [-0.5, -0.5, -0.5]);
    assert_eq!(interleaved_primitive.bounds.max, [0.5, 0.5, 0.5]);

    // The two upstream models describe the same cube. Exact decoded equality
    // makes the interleaved layout an independent differential witness for
    // byteStride handling rather than merely another plausible-looking mesh.
    assert_eq!(
        interleaved_primitive.positions,
        ordinary_primitive.positions
    );
    assert_eq!(interleaved_primitive.normals, ordinary_primitive.normals);
    assert_eq!(interleaved_primitive.indices, ordinary_primitive.indices);
    assert_eq!(interleaved.nodes.len(), 2);
    assert_eq!(interleaved.nodes[0].children, [1]);
    assert_eq!(interleaved.nodes[1].mesh, Some(0));
    assert_eq!(interleaved.scenes[0].roots, [0]);
}

#[test]
fn box_vertex_colors_glb_decodes_rgb_with_opaque_alpha() {
    let root = fixture_root();
    let path = root.join("upstream/Models/BoxVertexColors/glTF-Binary/BoxVertexColors.glb");
    let inspection = inspect_glb_file(&path).expect("BoxVertexColors should inspect");

    assert_eq!(inspection.version, 2);
    assert_eq!(inspection.declared_byte_length, 1_924);
    assert_eq!(inspection.chunks.len(), 2);
    assert_eq!(inspection.chunks[0].kind, GlbChunkKind::Json);
    assert_eq!(inspection.chunks[1].kind, GlbChunkKind::Binary);
    assert_eq!(inspection.chunks[1].byte_length, 936);
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 1);
    assert_eq!(inspection.summary.meshes, 1);
    assert_eq!(inspection.summary.primitives, 1);
    assert_eq!(inspection.summary.accessors, 4);
    assert_eq!(inspection.summary.buffer_views, 2);

    let model = decode_glb_file(path).expect("BoxVertexColors should decode");
    assert_eq!(model.primitives.len(), 1);
    let primitive = &model.primitives[0];
    assert_eq!(primitive.positions.len(), 24);
    assert_eq!(primitive.normals.len(), 24);
    assert_eq!(primitive.colors_0.len(), 24);
    assert_eq!(primitive.indices.len(), 36);
    assert_eq!(primitive.bounds.min, [0.0, 0.0, 0.0]);
    assert_eq!(primitive.bounds.max, [1.0, 1.0, 1.0]);
    assert!(primitive.colors_0.iter().all(|color| color[3] == 1.0));
    assert!(primitive.colors_0.contains(&[1.0; 4]));
}

#[test]
fn vertex_color_test_retains_tangents_and_rgba_source_evidence() {
    let root = fixture_root();
    let path = root.join("upstream/Models/VertexColorTest/glTF-Binary/VertexColorTest.glb");
    let model = decode_glb_file(path).expect("VertexColorTest should decode");

    assert_eq!(model.primitives.len(), 2);
    assert_eq!(model.primitives[0].positions.len(), 24);
    assert_eq!(model.primitives[0].tangents.len(), 24);
    assert!(model.primitives[0].colors_0.is_empty());
    assert_eq!(model.primitives[1].positions.len(), 48);
    assert_eq!(model.primitives[1].tangents.len(), 48);
    assert_eq!(model.primitives[1].colors_0.len(), 48);
    assert!(model
        .primitives
        .iter()
        .flat_map(|primitive| primitive.tangents.iter().flatten())
        .all(|component| component.is_finite()));
    assert!(model.primitives[1]
        .colors_0
        .iter()
        .flatten()
        .all(|component| component.is_finite() && (0.0..=1.0).contains(component)));
}

#[test]
fn cameras_fixture_retains_projection_parameters_and_node_references() {
    let root = fixture_root();
    let path = root.join("upstream/Models/Cameras/glTF-Embedded/Cameras.gltf");
    let model = decode_gltf_file(path).expect("Cameras should decode");

    assert_eq!(model.cameras.len(), 2);
    assert_eq!(
        model.cameras[0].projection,
        DecodedCameraProjection::Perspective {
            aspect_ratio: Some(1.0),
            yfov: 0.7,
            znear: 0.01,
            zfar: Some(100.0),
        }
    );
    assert_eq!(
        model.cameras[1].projection,
        DecodedCameraProjection::Orthographic {
            xmag: 1.0,
            ymag: 1.0,
            znear: 0.01,
            zfar: 100.0,
        }
    );
    assert_eq!(model.nodes.len(), 3);
    assert_eq!(model.nodes[0].camera, None);
    assert_eq!(model.nodes[1].camera, Some(0));
    assert_eq!(model.nodes[2].camera, Some(1));
    assert_eq!(model.scenes[0].roots, [0, 1, 2]);
}

#[test]
fn directional_light_fixture_retains_extension_record_and_node_reference() {
    let root = fixture_root();
    let path = root.join("upstream/Models/DirectionalLight/glTF-Binary/DirectionalLight.glb");
    let model = decode_glb_file(path).expect("DirectionalLight should decode");

    assert_eq!(model.primitives.len(), 3);
    assert_eq!(model.directional_lights.len(), 1);
    assert_eq!(model.directional_lights[0].name.as_deref(), Some("Sun"));
    assert_eq!(model.directional_lights[0].color, [0.9, 0.8, 0.1]);
    assert_eq!(model.directional_lights[0].intensity, 1.0);
    assert_eq!(model.nodes.len(), 5);
    assert_eq!(model.nodes[3].directional_light, Some(0));
    assert_eq!(model.nodes[4].camera, Some(0));
}

#[test]
fn box_textured_positions_normals_indices_and_uvs_decode() {
    let root = fixture_root();
    let path = root.join("upstream/Models/BoxTextured/glTF/BoxTextured.gltf");
    let model = decode_gltf_file(&path).expect("BoxTextured should decode");

    assert_eq!(model.primitives.len(), 1);
    let primitive = &model.primitives[0];
    assert_eq!(primitive.positions.len(), 24);
    assert_eq!(primitive.normals.len(), 24);
    assert_eq!(primitive.tex_coords_0.len(), 24);
    assert_eq!(primitive.indices.len(), 36);
    assert_eq!(primitive.bounds.min, [-0.5, -0.5, -0.5]);
    assert_eq!(primitive.bounds.max, [0.5, 0.5, 0.5]);
    assert!(primitive
        .tex_coords_0
        .iter()
        .flatten()
        .all(|value| value.is_finite()));
    assert_eq!(
        primitive
            .tex_coords_0
            .iter()
            .map(|uv| uv[0])
            .fold(f32::NEG_INFINITY, f32::max),
        6.0
    );

    let inspection = inspect_gltf_file(&path).expect("BoxTextured should inspect");
    assert_eq!(inspection.materials.len(), 1);
    assert_eq!(inspection.materials[0].name.as_deref(), Some("Texture"));
    assert_eq!(inspection.materials[0].base_color_texture, Some(0));
    assert_eq!(inspection.textures.len(), 1);
    assert_eq!(inspection.textures[0].source, Some(0));
    assert_eq!(inspection.images.len(), 1);
    assert_eq!(
        inspection.images[0].uri.as_deref(),
        Some("CesiumLogoFlat.png")
    );

    assert_eq!(model.nodes.len(), 2);
    assert_eq!(model.nodes[0].children, [1]);
    assert_eq!(model.nodes[1].mesh, Some(0));
    assert_eq!(model.scenes.len(), 1);
    assert_eq!(model.scenes[0].roots, [0]);
    assert_eq!(
        model.scenes[0]
            .traversal
            .iter()
            .map(|entry| entry.node)
            .collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(
        model.scenes[0].traversal[1].world_transform,
        model.nodes[0].local_transform
    );
}

#[test]
fn box_textured_glb_retains_embedded_image_and_material_source_evidence() {
    let root = fixture_root();
    let path = root.join("upstream/Models/BoxTextured/glTF-Binary/BoxTextured.glb");
    let inspection = inspect_glb_file(&path).expect("BoxTextured GLB should inspect");
    assert_eq!(inspection.declared_byte_length, 5_956);
    assert_eq!(inspection.summary.materials, 1);
    assert_eq!(inspection.summary.textures, 1);
    assert_eq!(inspection.summary.images, 1);

    let model = decode_glb_file(path).expect("BoxTextured GLB should decode");
    assert_eq!(model.primitives.len(), 1);
    assert_eq!(model.primitives[0].material, Some(0));
    assert_eq!(model.materials.len(), 1);
    assert_eq!(model.materials[0].name.as_deref(), Some("Texture"));
    assert_eq!(model.materials[0].base_color_factor, [1.0; 4]);
    assert_eq!(model.materials[0].base_color_texture, Some(0));
    assert_eq!(model.materials[0].metallic_factor, 0.0);
    assert_eq!(model.materials[0].roughness_factor, 1.0);
    assert!(!model.materials[0].double_sided);

    assert_eq!(model.textures.len(), 1);
    assert_eq!(model.textures[0].source, Some(0));
    assert_eq!(model.textures[0].sampler, Some(0));
    assert_eq!(model.samplers.len(), 1);
    assert_eq!(model.samplers[0].mag_filter, Some(9_729));
    assert_eq!(model.samplers[0].min_filter, Some(9_986));
    assert_eq!(model.samplers[0].wrap_s, Some(10_497));
    assert_eq!(model.samplers[0].wrap_t, Some(10_497));

    assert_eq!(model.images.len(), 1);
    let image = &model.images[0];
    assert_eq!(image.mime_type.as_deref(), Some("image/png"));
    assert_eq!(image.uri, None);
    assert_eq!(image.buffer_view, Some(3));
    assert_eq!(image.encoded_bytes.len(), 3_750);
    assert_eq!(&image.encoded_bytes[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn multiple_scenes_decode_independent_meshes_buffers_and_transforms() {
    let root = fixture_root();
    let path = root.join("upstream/Models/MultipleScenes/glTF/MultipleScenes.gltf");
    let model = decode_gltf_file(path).expect("MultipleScenes should decode");

    assert_eq!(model.primitives.len(), 2);
    assert_eq!(model.primitives[0].location.mesh, 0);
    assert_eq!(model.primitives[0].positions.len(), 3);
    assert_eq!(model.primitives[0].indices.len(), 3);
    assert_eq!(model.primitives[1].location.mesh, 1);
    assert_eq!(model.primitives[1].positions.len(), 4);
    assert_eq!(model.primitives[1].indices.len(), 6);

    assert_eq!(model.scenes.len(), 2);
    assert_eq!(model.scenes[0].roots, [0]);
    assert_eq!(model.scenes[1].roots, [1]);
    assert_eq!(model.scenes[0].traversal[0].world_transform[12], 0.0);
    assert_eq!(model.scenes[1].traversal[0].world_transform[12], 0.0);
}

#[test]
fn simple_meshes_decodes_shared_mesh_instances_and_trs_translation() {
    let root = fixture_root();
    let path = root.join("upstream/Models/SimpleMeshes/glTF/SimpleMeshes.gltf");
    let model = decode_gltf_file(path).expect("SimpleMeshes should decode");

    assert_eq!(model.primitives.len(), 1);
    assert_eq!(model.nodes.len(), 2);
    assert_eq!(model.nodes[0].mesh, Some(0));
    assert_eq!(model.nodes[1].mesh, Some(0));
    assert_eq!(model.scenes.len(), 1);
    assert_eq!(model.scenes[0].roots, [0, 1]);
    assert_eq!(model.scenes[0].traversal.len(), 2);
    assert_eq!(model.scenes[0].traversal[0].world_transform[12], 0.0);
    assert_eq!(model.scenes[0].traversal[1].world_transform[12], 1.0);
}

#[test]
fn simple_sparse_accessor_reconstructs_position_overrides() {
    let root = fixture_root();
    let path = root.join("upstream/Models/SimpleSparseAccessor/glTF/SimpleSparseAccessor.gltf");
    let inspection = inspect_gltf_file(&path).expect("SimpleSparseAccessor should inspect");

    assert_eq!(inspection.summary.asset_version, "2.0");
    assert_eq!(inspection.summary.scenes, 1);
    assert_eq!(inspection.summary.nodes, 1);
    assert_eq!(inspection.summary.meshes, 1);
    assert_eq!(inspection.summary.primitives, 1);
    assert_eq!(inspection.summary.accessors, 2);
    assert_eq!(inspection.summary.buffer_views, 4);
    assert_eq!(inspection.summary.buffers, 1);
    assert_eq!(inspection.resolved_buffers.len(), 1);
    assert_eq!(inspection.resolved_buffers[0].declared_byte_length, 284);
    assert_eq!(inspection.resolved_buffers[0].actual_byte_length, 284);

    let model = decode_gltf_file(path).expect("SimpleSparseAccessor should decode");
    assert_eq!(model.primitives.len(), 1);
    let primitive = &model.primitives[0];
    assert_eq!(primitive.positions.len(), 14);
    assert_eq!(primitive.indices.len(), 36);
    assert_eq!(primitive.bounds.min, [0.0, 0.0, 0.0]);
    assert_eq!(primitive.bounds.max, [6.0, 4.0, 0.0]);
    assert_eq!(primitive.positions[8], [1.0, 2.0, 0.0]);
    assert_eq!(primitive.positions[10], [3.0, 3.0, 0.0]);
    assert_eq!(primitive.positions[12], [5.0, 4.0, 0.0]);
}

#[test]
fn mesh_primitive_modes_decode_without_implying_renderer_lowering() {
    let root = fixture_root();
    let path = root.join("upstream/Models/MeshPrimitiveModes/glTF/MeshPrimitiveModes.gltf");
    let inspection = inspect_gltf_file(&path).expect("MeshPrimitiveModes should inspect");

    assert_eq!(inspection.summary.meshes, 7);
    assert_eq!(inspection.summary.primitives, 7);
    assert_eq!(inspection.primitive_topologies.len(), 7);
    assert_eq!(
        inspection
            .primitive_topologies
            .iter()
            .map(|topology| topology.mode)
            .collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        inspection
            .primitive_topologies
            .iter()
            .map(|topology| (topology.mesh, topology.primitive))
            .collect::<Vec<_>>(),
        [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0)]
    );

    let model = decode_gltf_file(path).expect("all core primitive modes should decode");
    assert_eq!(model.primitives.len(), 7);
    assert_eq!(
        model
            .primitives
            .iter()
            .map(|primitive| primitive.mode)
            .collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        model
            .primitives
            .iter()
            .map(|primitive| primitive.indices.len())
            .collect::<Vec<_>>(),
        [7, 12, 7, 7, 18, 6, 8]
    );
    assert!(model
        .primitives
        .iter()
        .all(|primitive| primitive.positions.len() == 7));
    assert!(model.primitives.iter().all(|primitive| {
        primitive.bounds.min == [-0.866, -1.0, 0.0] && primitive.bounds.max == [0.866, 1.0, 0.0]
    }));
}

fn fixture_root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/khronos-gltf-sample-assets");
    assert!(
        root.is_dir(),
        "missing Khronos fixtures at {}; run prepare-khronos-gltf-corpus.ps1",
        root.display()
    );
    root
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
