use std::{
    env,
    path::{Path, PathBuf},
    process::ExitCode,
};

use fbx_corpus::{
    decode_ascii_fbx_file, decode_binary_fbx_file, lower_static_geometry, resolve_animations,
    resolve_materials, resolve_morphs, resolve_skins, resolve_source_scene, resolve_transforms,
    source_records_json, FbxLimits, FbxRecordDocument,
};
use serde::Serialize;

const ARTIFACT_SCHEMA: &str = "fbx-selection-stage-artifact-v1";
const ARTIFACT_ALGORITHM: &str = "selected-source-stage-observation-v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Stage {
    Records,
    Source,
    Geometry,
    Transforms,
    Materials,
    Animation,
    Skinning,
    Morph,
}

impl Stage {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "records" => Ok(Self::Records),
            "source" => Ok(Self::Source),
            "geometry" => Ok(Self::Geometry),
            "transforms" => Ok(Self::Transforms),
            "materials" => Ok(Self::Materials),
            "animation" => Ok(Self::Animation),
            "skinning" => Ok(Self::Skinning),
            "morph" => Ok(Self::Morph),
            _ => Err(format!("unsupported stage `{value}`")),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Records => "records",
            Self::Source => "source",
            Self::Geometry => "geometry",
            Self::Transforms => "transforms",
            Self::Materials => "materials",
            Self::Animation => "animation",
            Self::Skinning => "skinning",
            Self::Morph => "morph",
        }
    }
}

#[derive(Default)]
struct Filters {
    case: Option<String>,
    exporter: Option<String>,
    version: Option<u32>,
    encoding: Option<String>,
    feature: Option<String>,
    stage: Option<Stage>,
    artifact_root: Option<PathBuf>,
}

