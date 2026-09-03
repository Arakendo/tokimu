use std::path::{Path, PathBuf};

use fbx_corpus::{
    decode_binary_fbx_file, lower_static_geometry, resolve_animations, resolve_material_slots,
    resolve_materials, resolve_morphs, resolve_node_attributes, resolve_skeletons, resolve_skins,
    resolve_source_scene, resolve_transforms, FbxLimits, FbxNodeAttributeValue,
};
use gltf_corpus::{decode_glb_file, decode_gltf_file, DecodedCameraProjection};

/// Cross-importer evidence deliberately compares observations without
/// constructing a shared model type. Equal triangle counts do not erase the
/// providers' different position, polygon, attribute, transform, or identity
/// domains.
#[test]
fn cube_sources_expose_shared_pressure_without_proving_one_model_shape() {
    let root = repository_root();
    let gltf = decode_glb_file(root.join(
        "third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/Box/glTF-Binary/Box.glb",
    ))
    .expect("pinned Khronos Box GLB should decode");
    let fbx_document = decode_binary_fbx_file(
        root.join("third-party/fixtures/fbx-corpus/upstream/data/maya_cube_7500_binary.fbx"),
        FbxLimits::default(),
    )
    .expect("pinned Maya cube FBX should decode");
    let fbx_scene = resolve_source_scene(&fbx_document).expect("FBX source graph should resolve");
    let fbx_geometry =
        lower_static_geometry(&fbx_document, &fbx_scene).expect("FBX geometry should lower");
    let fbx_transforms =
        resolve_transforms(&fbx_document, &fbx_scene).expect("FBX transforms should resolve");

    assert_eq!(gltf.primitives.len(), 1);
    assert_eq!(fbx_geometry.meshes.len(), 1);
    let gltf_mesh = &gltf.primitives[0];
    let fbx_mesh = &fbx_geometry.meshes[0];

    // Both sources produce twelve finite triangles, establishing shared
    // indexed-triangle pressure without implying equivalent source topology.
    assert_eq!(gltf_mesh.indices.len() / 3, 12);
    assert_eq!(fbx_mesh.triangles.len(), 12);
    assert!(gltf_mesh
        .positions
        .iter()
        .flatten()
        .all(|value| value.is_finite()));
    assert!(fbx_mesh
        .control_points
        .iter()
        .flatten()
        .all(|value| value.is_finite()));

    // glTF has a render-oriented per-primitive vertex stream with duplicated
    // cube positions. FBX retains control points and polygon topology before
    // triangulation. A canonical `vertices` field would already choose sides.
    assert_eq!(gltf_mesh.positions.len(), 24);
    assert_eq!(fbx_mesh.control_points.len(), 8);
    assert_eq!(fbx_mesh.polygons.len(), 6);
    assert_eq!(gltf_mesh.normals.len(), 24);
    assert!(fbx_mesh.normal_layer.is_some());

    // Both importers establish hierarchy and finite local/world transforms,
    // but their source identities and transform vocabularies remain distinct.
    assert_eq!(gltf.scenes.len(), 1);
    assert_eq!(gltf.scenes[0].roots.len(), 1);
    assert_eq!(gltf.nodes.len(), 2);
    assert_eq!(fbx_scene.nodes.len(), 1);
    assert_eq!(fbx_transforms.nodes.len(), 1);
    assert!(gltf.nodes[0]
        .local_transform
        .iter()
        .all(|value| value.is_finite()));
    assert!(fbx_transforms.nodes[0]
        .world_matrix
        .iter()
        .all(|value| value.is_finite()));
    assert!(fbx_transforms.axes.up_axis.is_some());
    assert!(fbx_transforms.axes.unit_scale_factor.is_some());

    println!(
        "cross-importer model pressure: gltf=[nodes:{},primitives:{},positions:{},triangles:{}]; fbx=[nodes:{},meshes:{},control-points:{},polygons:{},triangles:{}]; shared=[finite-indexed-triangles,hierarchy,local-world-transform]; unresolved=[identity,vertex-domain,polygon-retention,attribute-binding,coordinate-convention,precision,material,animation]; authority=corpus-private-comparison-not-canonical-model-contract",
        gltf.nodes.len(),
        gltf.primitives.len(),
        gltf_mesh.positions.len(),
        gltf_mesh.indices.len() / 3,
        fbx_scene.nodes.len(),
        fbx_geometry.meshes.len(),
        fbx_mesh.control_points.len(),
        fbx_mesh.polygons.len(),
        fbx_mesh.triangles.len(),
    );
}

