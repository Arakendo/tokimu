//! Structural artifacts for CGM source and vector evidence.

use std::{fs, path::PathBuf};

use cgm_corpus::{
    inspect_binary_cgm_file, lower_picture_primitives, CgmClipIndicator, CgmColor, CgmEdgeIntent,
    CgmFillIntent, CgmInteriorStyle, CgmMetafileDescriptor, CgmPresentationState, DecodeLimits,
};
use ui_tools::{
    clip_path_to_axis_aligned_rect, tessellate_general_fill_with_rule, VectorFillRule, VectorPath,
};

use crate::{
    artifact_io::write_json,
    artifacts::{
        ArtifactAlgorithms, ArtifactEnvelope, CgmArtifact, CgmPrimitiveSourceArtifact,
        CgmSemanticControlArtifact, GraphArtifact, GraphEdge, GraphNode, VectorArtifact,
        VectorContourArtifact, VectorFingerprint,
    },
    cases::CgmExpectation,
    evidence::{canonical_path_hash, fnv1a64, segment_intersections},
    geometry::signed_area,
    CgmCase,
};

/// Writes source-semantic and provider-neutral vector artifacts for one CGM
/// case. Mesh artifacts are intentionally omitted until the source adapter can
/// resolve CGM fill and edge intent without guessing standard defaults.
pub fn write_cgm_artifacts(case: CgmCase) -> Result<PathBuf, String> {
    write_cgm_artifacts_at_root(
        case,
        PathBuf::from("target/presentation-geometry-corpus").join(case.id),
    )
}