#[derive(Debug, Eq, PartialEq)]
struct SelectedCase {
    id: String,
    source: String,
    exporter: String,
    encoding: String,
    version: u32,
    capabilities: Vec<String>,
    expected: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StageArtifact<'a> {
    schema: &'static str,
    algorithm: &'static str,
    case_id: &'a str,
    stage: &'static str,
    expected: &'a str,
    outcome: &'static str,
    authority: &'static str,
    observation: serde_json::Value,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("FBX selection run failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    if arguments
        .iter()
        .any(|argument| argument == "--help" || argument == "-h")
    {
        println!(
            "usage: selection_runner [--case ID] [--exporter NAME] [--version NUMBER] \
             [--encoding ascii|binary] [--feature NAME] [--stage records|source|geometry|transforms|materials|animation|skinning|morph] \
             [--artifact-root PATH]"
        );
        return Ok(());
    }
    let filters = parse_args(arguments.into_iter())?;
    let stage = filters.stage.unwrap_or(Stage::Records);
    let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join("third-party/fixtures/fbx-corpus");
    let manifest_path = fixture_root.join("selected/selection-v1.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    let cases = parse_cases(&manifest)?;
    let selected = cases
        .iter()
        .filter(|case| matches_filters(case, &filters))
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err("filters selected no manifest cases".to_owned());
    }

    let mut accepted = 0_usize;
    let mut rejected = 0_usize;
    for case in &selected {
        let path = fixture_root.join("upstream").join(&case.source);
        let result = match case.encoding.as_str() {
            "ascii" => decode_ascii_fbx_file(&path, FbxLimits::default())
                .map_err(|error| error.to_string())
                .and_then(|document| run_document(&document, stage)),
            "binary" => decode_binary_fbx_file(&path, FbxLimits::default())
                .map_err(|error| error.to_string())
                .and_then(|document| run_binary_document(&document, stage)),
            encoding => Err(format!("unsupported manifest encoding `{encoding}`")),
        };
        match result {
            Ok(observation) => {
                accepted += 1;
                if let Some(root) = &filters.artifact_root {
                    let artifact_path = write_artifact(root, case, stage, observation)?;
                    println!("artifact={}", artifact_path.display());
                }
                println!(
                    "case={} stage={} outcome=accepted expected={}",
                    case.id,
                    stage.label(),
                    case.expected
                );
            }
            Err(error) => {
                rejected += 1;
                println!(
                    "case={} stage={} outcome=rejected expected={} diagnostic={error}",
                    case.id,
                    stage.label(),
                    case.expected
                );
            }
        }
    }
    println!(
        "FBX selection run complete: selected={}; accepted={accepted}; rejected={rejected}; stage={}; authority=diagnostic-stage-observation-not-compatibility-score",
        selected.len(),
        stage.label()
    );
    Ok(())
}

fn run_document(
    document: &impl FbxRecordDocument,
    stage: Stage,
) -> Result<serde_json::Value, String> {
    if stage == Stage::Records {
        let json = source_records_json(document).map_err(|error| error.to_string())?;
        return serde_json::from_str(&json).map_err(|error| error.to_string());
    }
    let scene = resolve_source_scene(document).map_err(|error| error.to_string())?;
    match stage {
        Stage::Records => unreachable!("records returned before source resolution"),
        Stage::Source => serde_json::to_value(scene).map_err(|error| error.to_string()),
        Stage::Geometry => lower_static_geometry(document, &scene)
            .and_then(|evidence| Ok(serde_json::to_value(evidence)?))
            .map_err(|error| error.to_string()),
        Stage::Transforms => resolve_transforms(document, &scene)
            .and_then(|evidence| Ok(serde_json::to_value(evidence)?))
            .map_err(|error| error.to_string()),
        Stage::Materials => resolve_materials(document, &scene)
            .and_then(|evidence| Ok(serde_json::to_value(evidence)?))
            .map_err(|error| error.to_string()),
        Stage::Animation => resolve_animations(document, &scene)
            .and_then(|evidence| Ok(serde_json::to_value(evidence)?))
            .map_err(|error| error.to_string()),
        Stage::Skinning => {
            let geometry =
                lower_static_geometry(document, &scene).map_err(|error| error.to_string())?;
            resolve_skins(document, &scene, &geometry)
                .and_then(|evidence| Ok(serde_json::to_value(evidence)?))
                .map_err(|error| error.to_string())
        }
        Stage::Morph => Err("morph evidence currently accepts binary documents only".to_owned()),
    }
}

fn run_binary_document(
    document: &fbx_corpus::FbxBinaryDocument,
    stage: Stage,
) -> Result<serde_json::Value, String> {
    if stage != Stage::Morph {
        return run_document(document, stage);
    }
    let scene = resolve_source_scene(document).map_err(|error| error.to_string())?;
    let geometry = lower_static_geometry(document, &scene).map_err(|error| error.to_string())?;
    resolve_morphs(document, &scene, &geometry)
        .and_then(|evidence| Ok(serde_json::to_value(evidence)?))
        .map_err(|error| error.to_string())
}

fn write_artifact(
    root: &Path,
    case: &SelectedCase,
    stage: Stage,
    observation: serde_json::Value,
) -> Result<PathBuf, String> {
    validate_case_id(&case.id)?;
    let directory = root.join(&case.id);
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    let path = directory.join(format!("{}.json", stage.label()));
    let artifact = StageArtifact {
        schema: ARTIFACT_SCHEMA,
        algorithm: ARTIFACT_ALGORITHM,
        case_id: &case.id,
        stage: stage.label(),
        expected: &case.expected,
        outcome: "accepted",
        authority: "provider-local-structural-evidence-not-compatibility-or-engine-contract",
        observation,
    };
    let mut bytes = serde_json::to_vec_pretty(&artifact).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    std::fs::write(&path, bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path)
}

fn validate_case_id(case_id: &str) -> Result<(), String> {
    if case_id.is_empty()
        || !case_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(format!("unsafe manifest case ID `{case_id}`"));
    }
    Ok(())
}

fn parse_args(arguments: impl Iterator<Item = String>) -> Result<Filters, String> {
    let mut filters = Filters::default();
    let mut arguments = arguments.peekable();
    while let Some(argument) = arguments.next() {
        let value = arguments
            .next()
            .ok_or_else(|| format!("missing value after `{argument}`"))?;
        match argument.as_str() {
            "--case" => filters.case = Some(value),
            "--exporter" => filters.exporter = Some(value),
            "--version" => {
                filters.version = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid FBX version `{value}`"))?,
                );
            }
            "--encoding" => filters.encoding = Some(value),
            "--feature" => filters.feature = Some(value),
            "--stage" => filters.stage = Some(Stage::parse(&value)?),
            "--artifact-root" => filters.artifact_root = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown argument `{argument}`")),
        }
    }
    Ok(filters)
}

