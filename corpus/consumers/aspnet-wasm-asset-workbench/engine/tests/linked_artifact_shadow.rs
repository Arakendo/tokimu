use std::{fs, path::PathBuf};

use fbx_corpus::{
    decode_binary_fbx, lower_static_geometry, resolve_source_scene, FbxBinaryDocument, FbxLimits,
    FbxStaticMesh,
};
use serde::{Deserialize, Serialize};

const SHADOW_SCHEMA: &str = "ar-0011-linked-artifact-shadow-v0";
const PREPARATION_POLICY: &str = "corpus-fan-triangulation-v1";
const SOURCE_RESOURCE: &str =
    "third-party/fixtures/fbx-corpus/upstream/data/maya_cube_7500_binary.fbx";

/// Corpus-private evidence only. These deliberately plain records test
/// identity separation and serialization; they are not candidate public asset
/// or graph contracts.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct SourceTopologyShadow {
    observation_label: String,
    source_resource: String,
    importer: String,
    source_mesh_id: i64,
    control_points: Vec<[f64; 3]>,
    polygons: Vec<Vec<u32>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct PreparedGeometryShadow {
    observation_label: String,
    build_attempt: u32,
    triangles: Vec<[u32; 3]>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct DerivationShadow {
    source_observation_label: String,
    prepared_observation_label: String,
    source_fingerprint: u64,
    policy: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct LinkedArtifactShadow {
    schema: String,
    source: SourceTopologyShadow,
    prepared: PreparedGeometryShadow,
    derivation: DerivationShadow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FailureStage {
    SourceDecode,
    SemanticInterpretation,
    Preparation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ShadowFailure {
    stage: FailureStage,
    reason: String,
}

#[test]
fn source_topology_and_prepared_geometry_remain_separate_rebuildable_observations() {
    let path = fixture_path();
    let bytes = fs::read(&path).expect("pinned FBX fixture should be readable");
    let document = decode_source(&bytes).expect("source decoding should succeed");
    let mesh = interpret_first_mesh(&document).expect("source mesh should interpret");
    let source = source_shadow(&mesh);

    let first_prepared = prepare_shadow(&source, 1).expect("first preparation should succeed");
    let second_prepared = prepare_shadow(&source, 2).expect("rebuild should succeed");

    assert_eq!(source.control_points.len(), 8);
    assert_eq!(source.polygons.len(), 6);
    assert_eq!(first_prepared.triangles.len(), 12);
    assert_eq!(first_prepared.triangles, mesh.triangles);
    assert_eq!(first_prepared.triangles, second_prepared.triangles);
    assert_eq!(
        first_prepared.observation_label,
        second_prepared.observation_label
    );
    assert_ne!(first_prepared.build_attempt, second_prepared.build_attempt);

    let source_fingerprint = fingerprint(&source);
    let envelope = LinkedArtifactShadow {
        schema: SHADOW_SCHEMA.into(),
        derivation: DerivationShadow {
            source_observation_label: source.observation_label.clone(),
            prepared_observation_label: second_prepared.observation_label.clone(),
            source_fingerprint,
            policy: PREPARATION_POLICY.into(),
        },
        source,
        prepared: second_prepared,
    };
    let encoded = serde_json::to_vec(&envelope).expect("shadow should serialize in memory");
    let reopened: LinkedArtifactShadow =
        serde_json::from_slice(&encoded).expect("shadow should reopen in memory");

    assert_eq!(reopened, envelope);
    assert_eq!(fingerprint(&reopened.source), source_fingerprint);
    assert_eq!(reopened.derivation.policy, PREPARATION_POLICY);
    assert_eq!(
        reopened.derivation.source_observation_label,
        "source:fbx:cube"
    );
    assert_eq!(
        reopened.derivation.prepared_observation_label,
        "prepared:triangles:cube"
    );

    println!(
        "linked-artifact shadow: schema={}; source=[label:{},control-points:{},polygons:{},fingerprint:{:016x}]; prepared=[label:{},triangles:{},build-attempt:{}]; derivation=[policy:{},source-label:{}]; inspection=[authored-polygons-and-derived-triangles-both-addressable]; authority=corpus-private-observation-not-public-artifact-graph-or-tasset-schema",
        reopened.schema,
        reopened.source.observation_label,
        reopened.source.control_points.len(),
        reopened.source.polygons.len(),
        source_fingerprint,
        reopened.prepared.observation_label,
        reopened.prepared.triangles.len(),
        reopened.prepared.build_attempt,
        reopened.derivation.policy,
        reopened.derivation.source_observation_label,
    );
}

#[test]
fn shadow_failures_retain_stage_attribution_without_fabricating_output() {
    let decode_failure = decode_source(b"not an FBX document")
        .expect_err("invalid source bytes should fail at decode");
    assert_eq!(decode_failure.stage, FailureStage::SourceDecode);

    let bytes = fs::read(fixture_path()).expect("pinned FBX fixture should be readable");
    let document = decode_source(&bytes).expect("source decoding should succeed");
    let interpretation_failure = interpret_mesh(&document, i64::MIN)
        .expect_err("a missing source mesh identity should fail interpretation");
    assert_eq!(
        interpretation_failure.stage,
        FailureStage::SemanticInterpretation
    );

    let mesh = interpret_first_mesh(&document).expect("source mesh should interpret");
    let mut source = source_shadow(&mesh);
    let source_fingerprint = fingerprint(&source);
    source.polygons[0][0] = u32::MAX;
    let preparation_failure =
        prepare_shadow(&source, 1).expect_err("invalid topology should fail preparation");
    assert_eq!(preparation_failure.stage, FailureStage::Preparation);
    assert!(preparation_failure
        .reason
        .contains("outside control-point domain"));

    // The valid source observation remains independently reconstructible after
    // the failed candidate preparation.
    let valid_source = source_shadow(&mesh);
    assert_eq!(fingerprint(&valid_source), source_fingerprint);
    assert_eq!(valid_source.polygons.len(), 6);

    println!(
        "linked-artifact diagnostic shadow: stages=[source-decode,semantic-interpretation,preparation]; failed-candidate-preserves-valid-source=true; fabricated-prepared-output=false; authority=corpus-private-stage-attribution-not-stable-diagnostic-contract"
    );
}

fn decode_source(bytes: &[u8]) -> Result<FbxBinaryDocument, ShadowFailure> {
    decode_binary_fbx(bytes, FbxLimits::default()).map_err(|error| ShadowFailure {
        stage: FailureStage::SourceDecode,
        reason: error.to_string(),
    })
}

fn interpret_first_mesh(document: &FbxBinaryDocument) -> Result<FbxStaticMesh, ShadowFailure> {
    let scene = resolve_source_scene(document).map_err(|error| ShadowFailure {
        stage: FailureStage::SemanticInterpretation,
        reason: error.to_string(),
    })?;
    let geometry = lower_static_geometry(document, &scene).map_err(|error| ShadowFailure {
        stage: FailureStage::SemanticInterpretation,
        reason: error.to_string(),
    })?;
    geometry.meshes.into_iter().next().ok_or(ShadowFailure {
        stage: FailureStage::SemanticInterpretation,
        reason: "source contains no mesh".into(),
    })
}

fn interpret_mesh(
    document: &FbxBinaryDocument,
    source_mesh_id: i64,
) -> Result<FbxStaticMesh, ShadowFailure> {
    let scene = resolve_source_scene(document).map_err(|error| ShadowFailure {
        stage: FailureStage::SemanticInterpretation,
        reason: error.to_string(),
    })?;
    let geometry = lower_static_geometry(document, &scene).map_err(|error| ShadowFailure {
        stage: FailureStage::SemanticInterpretation,
        reason: error.to_string(),
    })?;
    geometry
        .meshes
        .into_iter()
        .find(|mesh| mesh.source_id == source_mesh_id)
        .ok_or(ShadowFailure {
            stage: FailureStage::SemanticInterpretation,
            reason: format!("source mesh {source_mesh_id} is absent"),
        })
}

fn source_shadow(mesh: &FbxStaticMesh) -> SourceTopologyShadow {
    SourceTopologyShadow {
        observation_label: "source:fbx:cube".into(),
        source_resource: SOURCE_RESOURCE.into(),
        importer: "fbx-corpus".into(),
        source_mesh_id: mesh.source_id,
        control_points: mesh.control_points.clone(),
        polygons: mesh
            .polygons
            .iter()
            .map(|polygon| polygon.control_point_indices.clone())
            .collect(),
    }
}

fn prepare_shadow(
    source: &SourceTopologyShadow,
    build_attempt: u32,
) -> Result<PreparedGeometryShadow, ShadowFailure> {
    let point_count = u32::try_from(source.control_points.len()).map_err(|_| ShadowFailure {
        stage: FailureStage::Preparation,
        reason: "control-point domain exceeds u32".into(),
    })?;
    let mut triangles = Vec::new();
    for polygon in &source.polygons {
        if polygon.len() < 3 {
            return Err(ShadowFailure {
                stage: FailureStage::Preparation,
                reason: "polygon contains fewer than three points".into(),
            });
        }
        if polygon.iter().any(|index| *index >= point_count) {
            return Err(ShadowFailure {
                stage: FailureStage::Preparation,
                reason: "polygon index lies outside control-point domain".into(),
            });
        }
        let first = polygon[0];
        triangles.extend(
            polygon[1..]
                .windows(2)
                .map(|pair| [first, pair[0], pair[1]]),
        );
    }
    Ok(PreparedGeometryShadow {
        observation_label: "prepared:triangles:cube".into(),
        build_attempt,
        triangles,
    })
}

fn fingerprint<T: Serialize>(value: &T) -> u64 {
    serde_json::to_vec(value)
        .expect("shadow fingerprint input should serialize")
        .into_iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(SOURCE_RESOURCE)
}
