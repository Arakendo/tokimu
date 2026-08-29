use std::path::PathBuf;

use gltf_corpus::decode_glb_file;
use vrml97_corpus::{
    decode_vrml97_file, profile::observe_vrml97_indexed_face_set_attributes, Vrml97DecodeLimits,
};

#[derive(Debug, Eq, PartialEq)]
struct VrmlColourPressure {
    source_points: usize,
    source_contours: usize,
    source_rgb_values: usize,
    binding: &'static str,
    alpha_provenance: &'static str,
    generic_lowering: &'static str,
}

#[derive(Debug, Eq, PartialEq)]
struct GlbColourPressure {
    decoded_positions: usize,
    decoded_rgba_values: usize,
    all_decoded_alpha_opaque: bool,
    binding: &'static str,
    alpha_provenance: &'static str,
    generic_lowering: &'static str,
}

#[test]
fn vrml_and_glb_retain_independent_vertex_colour_pressure_without_a_shared_type() {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let vrml_path = workspace.join(
        "third-party/fixtures/vrml97-corpus/derived-from-pinned-x3d/GeometricProperties/Color/multicolor_indexedfaceset_vertices.wrl",
    );
    let vrml_document = decode_vrml97_file(vrml_path, Vrml97DecodeLimits::default()).unwrap();
    let vrml = observe_vrml97_indexed_face_set_attributes(&vrml_document)
        .unwrap()
        .remove(0);
    let vrml_report = VrmlColourPressure {
        source_points: vrml.topology.points.len(),
        source_contours: vrml.topology.contours.len(),
        source_rgb_values: vrml.colors.len(),
        binding: "VRML97-default-colorPerVertex-without-colorIndex",
        alpha_provenance: "no-alpha-component-in-VRML97-Color-source",
        generic_lowering: "unavailable-current-Mesh-has-no-colour-stream",
    };

    let glb_path = workspace.join(
        "third-party/fixtures/khronos-gltf-sample-assets/upstream/Models/BoxVertexColors/glTF-Binary/BoxVertexColors.glb",
    );
    let glb = decode_glb_file(glb_path).unwrap();
    let primitive = &glb.primitives[0];
    let glb_report = GlbColourPressure {
        decoded_positions: primitive.positions.len(),
        decoded_rgba_values: primitive.colors_0.len(),
        all_decoded_alpha_opaque: primitive.colors_0.iter().all(|color| color[3] == 1.0),
        binding: "glTF-COLOR_0-aligned-to-decoded-primitive-positions",
        alpha_provenance: "decoded-RGBA-does-not-retain-VEC3-versus-VEC4-origin",
        generic_lowering: "unavailable-current-Mesh-has-no-colour-stream",
    };

    assert_eq!(
        vrml_report,
        VrmlColourPressure {
            source_points: 8,
            source_contours: 6,
            source_rgb_values: 8,
            binding: "VRML97-default-colorPerVertex-without-colorIndex",
            alpha_provenance: "no-alpha-component-in-VRML97-Color-source",
            generic_lowering: "unavailable-current-Mesh-has-no-colour-stream",
        }
    );
    assert_eq!(
        glb_report,
        GlbColourPressure {
            decoded_positions: 24,
            decoded_rgba_values: 24,
            all_decoded_alpha_opaque: true,
            binding: "glTF-COLOR_0-aligned-to-decoded-primitive-positions",
            alpha_provenance: "decoded-RGBA-does-not-retain-VEC3-versus-VEC4-origin",
            generic_lowering: "unavailable-current-Mesh-has-no-colour-stream",
        }
    );

    // The two importers establish common pressure, not a common record shape:
    // VRML still needs source-index expansion, while GLB is already aligned to
    // decoded positions. Neither observation authorizes a renderer contract.
    assert_ne!(vrml_report.source_points, glb_report.decoded_positions);
}