/// Skinning is compared as source evidence, not normalized into a shared
/// skeleton or deformation artifact. The fixtures establish common pressure
/// for geometry-to-joint influence relationships while retaining materially
/// different vertex, bind, weight, and evaluation domains.
#[test]
fn rigged_sources_expose_deformation_pressure_without_proving_one_skin_shape() {
    let root = repository_root();
    let gltf = decode_glb_file(root.join(
        "third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/RiggedSimple/glTF-Binary/RiggedSimple.glb",
    ))
    .expect("pinned Khronos RiggedSimple GLB should decode");
    let fbx_document = decode_binary_fbx_file(
        root.join(
            "third-party/fixtures/fbx-corpus/upstream/data/max_transformed_skin_7500_binary.fbx",
        ),
        FbxLimits::default(),
    )
    .expect("pinned transformed-skin FBX should decode");
    let fbx_scene = resolve_source_scene(&fbx_document).expect("FBX source graph should resolve");
    let fbx_geometry =
        lower_static_geometry(&fbx_document, &fbx_scene).expect("FBX geometry should lower");
    let fbx_skins =
        resolve_skins(&fbx_document, &fbx_scene, &fbx_geometry).expect("FBX skins should resolve");
    let fbx_skeletons =
        resolve_skeletons(&fbx_scene, &fbx_skins).expect("FBX skeletons should resolve");

    assert_eq!(gltf.skins.len(), 1);
    assert_eq!(gltf.primitives.len(), 1);
    let gltf_skin = &gltf.skins[0];
    let gltf_primitive = &gltf.primitives[0];
    assert_eq!(
        gltf_primitive.joints_0.len(),
        gltf_primitive.positions.len()
    );
    assert_eq!(
        gltf_primitive.weights_0.len(),
        gltf_primitive.positions.len()
    );
    assert_eq!(
        gltf_skin.inverse_bind_matrices.len(),
        gltf_skin.joints.len()
    );
    assert!(gltf_primitive
        .weights_0
        .iter()
        .flatten()
        .all(|weight| weight.is_finite() && *weight >= 0.0));
    assert!(gltf_skin
        .inverse_bind_matrices
        .iter()
        .flatten()
        .all(|component| component.is_finite()));

    assert!(!fbx_skins.skins.is_empty());
    assert!(!fbx_skins.clusters.is_empty());
    assert!(!fbx_skeletons.joints.is_empty());
    assert!(fbx_skins.clusters.iter().all(|cluster| {
        cluster.control_point_indices.len() == cluster.weights.len()
            && !cluster.control_point_indices.is_empty()
            && cluster
                .weights
                .iter()
                .all(|weight| weight.is_finite() && *weight >= 0.0)
            && cluster
                .transform
                .iter()
                .all(|component| component.is_finite())
            && cluster
                .transform_link
                .iter()
                .all(|component| component.is_finite())
    }));
    assert!(fbx_skeletons
        .joints
        .iter()
        .any(|joint| !joint.cluster_ids.is_empty()));

    // Both sources connect finite geometry weights to joint hierarchies, but
    // glTF stores fixed-width influences over a render-oriented vertex stream
    // and ordered inverse-bind matrices. FBX retains sparse clusters over
    // control points, two source matrices, and source link modes. Converting
    // either into the other would choose unreviewed canonical semantics.
    println!(
        "cross-importer deformation pressure: gltf=[skins:{},joints:{},vertex-influences:{},inverse-bind-matrices:{}]; fbx=[skins:{},clusters:{},joints:{},cluster-influences:{}]; shared=[finite-geometry-weights,joint-hierarchy,bind-source-evidence]; unresolved=[vertex-domain,joint-identity,influence-width,weight-normalization,link-mode,bind-derivation,evaluation-order,precision]; authority=corpus-private-comparison-not-canonical-skin-contract",
        gltf.skins.len(),
        gltf_skin.joints.len(),
        gltf_primitive.weights_0.len(),
        gltf_skin.inverse_bind_matrices.len(),
        fbx_skins.skins.len(),
        fbx_skins.clusters.len(),
        fbx_skeletons.joints.len(),
        fbx_skins
            .clusters
            .iter()
            .map(|cluster| cluster.weights.len())
            .sum::<usize>(),
    );
}

