use std::{env, fs, path::PathBuf, process::ExitCode, time::Instant};

use cgm_corpus::{
    inspect_binary_cgm_file, lower_picture_primitives, CgmColor, CgmPrimitiveKind,
    CgmPrimitiveTopology, CgmStrokeIntent, DecodeLimits,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use ui_tools::{
    tessellate_stroke_with_style, VectorStrokeCap, VectorStrokeJoin, VectorStrokeStyle,
};

const DEFAULT_OUTPUT: &str = "target/cgm-corpus/s1000d/diagnostic-stroke.json";
const PROFILE: &str = "s1000d-integer-open-polyline-diagnostic-stroke-v1";
const INSPECTION_HALF_WIDTH: f32 = 0.001;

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
    if arguments.file.is_absolute()
        || arguments
            .file
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err("--file must be a source-root-relative path without '..'".into());
    }
    let source_path = arguments.root.join(&arguments.file);
    let inspect_started = Instant::now();
    let inspection = inspect_binary_cgm_file(&source_path, DecodeLimits::default())?;
    let inspect_microseconds = inspect_started.elapsed().as_micros();
    if !inspection.metafile_defaults_replacements.is_empty() {
        return Err("profile requires no unexecuted metafile defaults replacement".into());
    }
    let [picture] = inspection.pictures.as_slice() else {
        return Err("profile requires exactly one CGM picture".into());
    };
    if picture.primitives.len() != 2_097
        || !picture
            .primitives
            .iter()
            .all(|primitive| matches!(primitive.kind, CgmPrimitiveKind::Polyline { .. }))
    {
        return Err("profile requires exactly 2,097 integer polyline primitives".into());
    }
    let lowering_started = Instant::now();
    let vectors = lower_picture_primitives(picture)?;
    let lowering_microseconds = lowering_started.elapsed().as_micros();
    if vectors.len() != picture.primitives.len()
        || !vectors.iter().all(|primitive| {
            primitive.topology == CgmPrimitiveTopology::Open
                && primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
                && primitive.path.is_finite()
                && primitive.controls.clip_rectangle.is_none()
                && primitive.controls.clip_indicator.is_none()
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
    if resolved_line_colors != vectors.len()
        || !vectors.iter().all(|primitive| {
            matches!(primitive.state.line_color, Some(CgmColor::Direct(_)))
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
    let mut contours = 0usize;
    let mut points = 0usize;
    let mut vertices = 0usize;
    let mut degenerate_contours_omitted = 0usize;
    let mut source_ranges = Vec::with_capacity(vectors.len());
    let tessellation_started = Instant::now();
    for primitive in &vectors {
        let first_vertex = vertices;
        for contour in &primitive.path.contours {
            contours += 1;
            points += contour.points.len();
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
            vertices += triangles.len();
        }
        source_ranges.push(DiagnosticStrokeSourceRange {
            source_element: primitive.source_element,
            first_vertex,
            vertex_count: vertices - first_vertex,
        });
    }
    let tessellation_microseconds = tessellation_started.elapsed().as_micros();

    let source = fs::read(&source_path)?;
    let text_records_omitted = inspection
        .elements
        .iter()
        .filter(|element| element.class == 4 && element.id == 4)
        .count();
    let observation = DiagnosticStrokeObservation {
        status: "complete",
        authority: "local-no-redistribution-diagnostic-outline-not-cgm-presentation",
        profile: PROFILE,
        source: arguments.file.to_string_lossy().replace('\\', "/"),
        source_sha256: format!("{:x}", Sha256::digest(&source)),
        source_bytes: source.len(),
        primitives: vectors.len(),
        contours,
        points,
        diagnostic_stroke_vertices: vertices,
        diagnostic_stroke_triangles: vertices / 3,
        estimated_mesh_bytes: vertices * 3 * std::mem::size_of::<f32>(),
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
        source_ranges,
        inspection_half_width: INSPECTION_HALF_WIDTH,
        resolved_source_line_colors: resolved_line_colors,
        text_records_omitted,
        inspect_microseconds,
        lowering_microseconds,
        tessellation_microseconds,
        result: "diagnostic-only",
        warnings: vec![
            "This is a diagnostic outline, not a complete CGM presentation.".to_owned(),
            "Text in the file is not shown.".to_owned(),
            "The file's line widths, dash patterns, caps, joins, colors, bundles, and extended attributes are not reproduced.".to_owned(),
            "The file's background and unclassified controls are not reproduced.".to_owned(),
            format!("{degenerate_contours_omitted} degenerate source contours produced no diagnostic stroke geometry."),
        ],
    };
    if let Some(parent) = arguments.output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &arguments.output,
        format!("{}\n", serde_json::to_string_pretty(&observation)?),
    )?;
    println!(
        "status=complete; profile={PROFILE}; primitives={}; triangles={}; result=diagnostic-only; output={}",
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
    estimated_mesh_bytes: usize,
    degenerate_contours_omitted: usize,
    per_primitive_meshes: usize,
    per_primitive_commands: usize,
    grouped_meshes: usize,
    grouped_commands: usize,
    source_ranges: Vec<DiagnosticStrokeSourceRange>,
    inspection_half_width: f32,
    resolved_source_line_colors: usize,
    text_records_omitted: usize,
    inspect_microseconds: u128,
    lowering_microseconds: u128,
    tessellation_microseconds: u128,
    result: &'static str,
    warnings: Vec<String>,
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
    output: PathBuf,
}

fn arguments(values: impl Iterator<Item = std::ffi::OsString>) -> Result<Arguments, String> {
    let mut root = None;
    let mut file = None;
    let mut output = PathBuf::from(DEFAULT_OUTPUT);
    let mut values = values;
    while let Some(argument) = values.next() {
        let destination = match argument.to_str() {
            Some("--root") => &mut root,
            Some("--file") => &mut file,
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
        output,
    })
}
