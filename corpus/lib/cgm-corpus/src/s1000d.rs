//! Local-only S1000D CGM compatibility inventory.
//!
//! The scanner records hashes, source-relative identities, and bounded
//! importer outcomes. It never copies fixture payloads into its report and it
//! does not make the no-redistribution collection an ordinary test dependency.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{
    cgm_element_name, inspect_binary_cgm, inspect_binary_cgm_framing, lower_picture_primitives,
    parameter_bytes, summarize_diagnostics, CgmClipIndicator, CgmColor, CgmEdgeIntent, CgmError,
    CgmFillIntent, CgmMetafileDescriptor, CgmPrimitiveKind, CgmStrokeIntent, CgmVdcExtentOrigin,
    CgmVectorPrimitive, DecodeLimits,
};

pub const S1000D_SCAN_SCHEMA: &str = "tokimu-cgm-s1000d-compatibility-v6";
pub const S1000D_SCAN_AUTHORITY: &str =
    "local-no-redistribution-compatibility-evidence-not-cgm-conformance";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dCgmScanReport {
    pub schema: &'static str,
    pub authority: &'static str,
    pub source_root: &'static str,
    pub summary: S1000dCgmScanSummary,
    pub files: Vec<S1000dCgmFileRecord>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dCgmScanSummary {
    pub files: usize,
    pub unique_contents: usize,
    pub unique_decoded: usize,
    pub unique_fully_lowerable: usize,
    pub unique_with_lowering_boundaries: usize,
    pub unique_diagnostic_outline_candidates: usize,
    pub unique_diagnostic_outline_rejections: usize,
    pub diagnostic_outline_rejection_reasons: BTreeMap<String, usize>,
    pub unique_source_outcomes: BTreeMap<String, usize>,
    pub unique_vector_outcomes: BTreeMap<String, usize>,
    pub unique_presentation_outcomes: BTreeMap<String, usize>,
    pub issue_files: BTreeMap<String, usize>,
    pub decoded: usize,
    pub rejected: usize,
    pub files_with_lowerable_primitives: usize,
    pub files_fully_lowerable: usize,
    pub elements: usize,
    pub pictures: usize,
    pub primitives: usize,
    pub lowerable_primitives: usize,
    pub source_only_polymarkers: usize,
    pub lowering_failures: usize,
    pub attributes: usize,
    pub text_records: usize,
    pub cell_arrays: usize,
    pub pattern_tables: usize,
    pub color_tables: usize,
    pub deferred_diagnostics: usize,
    pub decode_failure_kinds: BTreeMap<String, usize>,
    pub lowering_failure_kinds: BTreeMap<String, usize>,
    pub numeric_profiles: BTreeMap<String, usize>,
    pub unique_primitive_kinds: BTreeMap<String, usize>,
    pub unique_element_kinds: BTreeMap<String, usize>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dCgmFileRecord {
    pub relative_path: String,
    pub issue: String,
    pub source_bytes: usize,
    pub sha256: String,
    pub content_group: String,
    pub numeric_profile: S1000dNumericProfile,
    pub decode_status: &'static str,
    pub outcomes: S1000dCgmOutcomes,
    pub counts: S1000dCgmFileCounts,
    pub primitive_kinds: BTreeMap<String, usize>,
    pub element_kinds: BTreeMap<String, usize>,
    pub real_vdc_extent_origins: BTreeMap<String, usize>,
    pub clip_indicator_states: BTreeMap<String, usize>,
    pub lowered_presentation_intents: BTreeMap<String, usize>,
    pub lowered_presentation_facts: BTreeMap<String, usize>,
    pub diagnostic_outline_candidate: S1000dDiagnosticOutlineCandidate,
    pub deferred_features: Vec<S1000dDeferredFeature>,
    pub failure: Option<S1000dFailure>,
    pub lowering_failures: Vec<S1000dFailure>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dCgmOutcomes {
    pub source: S1000dStageOutcome,
    pub vector: S1000dStageOutcome,
    pub presentation: S1000dStageOutcome,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dStageOutcome {
    pub status: &'static str,
    pub reason: &'static str,
}

impl Default for S1000dCgmOutcomes {
    fn default() -> Self {
        Self {
            source: S1000dStageOutcome {
                status: "unavailable",
                reason: "source-decode-not-complete",
            },
            vector: S1000dStageOutcome {
                status: "unavailable",
                reason: "source-decode-not-complete",
            },
            presentation: S1000dStageOutcome {
                status: "unavailable",
                reason: "source-decode-not-complete",
            },
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dNumericProfile {
    pub vdc_type: Vec<String>,
    pub integer_precision: Vec<String>,
    pub real_precision: Vec<String>,
    pub vdc_integer_precision: Vec<String>,
    pub vdc_real_precision: Vec<String>,
}

impl S1000dNumericProfile {
    fn signature(&self) -> String {
        format!(
            "vdc-type={};integer={};real={};vdc-integer={};vdc-real={}",
            joined_or_absent(&self.vdc_type),
            joined_or_absent(&self.integer_precision),
            joined_or_absent(&self.real_precision),
            joined_or_absent(&self.vdc_integer_precision),
            joined_or_absent(&self.vdc_real_precision)
        )
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dCgmFileCounts {
    pub elements: usize,
    pub pictures: usize,
    pub primitives: usize,
    pub lowerable_primitives: usize,
    pub source_only_polymarkers: usize,
    pub attributes: usize,
    pub text_records: usize,
    pub cell_arrays: usize,
    pub pattern_tables: usize,
    pub color_tables: usize,
    pub deferred_diagnostics: usize,
    pub metafile_defaults_replacements: usize,
    pub clip_rectangles: usize,
    pub lowered_contours: usize,
    pub lowered_points: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dDiagnosticOutlineCandidate {
    pub status: &'static str,
    pub reason: &'static str,
    pub retained_deferred_feature_kinds: usize,
    pub authority: &'static str,
}

impl Default for S1000dDiagnosticOutlineCandidate {
    fn default() -> Self {
        Self {
            status: "rejected",
            reason: "source-not-inspected",
            retained_deferred_feature_kinds: 0,
            authority: "ar-0034-corpus-private-structural-candidate-not-product-admission",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dDeferredFeature {
    pub feature: String,
    pub class: u8,
    pub id: u8,
    pub count: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct S1000dFailure {
    pub stage: &'static str,
    pub kind: String,
    pub source_offset: Option<usize>,
    pub message: String,
}

#[derive(Debug, thiserror::Error)]
pub enum S1000dCgmScanError {
    #[error("S1000D CGM root is unavailable: {0}")]
    RootUnavailable(PathBuf),
    #[error("failed to enumerate S1000D CGM root {path}: {source}")]
    Enumerate {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("failed to read S1000D CGM fixture {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("failed to create S1000D report directory {path}: {source}")]
    CreateReportDirectory {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("failed to serialize S1000D compatibility report: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("failed to write S1000D compatibility report {path}: {source}")]
    WriteReport {
        path: PathBuf,
        source: std::io::Error,
    },
}

pub fn scan_s1000d_cgm_root(
    root: impl AsRef<Path>,
    limits: DecodeLimits,
) -> Result<S1000dCgmScanReport, S1000dCgmScanError> {
    let root = root.as_ref();
    if !root.is_dir() {
        return Err(S1000dCgmScanError::RootUnavailable(root.to_path_buf()));
    }

    let mut source_paths = Vec::new();
    collect_cgm_paths(root, root, &mut source_paths)?;
    source_paths.sort_by(|left, right| left.0.cmp(&right.0));

    let mut files = Vec::with_capacity(source_paths.len());
    for (relative_path, source_path) in source_paths {
        let bytes = fs::read(&source_path).map_err(|source| S1000dCgmScanError::Read {
            path: source_path,
            source,
        })?;
        files.push(inspect_file(relative_path, &bytes, limits));
    }

    let summary = summarize(&files);
    Ok(S1000dCgmScanReport {
        schema: S1000D_SCAN_SCHEMA,
        authority: S1000D_SCAN_AUTHORITY,
        source_root: "explicit-local-no-redist-root",
        summary,
        files,
    })
}

pub fn write_s1000d_scan_report(
    report: &S1000dCgmScanReport,
    output: impl AsRef<Path>,
) -> Result<(), S1000dCgmScanError> {
    let output = output.as_ref();
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|source| S1000dCgmScanError::CreateReportDirectory {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let json = serde_json::to_string_pretty(report)?;
    fs::write(output, format!("{json}\n")).map_err(|source| S1000dCgmScanError::WriteReport {
        path: output.to_path_buf(),
        source,
    })
}

fn collect_cgm_paths(
    root: &Path,
    directory: &Path,
    output: &mut Vec<(String, PathBuf)>,
) -> Result<(), S1000dCgmScanError> {
    let entries = fs::read_dir(directory).map_err(|source| S1000dCgmScanError::Enumerate {
        path: directory.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| S1000dCgmScanError::Enumerate {
            path: directory.to_path_buf(),
            source,
        })?;
        let file_type = entry
            .file_type()
            .map_err(|source| S1000dCgmScanError::Enumerate {
                path: entry.path(),
                source,
            })?;
        let path = entry.path();
        if file_type.is_dir() {
            collect_cgm_paths(root, &path, output)?;
        } else if file_type.is_file() && has_cgm_extension(&path) {
            let relative = path
                .strip_prefix(root)
                .expect("discovered paths remain inside the supplied root");
            output.push((portable_relative_path(relative), path));
        }
    }
    Ok(())
}

fn has_cgm_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("cgm"))
}

fn portable_relative_path(path: &Path) -> String {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(value) => Some(value.to_string_lossy()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn inspect_file(relative_path: String, bytes: &[u8], limits: DecodeLimits) -> S1000dCgmFileRecord {
    let issue = relative_path.split('/').next().unwrap_or("root").to_owned();
    let sha256 = format!("{:x}", Sha256::digest(bytes));
    let content_group = format!("sha256:{sha256}");
    let mut record = S1000dCgmFileRecord {
        relative_path,
        issue,
        source_bytes: bytes.len(),
        sha256,
        content_group,
        numeric_profile: inspect_numeric_profile(bytes, limits),
        decode_status: "rejected",
        outcomes: S1000dCgmOutcomes::default(),
        counts: S1000dCgmFileCounts::default(),
        primitive_kinds: BTreeMap::new(),
        element_kinds: BTreeMap::new(),
        real_vdc_extent_origins: BTreeMap::new(),
        clip_indicator_states: BTreeMap::new(),
        lowered_presentation_intents: BTreeMap::new(),
        lowered_presentation_facts: BTreeMap::new(),
        diagnostic_outline_candidate: S1000dDiagnosticOutlineCandidate::default(),
        deferred_features: Vec::new(),
        failure: None,
        lowering_failures: Vec::new(),
    };

    let inspection = match inspect_binary_cgm(bytes, limits) {
        Ok(inspection) => inspection,
        Err(error) => {
            record.failure = Some(failure("decode", &error));
            return record;
        }
    };

    record.decode_status = "decoded";
    record.outcomes.source = S1000dStageOutcome {
        status: "complete",
        reason: "bounded-source-inspection-complete",
    };
    record.outcomes.presentation = S1000dStageOutcome {
        status: "diagnostic-only",
        reason: "no-admitted-s1000d-presentation-profile",
    };
    record.counts.elements = inspection.elements.len();
    record.counts.pictures = inspection.pictures.len();
    record.counts.deferred_diagnostics = inspection.diagnostics.len();
    record.counts.metafile_defaults_replacements = inspection.metafile_defaults_replacements.len();
    record.deferred_features = summarize_diagnostics(&inspection.diagnostics)
        .into_iter()
        .map(|feature| S1000dDeferredFeature {
            feature: feature.feature,
            class: feature.class,
            id: feature.id,
            count: feature.count,
        })
        .collect();
    for element in &inspection.elements {
        let key = format!(
            "{}:{}:{}",
            element.class,
            element.id,
            cgm_element_name(element.class, element.id)
        );
        *record.element_kinds.entry(key).or_default() += 1;
    }

    for picture in &inspection.pictures {
        record.counts.primitives += picture.primitives.len();
        record.counts.attributes += picture.attributes.len();
        record.counts.text_records += picture.text_records.len();
        record.counts.cell_arrays += picture.cell_arrays.len();
        record.counts.pattern_tables += picture.pattern_tables.len();
        record.counts.color_tables += picture.color_tables.len();
        record.counts.clip_rectangles += picture
            .primitives
            .iter()
            .filter(|primitive| primitive.controls.clip_rectangle.is_some())
            .count();
        if let Some(origin) = picture.descriptor.real_vdc_extent_origin {
            let key = match origin {
                CgmVdcExtentOrigin::ExplicitSource => "explicit-source",
                CgmVdcExtentOrigin::StandardDefault => "standard-default",
            };
            *record
                .real_vdc_extent_origins
                .entry(key.to_owned())
                .or_default() += 1;
        }
        let clip = match picture.controls.clip_indicator {
            Some(CgmClipIndicator::Off) => "explicit-off",
            Some(CgmClipIndicator::On) => "explicit-on",
            None => "raw-absent",
        };
        *record
            .clip_indicator_states
            .entry(clip.to_owned())
            .or_default() += 1;
        for primitive in &picture.primitives {
            *record
                .primitive_kinds
                .entry(primitive_kind_name(&primitive.kind).to_owned())
                .or_default() += 1;
        }

        record.counts.source_only_polymarkers += picture
            .primitives
            .iter()
            .filter(|primitive| matches!(primitive.kind, CgmPrimitiveKind::Polymarker { .. }))
            .count();
        match lower_picture_primitives(picture) {
            Ok(primitives) => {
                record.counts.lowerable_primitives += primitives.len();
                for primitive in &primitives {
                    record.counts.lowered_contours += primitive.path.contours.len();
                    record.counts.lowered_points += primitive
                        .path
                        .contours
                        .iter()
                        .map(|contour| contour.points.len())
                        .sum::<usize>();
                    record_lowered_presentation(&mut record, &inspection.metafile, primitive);
                }
            }
            Err(error) => record
                .lowering_failures
                .push(failure("vector-lowering", &error)),
        }
    }

    record.outcomes.vector = if record.lowering_failures.is_empty() {
        S1000dStageOutcome {
            status: "complete",
            reason: "all-picture-primitives-lowered",
        }
    } else {
        S1000dStageOutcome {
            status: "unavailable",
            reason: "picture-lowering-stopped-at-explicit-boundary",
        }
    };
    record.diagnostic_outline_candidate = classify_diagnostic_outline_candidate(&record);

    record
}

fn classify_diagnostic_outline_candidate(
    record: &S1000dCgmFileRecord,
) -> S1000dDiagnosticOutlineCandidate {
    let reason = if record.decode_status != "decoded" {
        "source-decode-not-complete"
    } else if record.counts.pictures != 1 {
        "requires-exactly-one-picture"
    } else if record.counts.metafile_defaults_replacements > 0 {
        "metafile-defaults-replacement-unexecuted"
    } else if !record.lowering_failures.is_empty()
        || record.counts.lowerable_primitives != record.counts.primitives
    {
        "primitive-lowering-not-complete"
    } else if record.counts.primitives == 0 {
        "no-lowerable-primitives"
    } else if record.counts.text_records > 0 {
        "source-text-requires-separate-reviewed-fallback"
    } else if record.counts.cell_arrays > 0
        || record.counts.pattern_tables > 0
        || record.counts.color_tables > 0
    {
        "source-raster-or-table-presentation-unexecuted"
    } else if record.counts.clip_rectangles > 0
        || record
            .clip_indicator_states
            .keys()
            .any(|state| state != "explicit-off")
    {
        "source-clipping-unexecuted-or-unresolved"
    } else if record.counts.primitives > 4_096 {
        "primitive-limit"
    } else if record.counts.lowered_contours > 4_096 {
        "contour-limit"
    } else if record.counts.lowered_points > 32_768 {
        "point-limit"
    } else if record.source_bytes > 1024 * 1024 {
        "source-byte-limit"
    } else if record
        .lowered_presentation_facts
        .get("line-color-resolution:resolved")
        .copied()
        .unwrap_or_default()
        != record.counts.primitives
    {
        "line-colour-unresolved-or-absent"
    } else if record
        .lowered_presentation_facts
        .get("line-width:explicit")
        .copied()
        .unwrap_or_default()
        != record.counts.primitives
    {
        "line-width-unresolved-or-absent"
    } else if record
        .lowered_presentation_facts
        .get("line-type:explicit")
        .copied()
        .unwrap_or_default()
        != record.counts.primitives
    {
        "line-type-unresolved-or-absent"
    } else {
        "bounded-structural-outline-candidate"
    };
    S1000dDiagnosticOutlineCandidate {
        status: if reason == "bounded-structural-outline-candidate" {
            "candidate"
        } else {
            "rejected"
        },
        reason,
        retained_deferred_feature_kinds: record.deferred_features.len(),
        authority: "ar-0034-corpus-private-structural-candidate-not-product-admission",
    }
}

fn record_lowered_presentation(
    record: &mut S1000dCgmFileRecord,
    metafile: &CgmMetafileDescriptor,
    primitive: &CgmVectorPrimitive,
) {
    let fill = match primitive.presentation.fill {
        CgmFillIntent::NotApplicable => "fill:not-applicable",
        CgmFillIntent::SourceSolid => "fill:source-solid",
        CgmFillIntent::SourceOther => "fill:source-other",
        CgmFillIntent::Unspecified => "fill:unspecified",
    };
    let edge = match primitive.presentation.edge {
        CgmEdgeIntent::NotApplicable => "edge:not-applicable",
        CgmEdgeIntent::SourceVisible => "edge:source-visible",
        CgmEdgeIntent::SourceHidden => "edge:source-hidden",
        CgmEdgeIntent::Unspecified => "edge:unspecified",
    };
    let stroke = match primitive.presentation.stroke {
        CgmStrokeIntent::NotApplicable => "stroke:not-applicable",
        CgmStrokeIntent::SourceDefined => "stroke:source-defined",
        CgmStrokeIntent::Unspecified => "stroke:unspecified",
    };
    for intent in [fill, edge, stroke] {
        *record
            .lowered_presentation_intents
            .entry(intent.to_owned())
            .or_default() += 1;
    }

    for fact in [
        color_fact("line-color", primitive.state.line_color.as_ref()),
        color_resolution_fact(
            "line-color-resolution",
            metafile,
            primitive.state.line_color.as_ref(),
            &primitive.state,
        ),
        color_fact("fill-color", primitive.state.fill_color.as_ref()),
        color_resolution_fact(
            "fill-color-resolution",
            metafile,
            primitive.state.fill_color.as_ref(),
            &primitive.state,
        ),
        color_fact("edge-color", primitive.state.edge_color.as_ref()),
        color_resolution_fact(
            "edge-color-resolution",
            metafile,
            primitive.state.edge_color.as_ref(),
            &primitive.state,
        ),
        presence_fact("line-type", primitive.state.line_type.is_some()),
        presence_fact("line-width", primitive.state.line_width.is_some()),
        presence_fact("interior-style", primitive.state.interior_style.is_some()),
        presence_fact("edge-visibility", primitive.state.edge_visible.is_some()),
    ] {
        *record.lowered_presentation_facts.entry(fact).or_default() += 1;
    }
}

fn color_resolution_fact(
    label: &str,
    metafile: &CgmMetafileDescriptor,
    color: Option<&CgmColor>,
    state: &crate::CgmPresentationState,
) -> String {
    let resolution = match color {
        Some(color) if state.normalize_explicit_color(metafile, color).is_some() => "resolved",
        Some(_) => "unresolved",
        None => "absent",
    };
    format!("{label}:{resolution}")
}

fn color_fact(label: &str, color: Option<&CgmColor>) -> String {
    let state = match color {
        Some(CgmColor::Indexed(_)) => "indexed",
        Some(CgmColor::Direct(_)) => "direct",
        None => "absent",
    };
    format!("{label}:{state}")
}

fn presence_fact(label: &str, present: bool) -> String {
    format!("{label}:{}", if present { "explicit" } else { "absent" })
}

fn inspect_numeric_profile(bytes: &[u8], limits: DecodeLimits) -> S1000dNumericProfile {
    let Ok(elements) = inspect_binary_cgm_framing(bytes, limits) else {
        return S1000dNumericProfile::default();
    };
    let mut profile = S1000dNumericProfile::default();
    for element in elements {
        let destination = match (element.class, element.id) {
            (1, 3) => &mut profile.vdc_type,
            (1, 4) => &mut profile.integer_precision,
            (1, 5) => &mut profile.real_precision,
            (3, 1) => &mut profile.vdc_integer_precision,
            (3, 2) => &mut profile.vdc_real_precision,
            _ => continue,
        };
        if let Ok(parameters) = parameter_bytes(bytes, &element) {
            destination.push(hex_bytes(&parameters));
        }
    }
    profile
}

fn hex_bytes(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(char::from(HEX[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    encoded
}

fn joined_or_absent(values: &[String]) -> String {
    if values.is_empty() {
        "absent".to_owned()
    } else {
        values.join("+")
    }
}

fn primitive_kind_name(kind: &CgmPrimitiveKind) -> &'static str {
    match kind {
        CgmPrimitiveKind::Polyline { .. } => "polyline",
        CgmPrimitiveKind::RealPolyline { .. } => "real-polyline",
        CgmPrimitiveKind::RealPolygon { .. } => "real-polygon",
        CgmPrimitiveKind::DisjointPolyline { .. } => "disjoint-polyline",
        CgmPrimitiveKind::Polymarker { .. } => "polymarker",
        CgmPrimitiveKind::Polygon { .. } => "polygon",
        CgmPrimitiveKind::PolygonSet { .. } => "polygon-set",
        CgmPrimitiveKind::PolyBezier { .. } => "polybezier",
        CgmPrimitiveKind::RealPolyBezier { .. } => "real-polybezier",
        CgmPrimitiveKind::Rectangle { .. } => "rectangle",
        CgmPrimitiveKind::RealRectangle { .. } => "real-rectangle",
        CgmPrimitiveKind::Circle { .. } => "circle",
        CgmPrimitiveKind::RealCircle { .. } => "real-circle",
        CgmPrimitiveKind::Ellipse { .. } => "ellipse",
        CgmPrimitiveKind::RealEllipse { .. } => "real-ellipse",
        CgmPrimitiveKind::CircularArc { .. } => "circular-arc",
        CgmPrimitiveKind::RealCircularArc { .. } => "real-circular-arc",
        CgmPrimitiveKind::CircularArcClose { .. } => "circular-arc-close",
        CgmPrimitiveKind::CircularArcThreePoint { .. } => "circular-arc-three-point",
        CgmPrimitiveKind::CircularArcThreePointClose { .. } => "circular-arc-three-point-close",
        CgmPrimitiveKind::EllipticalArc { .. } => "elliptical-arc",
        CgmPrimitiveKind::RealEllipticalArc { .. } => "real-elliptical-arc",
        CgmPrimitiveKind::EllipticalArcClose { .. } => "elliptical-arc-close",
    }
}

fn summarize(files: &[S1000dCgmFileRecord]) -> S1000dCgmScanSummary {
    let mut summary = S1000dCgmScanSummary {
        files: files.len(),
        unique_contents: files
            .iter()
            .map(|file| file.sha256.as_str())
            .collect::<BTreeSet<_>>()
            .len(),
        ..S1000dCgmScanSummary::default()
    };

    for file in files {
        *summary.issue_files.entry(file.issue.clone()).or_default() += 1;
        if file.decode_status == "decoded" {
            summary.decoded += 1;
            if file.counts.lowerable_primitives > 0 {
                summary.files_with_lowerable_primitives += 1;
                if file.lowering_failures.is_empty() {
                    summary.files_fully_lowerable += 1;
                }
            }
        } else {
            summary.rejected += 1;
        }
        if let Some(failure) = &file.failure {
            *summary
                .decode_failure_kinds
                .entry(failure.kind.clone())
                .or_default() += 1;
        }
        for failure in &file.lowering_failures {
            *summary
                .lowering_failure_kinds
                .entry(failure.kind.clone())
                .or_default() += 1;
        }
        *summary
            .numeric_profiles
            .entry(file.numeric_profile.signature())
            .or_default() += 1;
        summary.elements += file.counts.elements;
        summary.pictures += file.counts.pictures;
        summary.primitives += file.counts.primitives;
        summary.lowerable_primitives += file.counts.lowerable_primitives;
        summary.source_only_polymarkers += file.counts.source_only_polymarkers;
        summary.lowering_failures += file.lowering_failures.len();
        summary.attributes += file.counts.attributes;
        summary.text_records += file.counts.text_records;
        summary.cell_arrays += file.counts.cell_arrays;
        summary.pattern_tables += file.counts.pattern_tables;
        summary.color_tables += file.counts.color_tables;
        summary.deferred_diagnostics += file.counts.deferred_diagnostics;
    }

    let mut seen_contents = BTreeSet::new();
    for file in files {
        if !seen_contents.insert(file.sha256.as_str()) {
            continue;
        }
        if file.diagnostic_outline_candidate.status == "candidate" {
            summary.unique_diagnostic_outline_candidates += 1;
        } else {
            summary.unique_diagnostic_outline_rejections += 1;
            *summary
                .diagnostic_outline_rejection_reasons
                .entry(file.diagnostic_outline_candidate.reason.to_owned())
                .or_default() += 1;
        }
        if file.decode_status == "decoded" {
            summary.unique_decoded += 1;
        }
        if file.decode_status == "decoded" && file.lowering_failures.is_empty() {
            summary.unique_fully_lowerable += 1;
        }
        if !file.lowering_failures.is_empty() {
            summary.unique_with_lowering_boundaries += 1;
        }
        *summary
            .unique_source_outcomes
            .entry(file.outcomes.source.status.to_owned())
            .or_default() += 1;
        *summary
            .unique_vector_outcomes
            .entry(file.outcomes.vector.status.to_owned())
            .or_default() += 1;
        *summary
            .unique_presentation_outcomes
            .entry(file.outcomes.presentation.status.to_owned())
            .or_default() += 1;
        for (kind, count) in &file.primitive_kinds {
            *summary
                .unique_primitive_kinds
                .entry(kind.clone())
                .or_default() += count;
        }
        for (kind, count) in &file.element_kinds {
            *summary
                .unique_element_kinds
                .entry(kind.clone())
                .or_default() += count;
        }
    }

    summary
}

fn failure(stage: &'static str, error: &CgmError) -> S1000dFailure {
    let (kind, source_offset) = match error {
        CgmError::Read { .. } => ("read", None),
        CgmError::InputTooLarge { .. } => ("input-too-large", None),
        CgmError::Truncated { offset, .. } => ("truncated", Some(*offset)),
        CgmError::UnsupportedEncoding { .. } => ("unsupported-encoding", Some(0)),
        CgmError::ElementLimit { .. } => ("element-limit", None),
        CgmError::ParameterLimit { offset, .. } => ("parameter-limit", Some(*offset)),
        CgmError::PartitionLimit { offset, .. } => ("partition-limit", Some(*offset)),
        CgmError::InvalidString { offset, .. } => ("invalid-string", Some(*offset)),
        CgmError::InvalidLifecycle { offset, .. } => ("invalid-lifecycle", Some(*offset)),
        CgmError::UnsupportedVdcType { offset, .. } => ("unsupported-vdc-type", Some(*offset)),
        CgmError::UnsupportedIntegerPrecision { offset, .. } => {
            ("unsupported-integer-precision", Some(*offset))
        }
        CgmError::InvalidRealPrecision { offset, .. } => ("invalid-real-precision", Some(*offset)),
        CgmError::UnsupportedRealPrecision { offset, .. } => {
            ("unsupported-real-precision", Some(*offset))
        }
        CgmError::UnsupportedRealVdcCoordinates { offset, .. } => (
            "real-vdc-coordinate-interpretation-not-admitted",
            Some(*offset),
        ),
        CgmError::InvalidRealValue { offset, .. } => ("invalid-real-value", Some(*offset)),
        CgmError::UnsupportedColorPrecision { offset, .. } => {
            ("unsupported-color-precision", Some(*offset))
        }
        CgmError::InvalidVdcExtent { offset, .. } => ("invalid-vdc-extent", Some(*offset)),
        CgmError::InvalidPrimitive { offset, .. } => ("invalid-primitive", Some(*offset)),
        CgmError::MissingVdcExtent { .. } => ("missing-vdc-extent", None),
        CgmError::UnsupportedPrimitiveLowering { offset, kind } => (*kind, Some(*offset)),
        CgmError::MissingEndMetafile => ("missing-end-metafile", None),
        CgmError::TrailingData { .. } => ("trailing-data", None),
    };
    S1000dFailure {
        stage,
        kind: kind.to_owned(),
        source_offset,
        message: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, time::SystemTime};

    use super::*;

    #[test]
    fn unavailable_root_is_an_explicit_opt_in_condition() {
        let root = unique_test_root("missing");
        let error = scan_s1000d_cgm_root(&root, DecodeLimits::default())
            .expect_err("missing local fixture root must not look like an empty passing corpus");
        assert!(matches!(error, S1000dCgmScanError::RootUnavailable(path) if path == root));
    }

    #[test]
    fn deterministic_report_is_relative_and_duplicate_aware() {
        let root = unique_test_root("deterministic");
        let issue_a = root.join("IssueA");
        let issue_b = root.join("IssueB");
        fs::create_dir_all(&issue_a).unwrap();
        fs::create_dir_all(&issue_b).unwrap();
        let source = minimal_cgm();
        fs::write(issue_a.join("same.CGM"), &source).unwrap();
        fs::write(issue_b.join("same.cgm"), &source).unwrap();
        fs::write(issue_b.join("ignored.png"), b"not a CGM").unwrap();

        let first = scan_s1000d_cgm_root(&root, DecodeLimits::default()).unwrap();
        let second = scan_s1000d_cgm_root(&root, DecodeLimits::default()).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.summary.files, 2);
        assert_eq!(first.summary.unique_contents, 1);
        assert_eq!(first.summary.unique_diagnostic_outline_candidates, 0);
        assert_eq!(first.summary.unique_diagnostic_outline_rejections, 1);
        assert_eq!(
            first.summary.diagnostic_outline_rejection_reasons["primitive-lowering-not-complete"],
            1
        );
        assert_eq!(first.summary.decoded, 2);
        assert_eq!(first.summary.unique_source_outcomes["complete"], 1);
        assert_eq!(first.summary.unique_vector_outcomes["unavailable"], 1);
        assert_eq!(
            first.summary.unique_presentation_outcomes["diagnostic-only"],
            1
        );
        assert_eq!(first.summary.issue_files["IssueA"], 1);
        assert_eq!(first.summary.issue_files["IssueB"], 1);
        assert_eq!(first.files[0].relative_path, "IssueA/same.CGM");
        assert_eq!(first.files[1].relative_path, "IssueB/same.cgm");
        assert_eq!(first.files[0].content_group, first.files[1].content_group);
        assert_eq!(first.files[0].outcomes.source.status, "complete");
        assert_eq!(first.files[0].outcomes.vector.status, "unavailable");
        assert_eq!(
            first.files[0].diagnostic_outline_candidate.reason,
            "primitive-lowering-not-complete"
        );
        assert_eq!(
            first.files[0].outcomes.presentation.status,
            "diagnostic-only"
        );
        assert!(!serde_json::to_string(&first)
            .unwrap()
            .contains(root.to_string_lossy().as_ref()));

        fs::remove_dir_all(root).unwrap();
    }

    fn unique_test_root(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("tokimu-cgm-s1000d-{label}-{nonce}"))
    }

    fn minimal_cgm() -> Vec<u8> {
        let mut bytes = Vec::new();
        push_element(&mut bytes, 0, 1, &[4, b't', b'e', b's', b't']);
        push_element(&mut bytes, 0, 3, &[3, b'o', b'n', b'e']);
        push_element(&mut bytes, 0, 4, &[]);
        push_element(&mut bytes, 0, 5, &[]);
        push_element(&mut bytes, 0, 2, &[]);
        bytes
    }

    fn push_element(bytes: &mut Vec<u8>, class: u8, id: u8, parameters: &[u8]) {
        let word = (u16::from(class) << 12)
            | (u16::from(id) << 5)
            | u16::try_from(parameters.len()).unwrap();
        bytes.extend_from_slice(&word.to_be_bytes());
        bytes.extend_from_slice(parameters);
        if parameters.len() % 2 == 1 {
            bytes.push(0);
        }
    }
}