/// Morph records are retained in their provider-owned domains. This comparison
/// establishes pressure for base-geometry-to-target relationships without
/// interpreting FBX position values as deltas or defining shared weight and
/// evaluation behavior.
#[test]
fn morph_sources_expose_target_pressure_without_proving_one_morph_shape() {
    let root = repository_root();
    let gltf = decode_glb_file(root.join(
        "third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/MorphPrimitivesTest/glTF-Binary/MorphPrimitivesTest.glb",
    ))
    .expect("pinned Khronos MorphPrimitivesTest GLB should decode");
    let fbx_document = decode_binary_fbx_file(
        root.join(
            "third-party/fixtures/fbx-corpus/upstream/data/blender_331_static_blend_shape_7400_binary.fbx",
        ),
        FbxLimits::default(),
    )
    .expect("pinned static blend-shape FBX should decode");
    let fbx_scene = resolve_source_scene(&fbx_document).expect("FBX source graph should resolve");
    let fbx_geometry =
        lower_static_geometry(&fbx_document, &fbx_scene).expect("FBX geometry should lower");
    let fbx_morphs = resolve_morphs(&fbx_document, &fbx_scene, &fbx_geometry)
        .expect("FBX morphs should resolve");

    assert_eq!(gltf.primitives.len(), 2);
    assert!(gltf.primitives.iter().all(|primitive| {
        primitive.morph_targets.len() == 1
            && primitive.morph_default_weights.len() == 1
            && primitive.morph_targets[0].position_deltas.len() == primitive.positions.len()
            && primitive.morph_targets[0]
                .position_deltas
                .iter()
                .flatten()
                .all(|component| component.is_finite())
    }));

    assert!(!fbx_morphs.blend_shapes.is_empty());
    assert!(!fbx_morphs.channels.is_empty());
    assert!(!fbx_morphs.targets.is_empty());
    assert!(fbx_morphs.targets.iter().all(|target| {
        target.control_point_indices.len() == target.position_values.len()
            && !target.control_point_indices.is_empty()
            && target
                .position_values
                .iter()
                .flatten()
                .all(|component| component.is_finite())
    }));

    let gltf_target_values = gltf
        .primitives
        .iter()
        .flat_map(|primitive| &primitive.morph_targets)
        .map(|target| target.position_deltas.len())
        .sum::<usize>();
    let fbx_target_values = fbx_morphs
        .targets
        .iter()
        .map(|target| target.position_values.len())
        .sum::<usize>();
    println!(
        "cross-importer morph pressure: gltf=[primitives:{},targets:{},target-position-deltas:{},default-weights:{}]; fbx=[blend-shapes:{},channels:{},targets:{},indexed-position-values:{}]; shared=[base-geometry-to-position-target-relationship,finite-target-values]; unresolved=[vertex-domain,absolute-versus-delta,default-weight,channel-weight,evaluation,composition,precision]; authority=corpus-private-comparison-not-canonical-morph-contract",
        gltf.primitives.len(),
        gltf.primitives
            .iter()
            .map(|primitive| primitive.morph_targets.len())
            .sum::<usize>(),
        gltf_target_values,
        gltf.primitives
            .iter()
            .map(|primitive| primitive.morph_default_weights.len())
            .sum::<usize>(),
        fbx_morphs.blend_shapes.len(),
        fbx_morphs.channels.len(),
        fbx_morphs.targets.len(),
        fbx_target_values,
    );
}