/// Writes the two independent AR-0034 semantic controls.
///
/// These records are intentionally outside the normal CGM case artifact
/// pipeline: P1 and C1 originate from different source primitives, so their
/// results must not imply a single composite CGM presentation result.
pub fn write_cgm_semantic_control_artifacts() -> Result<PathBuf, String> {
    let root = PathBuf::from("target/presentation-geometry-corpus/cgm-semantic-controls");
    fs::create_dir_all(&root)
        .map_err(|error| format!("create control artifact directory: {error}"))?;

    let p1_file = fixture_path("INTSTL01.cgm");
    let p1_source = fs::read(&p1_file)
        .map_err(|error| format!("read P1 source {}: {error}", p1_file.display()))?;
    let p1_inspection = inspect_binary_cgm_file(&p1_file, DecodeLimits::default())
        .map_err(|error| format!("inspect P1 source: {error}"))?;
    let p1_picture = p1_inspection
        .pictures
        .first()
        .ok_or_else(|| "P1 contains no picture".to_owned())?;
    let p1_source_primitive = p1_picture
        .primitives
        .iter()
        .find(|primitive| primitive.source_element == 42)
        .ok_or_else(|| "P1 source element 42 is absent".to_owned())?;
    let p1_primitive = lower_picture_primitives(p1_picture)
        .map_err(|error| format!("lower P1 source: {error}"))?
        .into_iter()
        .find(|primitive| primitive.source_element == 42)
        .ok_or_else(|| "P1 vector element 42 is absent".to_owned())?;
    if p1_primitive.presentation.fill != CgmFillIntent::SourceSolid
        || p1_primitive.presentation.edge != CgmEdgeIntent::SourceHidden
    {
        return Err("P1 source presentation no longer matches solid/no-edge control".to_owned());
    }
    let p1_rgb = p1_source_primitive
        .state
        .fill_color
        .as_ref()
        .and_then(|color| {
            p1_source_primitive
                .state
                .normalize_explicit_color(&p1_inspection.metafile, color)
        })
        .ok_or_else(|| {
            "P1 fill colour no longer resolves through explicit palette state".to_owned()
        })?;
    let p1_triangles =
        tessellate_general_fill_with_rule(&p1_primitive.path, VectorFillRule::NonZero)
            .map_err(|error| format!("tessellate P1 generic fill: {error}"))?;
    if p1_triangles.len() % 3 != 0 || p1_triangles.len() != 6 {
        return Err("P1 generic fill no longer produces two complete triangles".to_owned());
    }
    write_json(
        &root.join("p1-intstl01-explicit-no-edge-fill.json"),
        &CgmSemanticControlArtifact {
            metadata: semantic_control_envelope(
                "cgm-semantic-control",
                "P1",
                "INTSTL01.cgm",
                &p1_source,
                "cgm-basic-primitives-v1",
                "ui-tools-general-fill-v1",
                "nonzero-generic-control-not-cgm-fill-policy",
            ),
            control: "P1-explicit-solid-resolved-colour-hidden-edge".to_owned(),
            source_element: p1_primitive.source_element,
            source_offset: p1_primitive.source_offset,
            source_fill_rgb: Some(p1_rgb),
            source_edge: source_edge_label(p1_primitive.presentation.edge).to_owned(),
            raw_clip_indicator: p1_source_primitive.controls.clip_indicator,
            effective_clip_indicator: None,
            clip_resolution: None,
            generic_operation: "generic-nonzero-fill-tessellation".to_owned(),
            output_bounds: p1_primitive.path.bounds(),
            output_triangle_count: Some(p1_triangles.len() / 3),
            exclusions: vec![
                "no-clipping".to_owned(),
                "no-stroke-or-edge-execution".to_owned(),
                "no-general-CGM-fill-policy".to_owned(),
            ],
        },
    )?;

    let c1_file = fixture_path("CLIPNG04.cgm");
    let c1_source = fs::read(&c1_file)
        .map_err(|error| format!("read C1 source {}: {error}", c1_file.display()))?;
    let c1_inspection = inspect_binary_cgm_file(&c1_file, DecodeLimits::default())
        .map_err(|error| format!("inspect C1 source: {error}"))?;
    let c1_picture = c1_inspection
        .pictures
        .first()
        .ok_or_else(|| "C1 contains no picture".to_owned())?;
    let c1_source_primitive = c1_picture
        .primitives
        .iter()
        .find(|primitive| primitive.source_element == 40)
        .ok_or_else(|| "C1 source element 40 is absent".to_owned())?;
    let c1_primitive = lower_picture_primitives(c1_picture)
        .map_err(|error| format!("lower C1 source: {error}"))?
        .into_iter()
        .find(|primitive| primitive.source_element == 40)
        .ok_or_else(|| "C1 vector element 40 is absent".to_owned())?;
    if c1_primitive.presentation.edge != CgmEdgeIntent::SourceVisible {
        return Err("C1 must retain its source-visible edge as excluded state".to_owned());
    }
    let effective = c1_source_primitive
        .controls
        .resolve_documented_default_on_clip_indicator();
    if effective.raw.is_some() || effective.effective != CgmClipIndicator::On {
        return Err("C1 requires documented-default effective clip On with raw absence".to_owned());
    }
    let rectangle = c1_source_primitive
        .controls
        .clip_rectangle
        .ok_or_else(|| "C1 has no source clip rectangle".to_owned())?;
    let extent = c1_picture
        .descriptor
        .vdc_extent
        .ok_or_else(|| "C1 has no VDC extent".to_owned())?;
    let first = extent
        .normalize(rectangle.first)
        .ok_or_else(|| "C1 first clip corner does not normalize".to_owned())?;
    let second = extent
        .normalize(rectangle.second)
        .ok_or_else(|| "C1 second clip corner does not normalize".to_owned())?;
    let min = [first[0].min(second[0]), first[1].min(second[1])];
    let max = [first[0].max(second[0]), first[1].max(second[1])];
    let c1_clipped = clip_path_to_axis_aligned_rect(&c1_primitive.path, min, max)
        .map_err(|error| format!("clip C1 generic rectangle: {error}"))?;
    let c1_bounds = c1_clipped
        .bounds()
        .ok_or_else(|| "C1 generic clipping produced no finite bounds".to_owned())?;
    if c1_bounds.0[0] < min[0] - 1.0e-6 || c1_bounds.1[0] > max[0] + 1.0e-6 {
        return Err("C1 output escaped its generic clip bounds".to_owned());
    }
    write_json(
        &root.join("c1-clipng04-default-on-rectangle-clip.json"),
        &CgmSemanticControlArtifact {
            metadata: semantic_control_envelope(
                "cgm-semantic-control",
                "C1",
                "CLIPNG04.cgm",
                &c1_source,
                "cgm-basic-primitives-v1",
                "not-run:generic-rectangle-clip-only",
                "not-run:clip-control-no-fill-policy",
            ),
            control: "C1-documented-default-on-subset-rectangle".to_owned(),
            source_element: c1_primitive.source_element,
            source_offset: c1_primitive.source_offset,
            source_fill_rgb: None,
            source_edge: source_edge_label(c1_primitive.presentation.edge).to_owned(),
            raw_clip_indicator: effective.raw,
            effective_clip_indicator: Some(effective.effective),
            clip_resolution: Some(effective.resolution),
            generic_operation: "generic-axis-aligned-rectangle-clip".to_owned(),
            output_bounds: Some(c1_bounds),
            output_triangle_count: None,
            exclusions: vec![
                "no-fill-tessellation".to_owned(),
                "no-stroke-or-edge-execution".to_owned(),
                "no-cell-array-decoding".to_owned(),
                "no-composite-CGM-presentation-result".to_owned(),
            ],
        },
    )?;
    Ok(root)
}

