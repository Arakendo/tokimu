use std::{env, fs, path::PathBuf, process::ExitCode, time::Instant};

use cgm_corpus::{
    inspect_binary_cgm, lower_picture_primitives, CgmClipIndicator, CgmColor, CgmPrimitiveKind,
    CgmPrimitiveTopology, CgmStrokeIntent, DecodeLimits,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use ui_tools::{
    tessellate_stroke_with_style, VectorStrokeCap, VectorStrokeJoin, VectorStrokeStyle,
};

const DEFAULT_OUTPUT: &str = "target/cgm-corpus/s1000d/diagnostic-stroke.json";
const INTEGER_PROFILE: &str = "s1000d-integer-open-polyline-diagnostic-stroke-v1";
const REAL_PROFILE: &str = "s1000d-real-mixed-path-diagnostic-outline-pressure-v1";
const REAL_0380_PROFILE: &str = "s1000d-real-mixed-path-diagnostic-outline-0380-v1";
const STRUCTURAL_CANDIDATE_PROFILE: &str = "ar-0034-structural-diagnostic-outline-candidate-v1";
const INSPECTION_HALF_WIDTH: f32 = 0.001;
const INTEGER_PROFILE_LIMITS: DiagnosticStrokeCeilings = DiagnosticStrokeCeilings {
    source_bytes: 1024 * 1024,
    elements: 4_096,
    primitives: 2_100,
    contours: 4_096,
    points: 16_384,
    diagnostic_stroke_vertices: 250_000,
    diagnostic_stroke_triangles: 100_000,
    estimated_mesh_bytes: 3 * 1024 * 1024,
    source_ranges: 4_096,
    grouped_meshes: 1,
    grouped_commands: 1,
    diagnostics: 256,
    warnings: 16,
};
const REAL_PROFILE_LIMITS: DiagnosticStrokeCeilings = DiagnosticStrokeCeilings {
    points: 32_768,
    diagnostic_stroke_vertices: 524_288,
    estimated_mesh_bytes: 4 * 1024 * 1024,
    ..INTEGER_PROFILE_LIMITS
};
const REAL_0380_PROFILE_LIMITS: DiagnosticStrokeCeilings = DiagnosticStrokeCeilings {
    primitives: 2_200,
    points: 32_768,
    diagnostic_stroke_vertices: 524_288,
    diagnostic_stroke_triangles: 125_000,
    estimated_mesh_bytes: 4 * 1024 * 1024,
    ..INTEGER_PROFILE_LIMITS
};
const STRUCTURAL_CANDIDATE_PROFILE_LIMITS: DiagnosticStrokeCeilings = DiagnosticStrokeCeilings {
    primitives: 4_096,
    points: 32_768,
    diagnostic_stroke_vertices: 524_288,
    diagnostic_stroke_triangles: 125_000,
    estimated_mesh_bytes: 4 * 1024 * 1024,
    ..INTEGER_PROFILE_LIMITS
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("s1000d-cgm-diagnostic-stroke failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arguments = arguments(env::args_os().skip(1))?;
    let profile_limits = match arguments.profile {
        INTEGER_PROFILE => INTEGER_PROFILE_LIMITS,
        REAL_PROFILE => REAL_PROFILE_LIMITS,
        REAL_0380_PROFILE => REAL_0380_PROFILE_LIMITS,
        STRUCTURAL_CANDIDATE_PROFILE => STRUCTURAL_CANDIDATE_PROFILE_LIMITS,
        _ => unreachable!("validated profile argument"),
    };
    if arguments.file.is_absolute()
        || arguments
            .file
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err("--file must be a source-root-relative path without '..'".into());
    }
    let source_path = arguments.root.join(&arguments.file);
    let source = fs::read(&source_path)?;
    require_within("source bytes", source.len(), profile_limits.source_bytes)?;
    let inspect_started = Instant::now();
    let inspection = inspect_binary_cgm(
        &source,
        DecodeLimits {
            max_input_bytes: profile_limits.source_bytes,
            max_elements: profile_limits.elements,
            max_parameter_bytes: profile_limits.source_bytes,
            max_partitions_per_element: 256,
        },
    )?;
    let inspect_microseconds = inspect_started.elapsed().as_micros();
    require_within(
        "decoded elements",
        inspection.elements.len(),
        profile_limits.elements,
    )?;
    require_within(
        "source diagnostics",
        inspection.diagnostics.len(),
        profile_limits.diagnostics,
    )?;
    if !inspection.metafile_defaults_replacements.is_empty() {
        return Err("profile requires no unexecuted metafile defaults replacement".into());
    }
    let [picture] = inspection.pictures.as_slice() else {
        return Err("profile requires exactly one CGM picture".into());
    };
    validate_source_profile(arguments.profile, picture)?;
    require_within(
        "source primitives",
        picture.primitives.len(),
        profile_limits.primitives,
    )?;
    let lowering_started = Instant::now();
    let vectors = lower_picture_primitives(picture)?;
    let lowering_microseconds = lowering_started.elapsed().as_micros();
    if vectors.len() != picture.primitives.len()
        || !vectors.iter().all(|primitive| {
            let topology_is_admitted = match (arguments.profile, primitive.topology) {
                (INTEGER_PROFILE, CgmPrimitiveTopology::Open) => {
                    primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
                }
                (REAL_PROFILE, CgmPrimitiveTopology::Open) => {
                    primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
                }
                (REAL_PROFILE, CgmPrimitiveTopology::Closed) => true,
                (REAL_0380_PROFILE, CgmPrimitiveTopology::Open) => {
                    primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
                }
                (REAL_0380_PROFILE, CgmPrimitiveTopology::Closed) => true,
                (STRUCTURAL_CANDIDATE_PROFILE, CgmPrimitiveTopology::Open) => {
                    primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
                }
                (STRUCTURAL_CANDIDATE_PROFILE, CgmPrimitiveTopology::Closed) => true,
                _ => false,
            };
            topology_is_admitted
                && primitive.path.is_finite()
                && primitive.controls.clip_rectangle.is_none()
                && primitive.controls.clip_indicator != Some(CgmClipIndicator::On)
        })
    {
        return Err(
            "profile requires finite unclipped open paths with source stroke intent".into(),
        );
    }
    let resolved_line_colors = vectors
        .iter()
        .filter(|primitive| {
            primitive
                .state
                .line_color
                .as_ref()
                .and_then(|color| {
                    primitive
                        .state
                        .normalize_explicit_color(&inspection.metafile, color)
                })
                .is_some()
        })
        .count();
    let expected_color_kind = |color: &CgmColor| match arguments.profile {
        INTEGER_PROFILE => matches!(color, CgmColor::Direct(_)),
        REAL_PROFILE => matches!(color, CgmColor::Indexed(_)),
        REAL_0380_PROFILE => matches!(color, CgmColor::Indexed(_)),
        STRUCTURAL_CANDIDATE_PROFILE => true,
        _ => false,
    };
    if resolved_line_colors != vectors.len()
        || !vectors.iter().all(|primitive| {
            primitive
                .state
                .line_color
                .as_ref()
                .is_some_and(expected_color_kind)
                && primitive.state.line_width.is_some()
        })
    {
        return Err(
            "profile requires explicit resolvable direct line colors and line widths".into(),
        );
    }

    let style = VectorStrokeStyle {
        half_width: INSPECTION_HALF_WIDTH,
        cap: VectorStrokeCap::Round,
        join: VectorStrokeJoin::Miter,
        miter_limit: 4.0,
    };
    let contours = vectors
        .iter()
        .flat_map(|primitive| &primitive.path.contours)
        .count();
    let points = vectors
        .iter()
        .flat_map(|primitive| &primitive.path.contours)
        .map(|contour| contour.points.len())
        .sum();
    require_within("source contours", contours, profile_limits.contours)?;
    require_within("source points", points, profile_limits.points)?;
    let mut vertices = 0usize;
    let mut degenerate_contours_omitted = 0usize;
    let mut source_ranges = Vec::with_capacity(vectors.len());
    let mut geometry_fingerprint = Sha256::new();
    let tessellation_started = Instant::now();
    for primitive in &vectors {
        let first_vertex = vertices;
        for contour in &primitive.path.contours {
            let triangles = tessellate_stroke_with_style(contour, style)?;
            if triangles.is_empty() {
                degenerate_contours_omitted += 1;
                continue;
            }
            if triangles.len() % 3 != 0 {
                return Err(
                    "diagnostic stroke tessellation produced an incomplete triangle".into(),
                );
            }
            if !triangles
                .iter()
                .flatten()
                .all(|component| component.is_finite())
            {
                return Err("diagnostic stroke tessellation produced non-finite geometry".into());
            }
            vertices = vertices
                .checked_add(triangles.len())
                .ok_or("diagnostic stroke vertex count overflow")?;
            require_within(
                "diagnostic stroke vertices",
                vertices,
                profile_limits.diagnostic_stroke_vertices,
            )?;
            require_within(
                "diagnostic stroke triangles",
                vertices / 3,
                profile_limits.diagnostic_stroke_triangles,
            )?;
            for vertex in triangles {
                for component in vertex {
                    geometry_fingerprint.update(component.to_bits().to_le_bytes());
                }
            }
        }
        source_ranges.push(DiagnosticStrokeSourceRange {
            source_element: primitive.source_element,
            first_vertex,
            vertex_count: vertices - first_vertex,
        });
        require_within(
            "source ranges",
            source_ranges.len(),
            profile_limits.source_ranges,
        )?;
    }
    let tessellation_microseconds = tessellation_started.elapsed().as_micros();

    let estimated_mesh_bytes = vertices * 3 * std::mem::size_of::<f32>();
    require_within(
        "estimated mesh bytes",
        estimated_mesh_bytes,
        profile_limits.estimated_mesh_bytes,
    )?;
    let omitted_text_records = inspection
        .pictures
        .iter()
        .flat_map(|picture| picture.text_records.iter().cloned())
        .collect::<Vec<_>>();
    let text_records_omitted = omitted_text_records.len();
    let warnings = vec![
        "This is a diagnostic outline, not a complete CGM presentation.".to_owned(),
        "Text in the file is not shown.".to_owned(),
        "The file's line widths, dash patterns, caps, joins, colors, bundles, and extended attributes are not reproduced.".to_owned(),
        "The file's background and unclassified controls are not reproduced.".to_owned(),
        format!("{degenerate_contours_omitted} degenerate source contours produced no diagnostic stroke geometry."),
    ];
    require_within("warnings", warnings.len(), profile_limits.warnings)?;
    let mut source_range_fingerprint = Sha256::new();
    for range in &source_ranges {
        source_range_fingerprint.update((range.source_element as u64).to_le_bytes());
        source_range_fingerprint.update((range.first_vertex as u64).to_le_bytes());
        source_range_fingerprint.update((range.vertex_count as u64).to_le_bytes());
    }
    let observation = DiagnosticStrokeObservation {
        status: "complete",
        authority: "local-no-redistribution-diagnostic-outline-not-cgm-presentation",
        profile: arguments.profile,
        source: arguments.file.to_string_lossy().replace('\\', "/"),
        source_sha256: format!("{:x}", Sha256::digest(&source)),
        source_bytes: source.len(),
        primitives: vectors.len(),
        contours,
        points,
        diagnostic_stroke_vertices: vertices,
        diagnostic_stroke_triangles: vertices / 3,
        diagnostic_geometry_sha256: format!("{:x}", geometry_fingerprint.finalize()),
        estimated_mesh_bytes,
        degenerate_contours_omitted,
        per_primitive_meshes: source_ranges
            .iter()
            .filter(|range| range.vertex_count > 0)
            .count(),
        per_primitive_commands: source_ranges
            .iter()
            .filter(|range| range.vertex_count > 0)
            .count(),
        grouped_meshes: 1,
        grouped_commands: 1,
        source_range_sha256: format!("{:x}", source_range_fingerprint.finalize()),
        ceilings: profile_limits,
        source_ranges,
        inspection_half_width: INSPECTION_HALF_WIDTH,
        resolved_source_line_colors: resolved_line_colors,
        text_records_omitted,
        omitted_text_records,
        inspect_microseconds,
        lowering_microseconds,
        tessellation_microseconds,
        result: "diagnostic-only",
        warnings,
    };
    if let Some(parent) = arguments.output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &arguments.output,
        format!("{}\n", serde_json::to_string_pretty(&observation)?),
    )?;
    println!(
        "status=complete; profile={}; primitives={}; triangles={}; result=diagnostic-only; output={}",
        observation.profile,
        observation.primitives,
        observation.diagnostic_stroke_triangles,
        arguments.output.display()
    );
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticStrokeObservation {
    status: &'static str,
    authority: &'static str,
    profile: &'static str,
    source: String,
    source_sha256: String,
    source_bytes: usize,
    primitives: usize,
    contours: usize,
    points: usize,
    diagnostic_stroke_vertices: usize,
    diagnostic_stroke_triangles: usize,
    diagnostic_geometry_sha256: String,
    estimated_mesh_bytes: usize,
    degenerate_contours_omitted: usize,
    per_primitive_meshes: usize,
    per_primitive_commands: usize,
    grouped_meshes: usize,
    grouped_commands: usize,
    source_range_sha256: String,
    ceilings: DiagnosticStrokeCeilings,
    source_ranges: Vec<DiagnosticStrokeSourceRange>,
    inspection_half_width: f32,
    resolved_source_line_colors: usize,
    text_records_omitted: usize,
    omitted_text_records: Vec<cgm_corpus::CgmTextRecord>,
    inspect_microseconds: u128,
    lowering_microseconds: u128,
    tessellation_microseconds: u128,
    result: &'static str,
    warnings: Vec<String>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticStrokeCeilings {
    source_bytes: usize,
    elements: usize,
    primitives: usize,
    contours: usize,
    points: usize,
    diagnostic_stroke_vertices: usize,
    diagnostic_stroke_triangles: usize,
    estimated_mesh_bytes: usize,
    source_ranges: usize,
    grouped_meshes: usize,
    grouped_commands: usize,
    diagnostics: usize,
    warnings: usize,
}

fn require_within(label: &str, observed: usize, maximum: usize) -> Result<(), String> {
    if observed > maximum {
        Err(format!(
            "{label} exceeded diagnostic profile ceiling: observed={observed}; maximum={maximum}"
        ))
    } else {
        Ok(())
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DiagnosticStrokeSourceRange {
    source_element: usize,
    first_vertex: usize,
    vertex_count: usize,
}

struct Arguments {
    root: PathBuf,
    file: PathBuf,
    profile: &'static str,
    output: PathBuf,
}

fn arguments(values: impl Iterator<Item = std::ffi::OsString>) -> Result<Arguments, String> {
    let mut root = None;
    let mut file = None;
    let mut profile = INTEGER_PROFILE;
    let mut output = PathBuf::from(DEFAULT_OUTPUT);
    let mut values = values;
    while let Some(argument) = values.next() {
        let destination = match argument.to_str() {
            Some("--root") => &mut root,
            Some("--file") => &mut file,
            Some("--profile") => {
                let value = values
                    .next()
                    .ok_or_else(|| "--profile requires a name".to_owned())?;
                profile = match value.to_str() {
                    Some(INTEGER_PROFILE) => INTEGER_PROFILE,
                    Some(REAL_PROFILE) => REAL_PROFILE,
                    Some(REAL_0380_PROFILE) => REAL_0380_PROFILE,
                    Some(STRUCTURAL_CANDIDATE_PROFILE) => STRUCTURAL_CANDIDATE_PROFILE,
                    Some(other) => return Err(format!("unknown profile: {other}")),
                    None => return Err("profile must be valid Unicode".to_owned()),
                };
                continue;
            }
            Some("--output") => {
                output = PathBuf::from(
                    values
                        .next()
                        .ok_or_else(|| "--output requires a path".to_owned())?,
                );
                continue;
            }
            Some(other) => return Err(format!("unknown argument: {other}")),
            None => return Err("arguments must be valid Unicode switches".to_owned()),
        };
        *destination = Some(PathBuf::from(
            values
                .next()
                .ok_or_else(|| "argument requires a path".to_owned())?,
        ));
    }
    Ok(Arguments {
        root: root.ok_or_else(|| "--root is required".to_owned())?,
        file: file.ok_or_else(|| "--file is required".to_owned())?,
        profile,
        output,
    })
}

fn validate_source_profile(profile: &str, picture: &cgm_corpus::CgmPicture) -> Result<(), String> {
    let valid = match profile {
        INTEGER_PROFILE => {
            picture.primitives.len() == 2_097
                && picture
                    .primitives
                    .iter()
                    .all(|primitive| matches!(primitive.kind, CgmPrimitiveKind::Polyline { .. }))
        }
        REAL_PROFILE => {
            picture.primitives.len() == 1_776
                && picture.descriptor.real_vdc_extent.is_some()
                && picture.primitives.iter().all(|primitive| {
                    matches!(
                        primitive.kind,
                        CgmPrimitiveKind::RealPolyline { .. }
                            | CgmPrimitiveKind::RealPolygon { .. }
                            | CgmPrimitiveKind::RealCircle { .. }
                            | CgmPrimitiveKind::RealCircularArc { .. }
                            | CgmPrimitiveKind::RealEllipse { .. }
                            | CgmPrimitiveKind::RealEllipticalArc { .. }
                    )
                })
        }
        REAL_0380_PROFILE => {
            picture.primitives.len() == 2_131
                && picture.descriptor.real_vdc_extent.is_some()
                && picture.primitives.iter().all(|primitive| {
                    matches!(
                        primitive.kind,
                        CgmPrimitiveKind::RealPolyline { .. }
                            | CgmPrimitiveKind::RealPolygon { .. }
                            | CgmPrimitiveKind::RealCircle { .. }
                            | CgmPrimitiveKind::RealCircularArc { .. }
                            | CgmPrimitiveKind::RealEllipse { .. }
                            | CgmPrimitiveKind::RealEllipticalArc { .. }
                    )
                })
        }
        STRUCTURAL_CANDIDATE_PROFILE => {
            !picture.primitives.is_empty() && picture.text_records.is_empty()
        }
        _ => false,
    };
    valid.then_some(()).ok_or_else(|| {
        format!("source does not match diagnostic profile structural predicate: {profile}")
    })
}

#[cfg(test)]
mod tests {
    use super::{
        require_within, INTEGER_PROFILE_LIMITS, REAL_0380_PROFILE_LIMITS, REAL_PROFILE_LIMITS,
        STRUCTURAL_CANDIDATE_PROFILE_LIMITS,
    };

    #[test]
    fn profile_ceiling_accepts_the_boundary_and_rejects_the_next_unit() {
        assert!(require_within("test work", 8, 8).is_ok());
        assert_eq!(
            require_within("test work", 9, 8).unwrap_err(),
            "test work exceeded diagnostic profile ceiling: observed=9; maximum=8"
        );
    }

    #[test]
    fn real_profile_only_widens_the_measured_geometry_limits() {
        assert_eq!(REAL_PROFILE_LIMITS.points, 32_768);
        assert_eq!(REAL_PROFILE_LIMITS.diagnostic_stroke_vertices, 524_288);
        assert_eq!(REAL_PROFILE_LIMITS.estimated_mesh_bytes, 4 * 1024 * 1024);
        assert_eq!(
            REAL_PROFILE_LIMITS.diagnostic_stroke_triangles,
            INTEGER_PROFILE_LIMITS.diagnostic_stroke_triangles
        );
        assert_eq!(
            REAL_PROFILE_LIMITS.source_bytes,
            INTEGER_PROFILE_LIMITS.source_bytes
        );
        assert_eq!(
            REAL_PROFILE_LIMITS.primitives,
            INTEGER_PROFILE_LIMITS.primitives
        );
        assert_eq!(
            REAL_PROFILE_LIMITS.source_ranges,
            INTEGER_PROFILE_LIMITS.source_ranges
        );
    }

    #[test]
    fn real_0380_probe_only_adds_its_observed_primitive_headroom() {
        assert_eq!(REAL_0380_PROFILE_LIMITS.primitives, 2_200);
        assert_eq!(REAL_0380_PROFILE_LIMITS.points, REAL_PROFILE_LIMITS.points);
        assert_eq!(
            REAL_0380_PROFILE_LIMITS.diagnostic_stroke_triangles,
            125_000
        );
        assert_eq!(
            REAL_0380_PROFILE_LIMITS.diagnostic_stroke_vertices,
            REAL_PROFILE_LIMITS.diagnostic_stroke_vertices
        );
        assert_eq!(
            REAL_0380_PROFILE_LIMITS.estimated_mesh_bytes,
            REAL_PROFILE_LIMITS.estimated_mesh_bytes
        );
    }

    #[test]
    fn structural_candidate_probe_is_bounded_without_weakening_payload_limits() {
        assert_eq!(STRUCTURAL_CANDIDATE_PROFILE_LIMITS.primitives, 4_096);
        assert_eq!(STRUCTURAL_CANDIDATE_PROFILE_LIMITS.points, 32_768);
        assert_eq!(
            STRUCTURAL_CANDIDATE_PROFILE_LIMITS.diagnostic_stroke_vertices,
            524_288
        );
        assert_eq!(
            STRUCTURAL_CANDIDATE_PROFILE_LIMITS.diagnostic_stroke_triangles,
            125_000
        );
        assert_eq!(
            STRUCTURAL_CANDIDATE_PROFILE_LIMITS.estimated_mesh_bytes,
            4 * 1024 * 1024
        );
        assert_eq!(
            STRUCTURAL_CANDIDATE_PROFILE_LIMITS.source_bytes,
            INTEGER_PROFILE_LIMITS.source_bytes
        );
        assert_eq!(
            STRUCTURAL_CANDIDATE_PROFILE_LIMITS.source_ranges,
            INTEGER_PROFILE_LIMITS.source_ranges
        );
    }
}