/// Animation records are compared as ordered source keys only. This does not
/// group FBX scalar curves into Tokimu tracks or reinterpret either provider's
/// interpolation, timebase, target, or evaluation semantics.
#[test]
fn animated_sources_expose_keyed_change_pressure_without_proving_one_clip_shape() {
    let root = repository_root();
    let gltf = decode_glb_file(root.join(
        "third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/InterpolationTest/glTF-Binary/InterpolationTest.glb",
    ))
    .expect("pinned Khronos InterpolationTest GLB should decode");
    let fbx_document = decode_binary_fbx_file(
        root.join(
            "third-party/fixtures/fbx-corpus/upstream/data/blender440_shape_weight_anim_7400_binary.fbx",
        ),
        FbxLimits::default(),
    )
    .expect("pinned animated blend-shape FBX should decode");
    let fbx_scene = resolve_source_scene(&fbx_document).expect("FBX source graph should resolve");
    let fbx_animations =
        resolve_animations(&fbx_document, &fbx_scene).expect("FBX animations should resolve");

    assert_eq!(gltf.animations.len(), 9);
    let gltf_channel_count = gltf
        .animations
        .iter()
        .map(|animation| {
            animation.channels.len()
                + animation.rotation_channels.len()
                + animation.scale_channels.len()
        })
        .sum::<usize>();
    let gltf_key_count = gltf
        .animations
        .iter()
        .flat_map(|animation| {
            animation
                .channels
                .iter()
                .map(|channel| channel.times.len())
                .chain(
                    animation
                        .rotation_channels
                        .iter()
                        .map(|channel| channel.times.len()),
                )
                .chain(
                    animation
                        .scale_channels
                        .iter()
                        .map(|channel| channel.times.len()),
                )
        })
        .sum::<usize>();
    assert!(gltf.animations.iter().all(|animation| {
        animation
            .channels
            .iter()
            .all(|channel| finite_strict_f32_times(&channel.times))
            && animation
                .rotation_channels
                .iter()
                .all(|channel| finite_strict_f32_times(&channel.times))
            && animation
                .scale_channels
                .iter()
                .all(|channel| finite_strict_f32_times(&channel.times))
    }));

    assert!(!fbx_animations.stacks.is_empty());
    assert!(!fbx_animations.layers.is_empty());
    assert!(!fbx_animations.channels.is_empty());
    assert!(fbx_animations.channels.iter().all(|channel| {
        channel.key_times.len() == channel.key_values.len()
            && channel.key_times.windows(2).all(|pair| pair[0] < pair[1])
            && channel.key_values.iter().all(|value| value.is_finite())
    }));
    assert!(fbx_animations
        .channels
        .iter()
        .any(|channel| channel.key_attr_flags.is_some()));

    println!(
        "cross-importer animation pressure: gltf=[animations:{},typed-channels:{},keys:{},time-domain:f32-seconds,interpolation:typed]; fbx=[stacks:{},layers:{},scalar-channels:{},keys:{},time-domain:i64-ticks,interpolation:raw-flags]; shared=[ordered-time-keyed-target-change,finite-values]; unresolved=[clip-identity,channel-grouping,timebase,target-identity,property-meaning,interpolation,evaluation,blending,precision]; authority=corpus-private-comparison-not-canonical-animation-contract",
        gltf.animations.len(),
        gltf_channel_count,
        gltf_key_count,
        fbx_animations.stacks.len(),
        fbx_animations.layers.len(),
        fbx_animations.channels.len(),
        fbx_animations
            .channels
            .iter()
            .map(|channel| channel.key_times.len())
            .sum::<usize>(),
    );
}