/// Writes one CGM case into a caller-selected artifact root.
///
/// Production callers use [`write_cgm_artifacts`]. The narrower entry point
/// lets corpus tests isolate intentionally seeded stale artifacts rather than
/// racing the canonical per-case target directory.
pub(crate) fn write_cgm_artifacts_at_root(case: CgmCase, root: PathBuf) -> Result<PathBuf, String> {
    let source_path = fixture_path(case.file_name);
    let source = fs::read(&source_path)
        .map_err(|error| format!("read CGM fixture {}: {error}", source_path.display()))?;
    let inspection = match inspect_binary_cgm_file(&source_path, DecodeLimits::default()) {
        Ok(inspection) => inspection,
        Err(cgm_corpus::CgmError::UnsupportedRealVdcCoordinates { .. })
            if matches!(
                case.expectation,
                CgmExpectation::ExpectedUnsupportedSource { kind: "real-vdc" }
            ) =>
        {
            return write_expected_real_vdc_source_failure_artifacts(case, root, source)
        }
        Err(error) => return Err(format!("inspect CGM fixture {}: {error}", case.file_name)),
    };
    let picture = inspection
        .pictures
        .first()
        .ok_or_else(|| format!("CGM fixture {} contains no picture", case.file_name))?;
    fs::create_dir_all(&root).map_err(|error| format!("create artifact directory: {error}"))?;
    let input_hash = format!("fnv1a64:{:016x}", fnv1a64(&source, '\0'));
    let algorithms = ArtifactAlgorithms {
        flatten: "cgm-basic-primitives-v1:circle-ellipse-arc-segments=32".to_owned(),
        tessellator: "not-produced:CGM-paint-resolution-pending".to_owned(),
        fill_rule: "not-produced:CGM-fill-and-edge-intent-pending".to_owned(),
    };
    let envelope = |artifact: &str| ArtifactEnvelope {
        schema: 1,
        artifact: artifact.to_owned(),
        producer: "cgm/webcgm".to_owned(),
        case_id: case.id.to_owned(),
        input_hash: input_hash.clone(),
        source: format!("WebCGM static10/{}", case.file_name),
        algorithms: algorithms.clone(),
    };

    let cgm = CgmArtifact {
        metadata: envelope("cgm"),
        metafile_name: inspection.metafile_name,
        metafile_descriptor: inspection.metafile,
        metafile_defaults_replacements: inspection.metafile_defaults_replacements.clone(),
        picture_name: picture.name.clone(),
        source_bytes: inspection.source_bytes,
        element_count: inspection.elements.len(),
        primitive_count: picture.primitives.len(),
        text_record_count: picture.text_records.len(),
        cell_array_count: picture.cell_arrays.len(),
        color_table_count: picture.color_tables.len(),
        pattern_table_count: picture.pattern_tables.len(),
        attribute_count: picture.attributes.len(),
        primitives: picture
            .primitives
            .iter()
            .map(|primitive| CgmPrimitiveSourceArtifact {
                source_element: primitive.source_element,
                source_offset: primitive.source_offset,
                attribute_count: primitive.attribute_count,
                kind: primitive.kind.clone(),
                state: primitive.state.clone(),
                controls: primitive.controls.clone(),
            })
            .collect(),
        text_records: picture.text_records.clone(),
        cell_arrays: picture.cell_arrays.clone(),
        color_tables: picture.color_tables.clone(),
        pattern_tables: picture.pattern_tables.clone(),
        resolved_source_colors: picture
            .primitives
            .iter()
            .filter_map(|primitive| {
                resolved_source_color_record(
                    inspection.metafile,
                    primitive.source_element,
                    primitive.source_offset,
                    &primitive.state,
                )
            })
            .collect(),
        solid_fill_candidates: picture
            .primitives
            .iter()
            .filter_map(|primitive| {
                solid_fill_candidate_record(
                    inspection.metafile,
                    primitive.source_element,
                    primitive.source_offset,
                    &primitive.state,
                )
            })
            .collect(),
        clip_rectangle: picture.controls.clip_rectangle,
        clip_indicator: picture.controls.clip_indicator,
        diagnostics: inspection.diagnostics.clone(),
        deferred_features: cgm_corpus::summarize_diagnostics(&inspection.diagnostics),
        diagnostic_count: inspection.diagnostics.len(),
    };

    if matches!(
        case.expectation,
        CgmExpectation::SourceOnly | CgmExpectation::ExpectedUnsupportedLowering { .. }
    ) {
        clear_stale_downstream_artifacts(&root)?;
        let (vector_status, vector_artifact) = match case.expectation {
            CgmExpectation::SourceOnly => (None, None),
            CgmExpectation::ExpectedUnsupportedLowering { .. } => {
                (Some("expected-failure"), Some("not-produced"))
            }
            CgmExpectation::ExpectedUnsupportedSource { .. } => {
                unreachable!("source rejection returned before decoded artifact creation")
            }
            CgmExpectation::VectorPass => unreachable!("covered by the outer guard"),
        };
        let mut nodes = vec![
            graph_node(case, "source", "ready", "source.cgm"),
            graph_node(case, "cgm", "ready", "cgm.json"),
        ];
        let mut edges = vec![graph_edge(case, "source", "cgm")];
        if let (Some(status), Some(artifact)) = (vector_status, vector_artifact) {
            nodes.push(graph_node(case, "vector", status, artifact));
            edges.push(graph_edge(case, "cgm", "vector"));
        }
        let graph = GraphArtifact {
            metadata: envelope("graph"),
            nodes,
            edges,
        };

        write_json(&root.join("cgm.json"), &cgm)?;
        write_json(&root.join("graph.json"), &graph)?;
        fs::write(root.join("source.cgm"), source)
            .map_err(|error| format!("write CGM source: {error}"))?;
        return Ok(root);
    }

    let primitives = lower_picture_primitives(picture)
        .map_err(|error| format!("lower CGM fixture {}: {error}", case.file_name))?;
    if primitives.is_empty() {
        return Err(format!(
            "CGM fixture {} lowered no primitives",
            case.file_name
        ));
    }
    let paths = primitives
        .iter()
        .map(|primitive| &primitive.path)
        .collect::<Vec<_>>();
    let vector = VectorArtifact {
        metadata: envelope("vector"),
        source_bounds: None,
        transformed_bounds: None,
        bounds: union_path_bounds(&paths),
        contours: paths
            .iter()
            .flat_map(|path| path.contours.iter())
            .enumerate()
            .map(|(index, contour)| VectorContourArtifact {
                index,
                closed: contour.closed,
                points: contour.points.clone(),
                signed_area: signed_area(&contour.points),
            })
            .collect(),
        // CGM source state remains in cgm.json until fill/edge intent can be
        // resolved without claiming CGM default or bundle behavior.
        paint_records: Vec::new(),
        intersections: paths
            .iter()
            .flat_map(|path| segment_intersections(path))
            .collect(),
        clips: Vec::new(),
    };
    let vector_fingerprint = VectorFingerprint {
        metadata: envelope("vector-fingerprint"),
        path_count: paths.len(),
        contour_count: paths.iter().map(|path| path.contours.len()).sum(),
        point_count: paths
            .iter()
            .flat_map(|path| &path.contours)
            .map(|contour| contour.points.len())
            .sum(),
        canonical_path_hash: canonical_path_hash(&paths),
    };
    let graph = GraphArtifact {
        metadata: envelope("graph"),
        nodes: [
            graph_node(case, "source", "ready", "source.cgm"),
            graph_node(case, "cgm", "ready", "cgm.json"),
            graph_node(case, "vector", "ready", "vector.json"),
            graph_node(case, "mesh", "expected-failure", "not-produced"),
        ]
        .into(),
        edges: [
            graph_edge(case, "source", "cgm"),
            graph_edge(case, "cgm", "vector"),
            graph_edge(case, "vector", "mesh"),
        ]
        .into(),
    };

    write_json(&root.join("cgm.json"), &cgm)?;
    write_json(&root.join("vector.json"), &vector)?;
    write_json(&root.join("vector-fingerprint.json"), &vector_fingerprint)?;
    write_json(&root.join("graph.json"), &graph)?;
    clear_stale_mesh_artifacts(&root)?;
    fs::write(root.join("source.cgm"), source)
        .map_err(|error| format!("write CGM source: {error}"))?;
    Ok(root)
}

