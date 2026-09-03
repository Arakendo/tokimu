use std::path::PathBuf;

use gltf_corpus::decode_gltf_file;
use material_texture_study::MaterialFactors;
use tokimu_render::{Color, ExperimentalOpaqueMaterialFactors, Material};

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/khronos-gltf-sample-assets/upstream/Models")
}

#[test]
fn simple_material_translates_only_bounded_factors() {
    let model =
        decode_gltf_file(fixture_root().join("SimpleMaterial/glTF-Embedded/SimpleMaterial.gltf"))
            .expect("pinned SimpleMaterial source should decode");
    let source = &model.materials[0];
    let factors = MaterialFactors::new(
        source.base_color_factor,
        source.metallic_factor,
        source.roughness_factor,
    )
    .expect("retained glTF factors should satisfy the corpus shadow");

    assert_eq!(factors.base_color_linear, [1.0, 0.766, 0.336, 1.0]);
    assert_eq!(factors.metallic, 0.5);
    assert_eq!(factors.perceptual_roughness, 0.1);
    assert_eq!(model.primitives[0].material, Some(0));

    let renderer_factors = ExperimentalOpaqueMaterialFactors::new(
        Color::rgba(
            factors.base_color_linear[0],
            factors.base_color_linear[1],
            factors.base_color_linear[2],
            factors.base_color_linear[3],
        ),
        factors.metallic,
        factors.perceptual_roughness,
    )
    .expect("bounded source values should enter the experimental renderer seam");
    let execution_material = Material::new("simple-material-experiment", Color::BLACK)
        .with_experimental_opaque_factors(renderer_factors);
    assert_eq!(
        execution_material.experimental_opaque_factors,
        Some(renderer_factors)
    );
}

#[test]
fn box_with_spaces_retains_future_data_map_pressure_without_evaluation() {
    let model = decode_gltf_file(fixture_root().join("Box With Spaces/glTF/Box With Spaces.gltf"))
        .expect("pinned Box With Spaces source should decode");
    let material = &model.materials[0];

    assert_eq!(material.base_color_texture, Some(1));
    assert_eq!(material.metallic_roughness_texture, Some(2));
    assert_eq!(material.normal_texture, Some(0));
    assert_eq!(model.textures.len(), 3);
    assert_eq!(model.images.len(), 3);
    assert_eq!(model.images[0].uri.as_deref(), Some("Normal%20Map.png"));
    assert_eq!(
        model.images[2].uri.as_deref(),
        Some("Roughness%20Metallic.png")
    );
}