/// Material records are compared as source relationships only. A typed glTF
/// metallic-roughness profile and FBX property/connection evidence do not
/// jointly define a Tokimu shading or texture-sampling contract.
#[test]
fn material_sources_expose_binding_pressure_without_proving_one_material_shape() {
    let root = repository_root();
    let gltf = decode_glb_file(root.join(
        "third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/BoxTextured/glTF-Binary/BoxTextured.glb",
    ))
    .expect("pinned Khronos BoxTextured GLB should decode");
    let fbx_document = decode_binary_fbx_file(
        root.join(
            "third-party/fixtures/fbx-corpus/upstream/data/max_gltf_material_7700_binary.fbx",
        ),
        FbxLimits::default(),
    )
    .expect("pinned material FBX should decode");
    let fbx_scene = resolve_source_scene(&fbx_document).expect("FBX source graph should resolve");
    let fbx_geometry =
        lower_static_geometry(&fbx_document, &fbx_scene).expect("FBX geometry should lower");
    let fbx_materials =
        resolve_materials(&fbx_document, &fbx_scene).expect("FBX materials should resolve");
    let fbx_slots =
        resolve_material_slots(&fbx_scene, &fbx_geometry).expect("FBX slots should resolve");

    assert_eq!(gltf.materials.len(), 1);
    assert_eq!(gltf.textures.len(), 1);
    assert_eq!(gltf.images.len(), 1);
    assert_eq!(gltf.primitives[0].material, Some(0));
    assert_eq!(gltf.materials[0].base_color_texture, Some(0));
    assert!(!gltf.images[0].encoded_bytes.is_empty());
    assert!(gltf.materials[0]
        .base_color_factor
        .iter()
        .all(|component| component.is_finite()));
    assert!(gltf.materials[0].metallic_factor.is_finite());
    assert!(gltf.materials[0].roughness_factor.is_finite());

    assert!(!fbx_materials.materials.is_empty());
    assert!(!fbx_materials.textures.is_empty());
    assert!(!fbx_materials.bindings.is_empty());
    assert!(!fbx_slots.is_empty());
    assert!(fbx_materials.materials.iter().all(|material| material
        .properties
        .iter()
        .all(|property| !property.name.is_empty())));
    assert!(fbx_materials.textures.iter().all(|texture| {
        texture
            .file_name
            .as_deref()
            .or(texture.relative_file_name.as_deref())
            .is_some_and(|path| !path.is_empty())
    }));
    assert!(fbx_slots.iter().all(|slot| {
        !slot.material_ids.is_empty()
            && fbx_geometry
                .meshes
                .iter()
                .find(|mesh| mesh.source_id == slot.geometry_id)
                .is_some_and(|mesh| slot.polygon_material_slots.len() == mesh.polygons.len())
    }));

    println!(
        "cross-importer material pressure: gltf=[materials:{},textures:{},samplers:{},images:{},typed-metallic-roughness:true,embedded-image-bytes:{}]; fbx=[materials:{},textures:{},bindings:{},slot-assignments:{},named-properties:{},external-paths:true]; shared=[geometry-to-material-binding,material-to-texture-relationship,source-image-reference]; unresolved=[shading-model,property-translation,color-space,sampler-meaning,image-resolution,uv-set-selection,slot-domain,alpha,double-sidedness]; authority=corpus-private-comparison-not-canonical-material-contract",
        gltf.materials.len(),
        gltf.textures.len(),
        gltf.samplers.len(),
        gltf.images.len(),
        gltf.images
            .iter()
            .map(|image| image.encoded_bytes.len())
            .sum::<usize>(),
        fbx_materials.materials.len(),
        fbx_materials.textures.len(),
        fbx_materials.bindings.len(),
        fbx_slots.len(),
        fbx_materials
            .materials
            .iter()
            .map(|material| material.properties.len())
            .sum::<usize>(),
    );
}

/// Camera records recur as source identity, node attachment, and projection
/// parameters. Their provider vocabularies remain deliberately distinct: this
/// comparison does not select an active camera or translate focal length into
/// a glTF field-of-view projection.
#[test]
fn camera_sources_expose_attachment_pressure_without_proving_one_camera_shape() {
    let root = repository_root();
    let gltf = decode_gltf_file(root.join(
        "third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/Cameras/glTF-Embedded/Cameras.gltf",
    ))
    .expect("pinned Khronos Cameras glTF should decode");
    let fbx_document = decode_binary_fbx_file(
        root.join(
            "third-party/fixtures/fbx-corpus/upstream/data/maya_camera_light_axes_y_up_7700_binary.fbx",
        ),
        FbxLimits::default(),
    )
    .expect("pinned Maya camera/light FBX should decode");
    let fbx_scene = resolve_source_scene(&fbx_document).expect("FBX source graph should resolve");
    let fbx_attributes = resolve_node_attributes(&fbx_document, &fbx_scene)
        .expect("FBX node attributes should resolve");

    assert_eq!(gltf.cameras.len(), 2);
    assert!(gltf.nodes.iter().any(|node| node.camera == Some(0)));
    assert!(gltf.nodes.iter().any(|node| node.camera == Some(1)));
    assert!(matches!(
        gltf.cameras[0].projection,
        DecodedCameraProjection::Perspective { .. }
    ));
    assert!(matches!(
        gltf.cameras[1].projection,
        DecodedCameraProjection::Orthographic { .. }
    ));

    let fbx_camera = fbx_attributes
        .attributes
        .iter()
        .find(|attribute| attribute.class == "Camera")
        .expect("selected FBX should retain one camera attribute");
    assert_eq!(fbx_camera.model_ids.len(), 1);
    assert!(fbx_scene
        .objects
        .iter()
        .any(|object| { object.kind == "Model" && object.source_id == fbx_camera.model_ids[0] }));
    for property_name in ["FocalLength", "NearPlane", "FarPlane"] {
        let property = fbx_camera
            .properties
            .iter()
            .find(|property| property.name == property_name)
            .unwrap_or_else(|| panic!("FBX camera should retain {property_name}"));
        assert!(property.values.iter().all(finite_node_attribute_value));
    }

    println!(
        "cross-importer camera pressure: gltf=[cameras:{},node-references:{},projection-vocabulary:perspective-or-orthographic]; fbx=[camera-attributes:1,model-references:{},source-properties:{}]; shared=[source-camera-identity,hierarchy-attachment,finite-projection-source-evidence]; unresolved=[active-selection,projection-translation,coordinate-convention,units,aperture,film-gate,view-construction,precision]; authority=corpus-private-comparison-not-canonical-camera-contract",
        gltf.cameras.len(),
        gltf.nodes.iter().filter(|node| node.camera.is_some()).count(),
        fbx_camera.model_ids.len(),
        fbx_camera.properties.len(),
    );
}