fn write_expected_real_vdc_source_failure_artifacts(
    case: CgmCase,
    root: PathBuf,
    source: Vec<u8>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(&root).map_err(|error| format!("create artifact directory: {error}"))?;
    clear_stale_downstream_artifacts(&root)?;
    let cgm_path = root.join("cgm.json");
    if cgm_path.exists() {
        fs::remove_file(&cgm_path).map_err(|error| {
            format!("remove stale CGM artifact {}: {error}", cgm_path.display())
        })?;
    }
    let algorithms = ArtifactAlgorithms {
        flatten: "not-produced:source-profile-rejected".to_owned(),
        tessellator: "not-produced:source-profile-rejected".to_owned(),
        fill_rule: "not-produced:source-profile-rejected".to_owned(),
    };
    let graph = GraphArtifact {
        metadata: ArtifactEnvelope {
            schema: 1,
            artifact: "graph".to_owned(),
            producer: "cgm/webcgm".to_owned(),
            case_id: case.id.to_owned(),
            input_hash: format!("fnv1a64:{:016x}", fnv1a64(&source, '\0')),
            source: format!("WebCGM static10/{}", case.file_name),
            algorithms,
        },
        nodes: vec![graph_node(case, "source", "expected-failure", "source.cgm")],
        edges: Vec::new(),
    };
    write_json(&root.join("graph.json"), &graph)?;
    fs::write(root.join("source.cgm"), source)
        .map_err(|error| format!("write CGM source: {error}"))?;
    Ok(root)
}