fn matches_filters(case: &SelectedCase, filters: &Filters) -> bool {
    filters.case.as_ref().is_none_or(|value| case.id == *value)
        && filters
            .exporter
            .as_ref()
            .is_none_or(|value| case.exporter == *value)
        && filters.version.is_none_or(|value| case.version == value)
        && filters
            .encoding
            .as_ref()
            .is_none_or(|value| case.encoding == *value)
        && filters
            .feature
            .as_ref()
            .is_none_or(|value| case.capabilities.contains(value))
}

fn parse_cases(manifest: &str) -> Result<Vec<SelectedCase>, String> {
    manifest
        .split("[[case]]")
        .skip(1)
        .map(|block| {
            Ok(SelectedCase {
                id: required_quoted(block, "id")?,
                source: required_quoted(block, "source")?,
                exporter: required_quoted(block, "exporter")?,
                encoding: required_quoted(block, "encoding")?,
                version: required_value(block, "fbx_version")?
                    .parse()
                    .map_err(|_| "invalid `fbx_version`".to_owned())?,
                capabilities: quoted_list(block, "capability")?,
                expected: required_quoted(block, "expected")?,
            })
        })
        .collect()
}

fn required_quoted(block: &str, key: &str) -> Result<String, String> {
    let value = required_value(block, key)?;
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .map(str::to_owned)
        .ok_or_else(|| format!("`{key}` is not a quoted string"))
}

fn required_value<'a>(block: &'a str, key: &str) -> Result<&'a str, String> {
    block
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix(&format!("{key} = ")))
        .ok_or_else(|| format!("case is missing `{key}`"))
}

fn quoted_list(block: &str, key: &str) -> Result<Vec<String>, String> {
    let value = required_value(block, key)?;
    if !(value.starts_with('[') && value.ends_with(']')) {
        return Err(format!("`{key}` is not a list"));
    }
    Ok(value
        .split('"')
        .enumerate()
        .filter(|(index, _)| index % 2 == 1)
        .map(|(_, value)| value.to_owned())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_filters_manifest_cases() {
        let manifest = r#"
[[case]]
id = "camera"
source = "data/camera.fbx"
exporter = "maya"
encoding = "binary"
fbx_version = 7700
capability = ["binary", "camera-source"]
expected = "valid-source"
"#;
        let cases = parse_cases(manifest).unwrap();
        assert_eq!(cases.len(), 1);
        assert!(matches_filters(
            &cases[0],
            &Filters {
                exporter: Some("maya".to_owned()),
                version: Some(7700),
                encoding: Some("binary".to_owned()),
                feature: Some("camera-source".to_owned()),
                stage: Some(Stage::Source),
                ..Filters::default()
            }
        ));
        assert!(!matches_filters(
            &cases[0],
            &Filters {
                case: Some("other".to_owned()),
                ..Filters::default()
            }
        ));
    }

    #[test]
    fn parses_artifact_root_and_rejects_unsafe_case_ids() {
        let filters = parse_args(
            ["--artifact-root", "target/fbx-artifacts"]
                .into_iter()
                .map(str::to_owned),
        )
        .unwrap();
        assert_eq!(
            filters.artifact_root,
            Some(PathBuf::from("target/fbx-artifacts"))
        );
        assert!(validate_case_id("maya-cube-7500-binary").is_ok());
        assert!(validate_case_id("../outside").is_err());
        assert!(validate_case_id("").is_err());
    }

    #[test]
    fn writes_a_case_scoped_stage_artifact_envelope() {
        let root = std::env::temp_dir().join(format!(
            "tokimu-fbx-selection-runner-{}",
            std::process::id()
        ));
        let case = SelectedCase {
            id: "maya-cube-7500-binary".to_owned(),
            source: "data/maya_cube_7500_binary.fbx".to_owned(),
            exporter: "maya".to_owned(),
            encoding: "binary".to_owned(),
            version: 7500,
            capabilities: vec!["static-mesh".to_owned()],
            expected: "valid-source".to_owned(),
        };
        let path = write_artifact(
            &root,
            &case,
            Stage::Geometry,
            serde_json::json!({ "meshCount": 1 }),
        )
        .unwrap();
        let artifact: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();

        assert_eq!(artifact["schema"], ARTIFACT_SCHEMA);
        assert_eq!(artifact["algorithm"], ARTIFACT_ALGORITHM);
        assert_eq!(artifact["caseId"], case.id);
        assert_eq!(artifact["stage"], "geometry");
        assert_eq!(artifact["outcome"], "accepted");
        assert_eq!(artifact["observation"]["meshCount"], 1);

        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(root.join(&case.id)).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