/// Light records recur as source identity, node attachment, color/intensity
/// facts, and type declarations. The ordinal and unit domains remain owned by
/// their importers; this comparison does not define illumination execution.
#[test]
fn light_sources_expose_attachment_pressure_without_proving_one_light_shape() {
    let root = repository_root();
    let gltf = decode_glb_file(root.join(
        "third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/DirectionalLight/glTF-Binary/DirectionalLight.glb",
    ))
    .expect("pinned Khronos DirectionalLight GLB should decode");
    let fbx_document = decode_binary_fbx_file(
        root.join(
            "third-party/fixtures/fbx-corpus/upstream/data/maya_camera_light_axes_y_up_7700_binary.fbx",
        ),
        FbxLimits::default(),
    )
    .expect("pinned Maya camera/light FBX should decode");
    let fbx_scene = resolve_source_scene(&fbx_document).expect("FBX source graph should resolve");
    let fbx_attributes = resolve_node_attributes(&fbx_document, &fbx_scene)
        .expect("FBX node attributes should resolve");

    assert_eq!(gltf.directional_lights.len(), 1);
    assert!(gltf
        .nodes
        .iter()
        .any(|node| node.directional_light == Some(0)));
    let gltf_light = &gltf.directional_lights[0];
    assert!(gltf_light.color.iter().all(|value| value.is_finite()));
    assert!(gltf_light.intensity.is_finite());

    let fbx_light = fbx_attributes
        .attributes
        .iter()
        .find(|attribute| attribute.class == "Light")
        .expect("selected FBX should retain one light attribute");
    assert_eq!(fbx_light.model_ids.len(), 1);
    assert!(fbx_scene
        .objects
        .iter()
        .any(|object| { object.kind == "Model" && object.source_id == fbx_light.model_ids[0] }));
    assert!(fbx_light
        .properties
        .iter()
        .any(|property| property.name == "LightType"));
    assert!(fbx_light
        .properties
        .iter()
        .flat_map(|property| &property.values)
        .all(finite_node_attribute_value));

    println!(
        "cross-importer light pressure: gltf=[directional-lights:{},node-references:{},typed-color:true,typed-intensity:true]; fbx=[light-attributes:1,model-references:{},source-properties:{},type-ordinal-retained:true]; shared=[source-light-identity,hierarchy-attachment,finite-light-parameter-evidence]; unresolved=[light-type-translation,color-space,intensity-units,direction-derivation,range,cone,shadow,evaluation,precision]; authority=corpus-private-comparison-not-canonical-light-contract",
        gltf.directional_lights.len(),
        gltf.nodes
            .iter()
            .filter(|node| node.directional_light.is_some())
            .count(),
        fbx_light.model_ids.len(),
        fbx_light.properties.len(),
    );
}

fn finite_node_attribute_value(value: &FbxNodeAttributeValue) -> bool {
    match value {
        FbxNodeAttributeValue::Number(value) => value.is_finite(),
        FbxNodeAttributeValue::Bool(_)
        | FbxNodeAttributeValue::Integer(_)
        | FbxNodeAttributeValue::Text(_) => true,
    }
}

fn finite_strict_f32_times(times: &[f32]) -> bool {
    times.iter().all(|time| time.is_finite()) && times.windows(2).all(|pair| pair[0] < pair[1])
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .canonicalize()
        .expect("workspace root")
}