/// A source-only or expected-boundary case must not retain downstream evidence
/// emitted by an earlier, more capable revision of the same case ID.
fn clear_stale_downstream_artifacts(root: &std::path::Path) -> Result<(), String> {
    for file_name in [
        "vector.json",
        "vector-fingerprint.json",
        "mesh.json",
        "mesh-fingerprint.json",
        "mesh.svg",
        "image-fingerprint.json",
        "image.png",
    ] {
        let path = root.join(file_name);
        if path.exists() {
            fs::remove_file(&path).map_err(|error| {
                format!("remove stale CGM artifact {}: {error}", path.display())
            })?;
        }
    }
    Ok(())
}

fn clear_stale_mesh_artifacts(root: &std::path::Path) -> Result<(), String> {
    for file_name in ["mesh.json", "mesh-fingerprint.json", "mesh.svg"] {
        let path = root.join(file_name);
        if path.exists() {
            fs::remove_file(&path).map_err(|error| {
                format!("remove stale CGM mesh artifact {}: {error}", path.display())
            })?;
        }
    }
    Ok(())
}

fn graph_node(case: CgmCase, stage: &str, status: &str, artifact: &str) -> GraphNode {
    GraphNode {
        id: format!("{}/{stage}", case.id),
        stage: stage.to_owned(),
        status: status.to_owned(),
        artifact: artifact.to_owned(),
    }
}

