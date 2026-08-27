use std::{env, path::PathBuf, process::ExitCode};

use fbx_corpus::{
    decode_ascii_fbx_file, decode_binary_fbx_file, lower_static_geometry, resolve_animations,
    resolve_materials, resolve_morphs, resolve_skins, resolve_source_scene, resolve_transforms,
    transforms_json, FbxLimits, FbxRecordDocument,
};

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
             [--encoding ascii|binary] [--feature NAME] [--stage records|source|geometry|transforms|materials|animation|skinning|morph]"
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
            Ok(()) => {
                accepted += 1;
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

fn run_document(document: &impl FbxRecordDocument, stage: Stage) -> Result<(), String> {
    if stage == Stage::Records {
        return Ok(());
    }
    let scene = resolve_source_scene(document).map_err(|error| error.to_string())?;
    match stage {
        Stage::Records | Stage::Source => Ok(()),
        Stage::Geometry => lower_static_geometry(document, &scene)
            .map(|_| ())
            .map_err(|error| error.to_string()),
        Stage::Transforms => resolve_transforms(document, &scene)
            .and_then(|evidence| transforms_json(&evidence))
            .map(|artifact| println!("{artifact}"))
            .map_err(|error| error.to_string()),
        Stage::Materials => resolve_materials(document, &scene)
            .map(|_| ())
            .map_err(|error| error.to_string()),
        Stage::Animation => resolve_animations(document, &scene)
            .map(|_| ())
            .map_err(|error| error.to_string()),
        Stage::Skinning => {
            let geometry =
                lower_static_geometry(document, &scene).map_err(|error| error.to_string())?;
            resolve_skins(document, &scene, &geometry)
                .map(|_| ())
                .map_err(|error| error.to_string())
        }
        Stage::Morph => Err("morph evidence currently accepts binary documents only".to_owned()),
    }
}

fn run_binary_document(
    document: &fbx_corpus::FbxBinaryDocument,
    stage: Stage,
) -> Result<(), String> {
    if stage != Stage::Morph {
        return run_document(document, stage);
    }
    let scene = resolve_source_scene(document).map_err(|error| error.to_string())?;
    let geometry = lower_static_geometry(document, &scene).map_err(|error| error.to_string())?;
    resolve_morphs(document, &scene, &geometry)
        .map(|_| ())
        .map_err(|error| error.to_string())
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
}