fn graph_edge(case: CgmCase, from: &str, to: &str) -> GraphEdge {
    GraphEdge {
        from: format!("{}/{from}", case.id),
        to: format!("{}/{to}", case.id),
    }
}

fn semantic_control_envelope(
    artifact: &str,
    control: &str,
    file_name: &str,
    source: &[u8],
    flatten: &str,
    tessellator: &str,
    fill_rule: &str,
) -> ArtifactEnvelope {
    ArtifactEnvelope {
        schema: 1,
        artifact: artifact.to_owned(),
        producer: "cgm/webcgm-semantic-control".to_owned(),
        case_id: format!("cgm/webcgm/control/{control}"),
        input_hash: format!("fnv1a64:{:016x}", fnv1a64(source, '\0')),
        source: format!("WebCGM static10/{file_name}"),
        algorithms: ArtifactAlgorithms {
            flatten: flatten.to_owned(),
            tessellator: tessellator.to_owned(),
            fill_rule: fill_rule.to_owned(),
        },
    }
}

fn source_edge_label(edge: CgmEdgeIntent) -> &'static str {
    match edge {
        CgmEdgeIntent::NotApplicable => "not-applicable",
        CgmEdgeIntent::SourceVisible => "source-visible",
        CgmEdgeIntent::SourceHidden => "source-hidden",
        CgmEdgeIntent::Unspecified => "unspecified",
    }
}

fn fixture_path(file_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10")
        .join(file_name)
}

fn union_path_bounds(paths: &[&VectorPath]) -> Option<([f32; 2], [f32; 2])> {
    paths
        .iter()
        .filter_map(|path| path.bounds())
        .reduce(|(min, max), (next_min, next_max)| {
            (
                [min[0].min(next_min[0]), min[1].min(next_min[1])],
                [max[0].max(next_max[0]), max[1].max(next_max[1])],
            )
        })
}

fn resolved_source_color_record(
    metafile: CgmMetafileDescriptor,
    source_element: usize,
    source_offset: usize,
    state: &CgmPresentationState,
) -> Option<crate::CgmResolvedSourceColorArtifact> {
    let has_explicit_source_color = [
        state.line_color.as_ref(),
        state.fill_color.as_ref(),
        state.edge_color.as_ref(),
    ]
    .into_iter()
    .flatten()
    .any(|color| matches!(color, CgmColor::Direct(_) | CgmColor::Indexed(_)));
    has_explicit_source_color.then(|| crate::CgmResolvedSourceColorArtifact {
        source_element,
        source_offset,
        line_rgb: state
            .line_color
            .as_ref()
            .and_then(|color| state.normalize_explicit_color(&metafile, color)),
        fill_rgb: state
            .fill_color
            .as_ref()
            .and_then(|color| state.normalize_explicit_color(&metafile, color)),
        edge_rgb: state
            .edge_color
            .as_ref()
            .and_then(|color| state.normalize_explicit_color(&metafile, color)),
    })
}

fn solid_fill_candidate_record(
    metafile: CgmMetafileDescriptor,
    source_element: usize,
    source_offset: usize,
    state: &CgmPresentationState,
) -> Option<crate::CgmSolidFillCandidateArtifact> {
    let fill_is_solid = matches!(state.interior_style, Some(CgmInteriorStyle::Solid));
    let fill_rgb = state
        .fill_color
        .as_ref()
        .and_then(|color| state.normalize_explicit_color(&metafile, color));
    fill_is_solid
        .then_some(())
        .zip(fill_rgb)
        .map(|(_, fill_rgb)| crate::CgmSolidFillCandidateArtifact {
            source_element,
            source_offset,
            fill_rgb,
        })
}
