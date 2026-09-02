use super::*;
use crate::cases::{CgmExpectation, CGM_SOURCE_STAGES, CGM_STAGES};
use cgm_corpus::{
    inspect_binary_cgm_file, lower_picture_primitives, lower_primitive, CgmClipIndicator,
    CgmClipIndicatorResolution, CgmEdgeIntent, CgmFillIntent, CgmPrimitiveTopology, DecodeLimits,
    ElementSupport,
};
use std::{collections::BTreeSet, fs};
use ui_tools::{clip_path_to_axis_aligned_rect, tessellate_general_fill_with_rule, VectorFillRule};

#[test]
fn initial_cases_are_deterministic_and_stage_order_is_stable() {
    assert_eq!(glyph_cases()[0], GlyphCase::new("glyph/inter/K", 'K'));
    assert_eq!(
        CorpusStage::ALL.map(CorpusStage::name),
        ["source", "xml", "outline", "vector", "mesh"]
    );
}

#[test]
fn mesh_fingerprint_ignores_triangle_and_vertex_order() {
    let first = [
        [0.0, 0.0],
        [1.0, 0.0],
        [0.0, 1.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
    ];
    let reordered = [
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
        [0.0, 1.0],
        [0.0, 0.0],
        [1.0, 0.0],
    ];
    assert_eq!(
        canonical_triangle_hash(&first),
        canonical_triangle_hash(&reordered)
    );
}

#[test]
fn generated_cases_replay_from_seed_and_index() {
    let first = run_generated_case(42, 7);
    let replay = run_generated_case(42, 7);
    assert_eq!(first.id, "generated/42/7");
    assert_eq!(first.producer, replay.producer);
    assert_eq!(first.stages, replay.stages);
    assert_eq!(first.diagnostics, replay.diagnostics);
    assert!(first.passed());
}

#[test]
fn generated_tessellation_batch_decomposition_preserves_semantics_and_order() {
    let direct =
        run_generated_tessellation_batch(42, 8, GeneratedTessellationBatchMode::DirectSequential)
            .expect("run direct sequential batch");
    let decomposed = run_generated_tessellation_batch(
        42,
        8,
        GeneratedTessellationBatchMode::DecomposedSequential,
    )
    .expect("run decomposed sequential batch");

    assert_eq!(direct.outcome, decomposed.outcome);
    assert_eq!(direct.outcome.passed(), 8);
    assert_eq!(direct.outcome.failed(), 0);
    assert_eq!(
        direct
            .outcome
            .results
            .iter()
            .map(|result| result.ordinal)
            .collect::<Vec<_>>(),
        (0..8).collect::<Vec<_>>()
    );
    assert!(direct
        .outcome
        .results
        .iter()
        .all(|result| result.mesh_fingerprint.is_some()));
    assert_eq!(direct.input_clones, 0);
    assert_eq!(direct.result_clones, 0);
}

#[test]
fn generated_tessellation_batch_bounds_are_explicit() {
    assert!(run_generated_tessellation_batch(
        42,
        0,
        GeneratedTessellationBatchMode::DirectSequential
    )
    .is_err());
    assert!(run_generated_tessellation_batch(
        42,
        MAX_GENERATED_TESSELLATION_BATCH + 1,
        GeneratedTessellationBatchMode::DirectSequential
    )
    .is_err());
}

#[test]
fn generated_tessellation_baseline_fingerprints_are_stable() {
    for (count, expected) in [
        (8, "fnv1a64:b9d8e81e0b650dbc"),
        (128, "fnv1a64:5767fb2d1a3629ce"),
        (1_000, "fnv1a64:dd1a0c3317600f7c"),
    ] {
        let observation = run_generated_tessellation_batch(
            42,
            count,
            GeneratedTessellationBatchMode::DirectSequential,
        )
        .expect("run baseline fingerprint batch");
        assert_eq!(observation.outcome.semantic_fingerprint, expected);
    }
}

#[test]
fn case_lookup_does_not_accept_unknown_cases() {
    assert!(find_glyph_case("glyph/inter/k").is_some());
    assert!(find_glyph_case("glyph/inter/unknown").is_none());
}

#[test]
fn synthetic_cases_have_stable_ids_and_valid_input_paths() {
    assert_eq!(synthetic_cases().len(), 5);
    for case in synthetic_cases() {
        assert!(synthetic_path(*case).is_finite());
    }
}

#[test]
fn self_intersection_is_classified_at_the_vector_boundary() {
    let report = run_synthetic_case(synthetic_cases()[4]);
    assert!(report.passed());
    assert_eq!(report.stages[1].stage, CorpusStage::Vector);
    assert_eq!(report.stages[1].status, StageStatus::ExpectedFailure);
    assert_eq!(report.stages[2].stage, CorpusStage::Mesh);
    assert_eq!(report.stages[2].status, StageStatus::ExpectedFailure);
}

#[test]
fn golden_diff_reports_the_first_changed_line() {
    let diff = golden_diff("one\ntwo\n", "one\nchanged\n");
    assert!(diff.contains("line 2"));
    assert!(diff.contains("expected: two"));
    assert!(diff.contains("actual:   changed"));
}

#[test]
fn ordinary_execution_and_comparison_preserve_reviewed_golden_bytes() {
    let case = CorpusCase::Synthetic(synthetic_cases()[0]);
    let path = golden_snapshot_path(case.id());
    let before = fs::read(&path).expect("read reviewed golden before ordinary execution");

    let report = run_case(case);
    assert!(report.passed(), "{report:#?}");
    compare_case(case).expect("ordinary comparison should match the reviewed golden");

    let after = fs::read(&path).expect("read reviewed golden after ordinary execution");
    assert_eq!(after, before, "ordinary execution must not rewrite goldens");
}

#[test]
fn golden_snapshot_paths_are_stable_and_case_scoped() {
    let first = golden_snapshot_path("synthetic/convex-rectangle");
    let second = golden_snapshot_path("synthetic/concave-notch");
    let reviewed_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/golden/presentation-geometry");

    assert_ne!(first.parent(), second.parent());
    assert_eq!(
        first.file_name().and_then(|name| name.to_str()),
        Some("report.json")
    );
    assert_eq!(
        second.file_name().and_then(|name| name.to_str()),
        Some("report.json")
    );
    assert!(first.starts_with(&reviewed_root));
    assert!(second.starts_with(&reviewed_root));
}

#[test]
fn svg_cases_have_stable_ids() {
    assert_eq!(svg_cases().len(), 1);
    assert_eq!(svg_cases()[0].id, "svg/lucide/archive");
    assert_eq!(
        find_case("svg/lucide/archive"),
        Some(CorpusCase::Svg(svg_cases()[0]))
    );
}

#[test]
fn synthetic_svg_namespace_case_ignores_foreign_local_name_collisions() {
    let case = synthetic_svg_cases()[0];
    let report = run_synthetic_svg_case(case);
    assert!(report.passed(), "{report:#?}");
    assert_eq!(report.producer, "svg/synthetic");
    assert_eq!(report.stages[2].stage, CorpusStage::Vector);
    assert_eq!(report.stages[2].status, StageStatus::Ready);
    assert!(all_cases().contains(&CorpusCase::SyntheticSvg(case)));
}

#[test]
fn w3c_cases_are_registered_for_golden_comparison() {
    assert_eq!(w3c_svg_cases().len(), 50);
    for case in w3c_svg_cases() {
        let corpus_case = CorpusCase::W3cSvg(*case);
        assert!(all_cases().contains(&corpus_case));
        assert_eq!(find_case(case.id), Some(corpus_case));
    }
}

#[test]
fn w3c_profile_exclusions_are_explicitly_classified() {
    let upstream = w3c_svg_cases()
        .iter()
        .filter(|case| case.source == W3cSvgSource::UpstreamSvg)
        .collect::<Vec<_>>();
    assert_eq!(upstream.len(), 4);
    assert!(upstream
        .iter()
        .all(|case| case.expectation == W3cSvgExpectation::UnsupportedProfile));

    let derived = w3c_svg_cases()
        .iter()
        .filter(|case| case.source == W3cSvgSource::DerivedProfileFixture)
        .collect::<Vec<_>>();
    assert_eq!(derived.len(), 46);
    assert_eq!(
        derived
            .iter()
            .filter(|case| case.expectation == W3cSvgExpectation::StructuralPass)
            .count(),
        45
    );
    assert_eq!(
        derived
            .iter()
            .filter(|case| case.expectation == W3cSvgExpectation::ExpectedInvalidInput)
            .count(),
        1
    );
}

#[test]
fn ui_cases_have_stable_ids() {
    assert_eq!(ui_cases().len(), 1);
    assert_eq!(
        find_case("ui/panel-surface"),
        Some(CorpusCase::Ui(ui_cases()[0]))
    );
}

#[test]
fn cgm_cases_are_registered_at_their_honest_stage_boundary() {
    assert_eq!(cgm_cases().len(), 70);
    for case in cgm_cases() {
        let corpus_case = CorpusCase::Cgm(*case);
        assert!(all_cases().contains(&corpus_case));
        assert_eq!(find_case(case.id), Some(corpus_case));

        let report = run_cgm_case(*case);
        assert!(report.passed(), "{report:#?}");
        assert_eq!(report.producer, "cgm/webcgm");
        if matches!(
            case.expectation,
            CgmExpectation::ExpectedUnsupportedSource { .. }
        ) {
            assert_eq!(report.stages[0].status, StageStatus::ExpectedFailure);
            assert!(report.stages[0]
                .summary
                .contains("expected unsupported CGM source profile"));
            assert_eq!(report.selected_stages, vec![CorpusStage::Source]);
            assert_eq!(report.stages.len(), 1);
        } else {
            assert!(report.stages[0].summary.contains("elements="));
            assert!(report.stages[0].summary.contains("stateful-primitives="));
            if case.expectation == CgmExpectation::SourceOnly {
                assert_eq!(report.selected_stages, vec![CorpusStage::Source]);
                assert_eq!(report.stages.len(), 1);
                continue;
            }
            assert_eq!(report.stages[1].stage, CorpusStage::Vector);
            assert!(matches!(
                report.stages[1].status,
                StageStatus::Ready | StageStatus::ExpectedFailure
            ));
        }
    }
}

#[test]
fn cgm_runner_registration_matches_the_pinned_selected_source_inventory() {
    let manifest = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../third-party/fixtures/webcgm-test-suite/selected/selection-v1.toml"),
    )
    .expect("read the pinned WebCGM selection manifest");
    let selected_sources = manifest
        .lines()
        .filter_map(|line| line.trim().strip_prefix("source = \"")?.strip_suffix('\"'))
        .filter_map(|source| {
            std::path::Path::new(source)
                .file_name()
                .and_then(|file_name| file_name.to_str())
                .map(str::to_owned)
        })
        .collect::<BTreeSet<_>>();
    let registered_sources = cgm_cases()
        .iter()
        .map(|case| case.file_name.to_owned())
        .collect::<BTreeSet<_>>();

    assert_eq!(selected_sources.len(), 70);
    assert_eq!(registered_sources.len(), cgm_cases().len());
    assert_eq!(registered_sources, selected_sources);
}

#[test]
fn cgm_intstl01_solid_fill_probe_locates_self_intersection_without_degenerate_output() {
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10/INTSTL01.cgm");
    let inspection = inspect_binary_cgm_file(&fixture, DecodeLimits::default())
        .expect("INTSTL01 should remain inspectable");
    let primitives = lower_picture_primitives(&inspection.pictures[0])
        .expect("INTSTL01 should remain vector-lowerable");

    let explicit_no_edge_fills = primitives
        .iter()
        .filter(|primitive| {
            primitive.presentation.fill == CgmFillIntent::SourceSolid
                && primitive.presentation.edge == CgmEdgeIntent::SourceHidden
                && primitive
                    .state
                    .fill_color
                    .as_ref()
                    .and_then(|color| {
                        primitive
                            .state
                            .normalize_explicit_color(&inspection.metafile, color)
                    })
                    .is_some()
        })
        .collect::<Vec<_>>();
    assert!(
        !explicit_no_edge_fills.is_empty(),
        "P1 requires source-solid, explicitly resolved colour, and source-hidden edge"
    );

    let mut triangle_count = 0;
    let mut self_intersecting_sources = Vec::new();
    let mut degenerate_by_source = Vec::new();
    for primitive in primitives
        .iter()
        .filter(|primitive| primitive.presentation.fill == CgmFillIntent::SourceSolid)
    {
        let triangles = tessellate_general_fill_with_rule(&primitive.path, VectorFillRule::NonZero)
            .expect("explicit-source-solid primitive should reach the shared fill probe");
        let degenerate = triangles
            .chunks_exact(3)
            .filter(|triangle| crate::geometry::triangle_area(triangle) <= f32::EPSILON)
            .count();
        triangle_count += triangles.len() / 3;
        let points = &primitive.path.contours[0].points;
        if points == &[[0.45, 0.7], [0.55, 0.9], [0.4, 0.9], [0.6, 0.7]] {
            self_intersecting_sources.push((primitive.source_element, primitive.source_offset));
        }
        if degenerate != 0 {
            degenerate_by_source.push((primitive.source_element, primitive.source_offset));
        }
    }

    assert_eq!(triangle_count, 68, "shared tessellation inventory changed");
    assert_eq!(self_intersecting_sources, vec![(35, 350)]);
    assert!(
        degenerate_by_source.is_empty(),
        "shared fill output must not contain degenerate triangles: {degenerate_by_source:?}"
    );
}

#[test]
fn cgm_intstl01_explicit_no_edge_fill_control_reuses_only_generic_fill() {
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10/INTSTL01.cgm");
    let inspection = inspect_binary_cgm_file(&fixture, DecodeLimits::default())
        .expect("INTSTL01 should remain inspectable");
    let picture = inspection
        .pictures
        .first()
        .expect("INTSTL01 should contain a picture");
    let source = picture
        .primitives
        .iter()
        .find(|primitive| primitive.source_element == 42)
        .expect("P1 selects INTSTL01's explicit no-edge rectangle");
    let lowered = lower_picture_primitives(picture)
        .expect("INTSTL01 should remain vector-lowerable")
        .into_iter()
        .find(|primitive| primitive.source_element == 42)
        .expect("P1 rectangle must lower to one generic path");

    assert_eq!(lowered.presentation.fill, CgmFillIntent::SourceSolid);
    assert_eq!(lowered.presentation.edge, CgmEdgeIntent::SourceHidden);
    assert_eq!(
        source.state.fill_color.as_ref().and_then(|color| source
            .state
            .normalize_explicit_color(&inspection.metafile, color)),
        Some([0.0, 1.0, 0.0]),
        "P1 must use only its explicit picture-local palette entry"
    );
    let triangles = tessellate_general_fill_with_rule(&lowered.path, VectorFillRule::NonZero)
        .expect("P1 should reach the existing generic fill helper");
    assert_eq!(
        triangles.len(),
        6,
        "P1 rectangle should produce two triangles"
    );
    assert!(triangles
        .chunks_exact(3)
        .all(|triangle| crate::geometry::triangle_area(triangle) > f32::EPSILON));
}

#[test]
fn cgm_asset_viewer_pressure_has_three_explicit_fill_candidates_and_rejects_ambiguous_colour() {
    let fixtures = [
        ("INTSTL01.cgm", "static10/INTSTL01.cgm"),
        ("INTSTL02.cgm", "static10/INTSTL02.cgm"),
        ("INTSTL03.cgm", "static10/INTSTL03.cgm"),
        ("INTSTL04.cgm", "static10/INTSTL04.cgm"),
        ("INTSTL05.cgm", "static10/INTSTL05.cgm"),
        ("INTSTL06.cgm", "static10/INTSTL06.cgm"),
        ("COLRMD01.cgm", "static10/COLRMD01.cgm"),
        ("COLRMD02.cgm", "static10/COLRMD02.cgm"),
        ("COLVAL01.cgm", "static10/COLVAL01.cgm"),
    ];
    let inspected_sources = fixtures.len();
    let mut candidates = Vec::new();
    let mut total_triangles = 0usize;

    for (file_name, relative) in fixtures {
        let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../third-party/fixtures/webcgm-test-suite/upstream")
            .join(relative);
        let inspection = inspect_binary_cgm_file(&fixture, DecodeLimits::default())
            .unwrap_or_else(|error| panic!("{file_name} should remain inspectable: {error}"));
        for (picture_index, picture) in inspection.pictures.iter().enumerate() {
            for primitive in lower_picture_primitives(picture).unwrap_or_else(|error| {
                panic!("{file_name} should remain vector-lowerable: {error}")
            }) {
                if primitive.topology != CgmPrimitiveTopology::Closed
                    || primitive.presentation.fill != CgmFillIntent::SourceSolid
                    || primitive.presentation.edge != CgmEdgeIntent::SourceHidden
                    || primitive.controls.clip_rectangle.is_some()
                {
                    continue;
                }
                let Some(color) = primitive.state.fill_color.as_ref().and_then(|source| {
                    primitive
                        .state
                        .normalize_explicit_color(&inspection.metafile, source)
                }) else {
                    continue;
                };
                let triangles =
                    tessellate_general_fill_with_rule(&primitive.path, VectorFillRule::NonZero)
                        .unwrap_or_else(|error| {
                            panic!(
                                "{file_name} element {} should use generic nonzero fill: {error}",
                                primitive.source_element
                            )
                        });
                assert!(!triangles.is_empty());
                assert!(triangles
                    .chunks_exact(3)
                    .all(|triangle| crate::geometry::triangle_area(triangle) > f32::EPSILON));
                total_triangles += triangles.len() / 3;
                candidates.push((
                    file_name,
                    picture_index,
                    primitive.source_element,
                    color,
                    triangles.len() / 3,
                ));
            }
        }
    }

    assert_eq!(
        candidates
            .iter()
            .map(|(file, _, element, _, _)| (*file, *element))
            .collect::<Vec<_>>(),
        vec![
            ("INTSTL01.cgm", 42),
            ("INTSTL01.cgm", 45),
            ("INTSTL01.cgm", 48),
        ],
        "the consumer-ready control must remain an explicit source/element inventory"
    );
    assert_eq!(
        candidates
            .iter()
            .map(|candidate| candidate.0)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["INTSTL01.cgm"]),
        "COLRMD02 one-component direct colour records remain unresolved and must not be painted"
    );
    assert!(total_triangles >= candidates.len() * 2);
    println!(
        "CGM Asset Viewer pressure: inspected-sources={inspected_sources}; ready-sources=1; candidates={}; triangles={total_triangles}; excluded=COLRMD02-one-component-direct-colour-unresolved+other-controls-outside-profile; profile=closed+explicit-solid+explicit-hidden-edge+explicit-resolvable-colour+no-clip; authority=corpus-private-inventory-not-shared-cgm-presentation-contract",
        candidates.len()
    );
}

#[test]
fn cgm_selected_presentation_census_separates_ready_partial_and_unresolved_fill_pressure() {
    let source_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10");
    let mut solid_files = BTreeSet::new();
    let mut unresolved_colour_files = BTreeSet::new();
    let mut ready = Vec::new();
    let mut visible_edge = Vec::new();
    let mut unspecified_edge = Vec::new();
    let mut clipped = Vec::new();

    for case in cgm_cases() {
        let Ok(inspection) =
            inspect_binary_cgm_file(source_root.join(case.file_name), DecodeLimits::default())
        else {
            continue;
        };
        for picture in &inspection.pictures {
            let Some(extent) = picture.descriptor.vdc_extent else {
                continue;
            };
            for source in &picture.primitives {
                let Ok(primitive) = lower_primitive(source, extent) else {
                    continue;
                };
                if primitive.topology != CgmPrimitiveTopology::Closed
                    || primitive.presentation.fill != CgmFillIntent::SourceSolid
                {
                    continue;
                }
                solid_files.insert(case.file_name);
                let Some(_) = primitive.state.fill_color.as_ref().and_then(|color| {
                    primitive
                        .state
                        .normalize_explicit_color(&inspection.metafile, color)
                }) else {
                    unresolved_colour_files.insert(case.file_name);
                    continue;
                };
                let Ok(triangles) =
                    tessellate_general_fill_with_rule(&primitive.path, VectorFillRule::NonZero)
                else {
                    continue;
                };
                if triangles.is_empty()
                    || !triangles
                        .chunks_exact(3)
                        .all(|triangle| crate::geometry::triangle_area(triangle) > f32::EPSILON)
                {
                    continue;
                }
                let observation = (
                    case.file_name,
                    primitive.source_element,
                    triangles.len() / 3,
                );
                if primitive.controls.clip_rectangle.is_some() {
                    clipped.push(observation);
                } else {
                    match primitive.presentation.edge {
                        CgmEdgeIntent::SourceHidden => ready.push(observation),
                        CgmEdgeIntent::SourceVisible => visible_edge.push(observation),
                        CgmEdgeIntent::Unspecified => unspecified_edge.push(observation),
                        CgmEdgeIntent::NotApplicable => {
                            panic!("closed source-solid primitive must carry closed-edge intent")
                        }
                    }
                }
            }
        }
    }

    assert_eq!(
        ready
            .iter()
            .map(|(file, element, _)| (*file, *element))
            .collect::<Vec<_>>(),
        vec![
            ("INTSTL01.cgm", 42),
            ("INTSTL01.cgm", 45),
            ("INTSTL01.cgm", 48),
        ]
    );
    assert_eq!(
        visible_edge
            .iter()
            .map(|(file, element, _)| (*file, *element))
            .collect::<Vec<_>>(),
        vec![
            ("INTSTL01.cgm", 32),
            ("INTSTL01.cgm", 35),
            ("INTSTL01.cgm", 38),
            ("COLVAL01.cgm", 34),
            ("COLVAL01.cgm", 36),
            ("COLVAL01.cgm", 38),
            ("COLVAL01.cgm", 40),
            ("COLVAL01.cgm", 42),
            ("COLVAL01.cgm", 44),
        ]
    );
    assert_eq!(
        unspecified_edge
            .iter()
            .map(|(file, element, _)| (*file, *element))
            .collect::<Vec<_>>(),
        vec![
            ("COLRMD01.cgm", 31),
            ("COLTAB01.cgm", 34),
            ("COLTAB01.cgm", 36),
        ]
    );
    assert_eq!(solid_files.len(), 13);
    println!(
        "CGM selected presentation census: selected-files={}; solid-files={solid_files:?}; ready={ready:?}; visible-edge-partial={visible_edge:?}; unspecified-edge-partial={unspecified_edge:?}; clipped={clipped:?}; unresolved-colour-files={unresolved_colour_files:?}; authority=corpus-private-source-census-not-presentation-admission",
        cgm_cases().len()
    );
}

#[test]
fn cgm_three_file_partial_fill_profile_uses_only_resolved_fill_and_reports_missing_edges() {
    let source_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10");
    let profiles = [
        (
            "INTSTL01.cgm",
            BTreeSet::from([42, 45, 48]),
            CgmEdgeIntent::SourceHidden,
            None,
        ),
        (
            "COLVAL01.cgm",
            BTreeSet::from([34, 36, 38, 40, 42, 44]),
            CgmEdgeIntent::SourceVisible,
            Some("The source requests visible edges; this preview shows its solid fills only."),
        ),
        (
            "COLTAB01.cgm",
            BTreeSet::from([34, 36]),
            CgmEdgeIntent::Unspecified,
            Some("The source edge appearance is unresolved; this preview shows its solid fills only."),
        ),
    ];
    let mut observations = Vec::new();
    let mut total_triangles = 0usize;

    for (file_name, expected_elements, expected_edge, warning) in profiles {
        let inspection =
            inspect_binary_cgm_file(source_root.join(file_name), DecodeLimits::default())
                .unwrap_or_else(|error| panic!("{file_name} should remain inspectable: {error}"));
        let mut observed_elements = BTreeSet::new();
        let mut file_triangles = 0usize;
        for picture in &inspection.pictures {
            let extent = picture
                .descriptor
                .vdc_extent
                .unwrap_or_else(|| panic!("{file_name} must retain an explicit VDC extent"));
            for source in &picture.primitives {
                let Ok(primitive) = lower_primitive(source, extent) else {
                    continue;
                };
                if !expected_elements.contains(&primitive.source_element) {
                    continue;
                }
                assert_eq!(primitive.topology, CgmPrimitiveTopology::Closed);
                assert_eq!(primitive.presentation.fill, CgmFillIntent::SourceSolid);
                assert_eq!(primitive.presentation.edge, expected_edge);
                assert!(primitive.controls.clip_rectangle.is_none());
                assert!(primitive
                    .state
                    .fill_color
                    .as_ref()
                    .and_then(|color| primitive
                        .state
                        .normalize_explicit_color(&inspection.metafile, color))
                    .is_some());
                let triangles =
                    tessellate_general_fill_with_rule(&primitive.path, VectorFillRule::NonZero)
                        .unwrap_or_else(|error| {
                            panic!(
                                "{file_name} element {} should use generic nonzero fill: {error}",
                                primitive.source_element
                            )
                        });
                assert!(!triangles.is_empty());
                assert!(triangles
                    .chunks_exact(3)
                    .all(|triangle| crate::geometry::triangle_area(triangle) > f32::EPSILON));
                observed_elements.insert(primitive.source_element);
                file_triangles += triangles.len() / 3;
            }
        }
        assert_eq!(observed_elements, expected_elements);
        total_triangles += file_triangles;
        observations.push((file_name, file_triangles, warning));
    }

    assert_eq!(
        observations,
        vec![
            ("INTSTL01.cgm", 34, None),
            (
                "COLVAL01.cgm",
                12,
                Some(
                    "The source requests visible edges; this preview shows its solid fills only."
                )
            ),
            (
                "COLTAB01.cgm",
                4,
                Some(
                    "The source edge appearance is unresolved; this preview shows its solid fills only."
                )
            ),
        ]
    );
    assert_eq!(total_triangles, 50);
    println!(
        "CGM partial fill profile: files=3; primitives=11; triangles={total_triangles}; observations={observations:?}; clipping=excluded; edges=retained-as-warning-not-rendered; authority=corpus-private-partial-presentation-experiment-not-normal-cgm-mesh-output"
    );
}

#[test]
fn cgm_clipng04_default_on_control_reuses_only_generic_rectangle_clipping() {
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10/CLIPNG04.cgm");
    let inspection = inspect_binary_cgm_file(&fixture, DecodeLimits::default())
        .expect("CLIPNG04 should remain inspectable");
    let picture = inspection
        .pictures
        .first()
        .expect("CLIPNG04 should contain a picture");
    let primitive = picture
        .primitives
        .iter()
        .find(|primitive| primitive.source_element == 40)
        .expect("CLIPNG04 source element 40 is the subset-controlled rectangle");
    let lowered = lower_picture_primitives(picture)
        .expect("CLIPNG04 should remain vector-lowerable")
        .into_iter()
        .find(|primitive| primitive.source_element == 40)
        .expect("CLIPNG04 rectangle must lower to one generic path");

    let effective = primitive
        .controls
        .resolve_documented_default_on_clip_indicator();
    assert_eq!(effective.raw, None);
    assert_eq!(effective.effective, CgmClipIndicator::On);
    assert_eq!(
        effective.resolution,
        CgmClipIndicatorResolution::DocumentedDefaultOn
    );
    assert_eq!(
        lowered.presentation.edge,
        CgmEdgeIntent::SourceVisible,
        "C1 must retain the source-visible edge rather than borrowing P1's no-edge state"
    );

    let source_clip = primitive
        .controls
        .clip_rectangle
        .expect("C1 requires its explicit source rectangle");
    let extent = picture
        .descriptor
        .vdc_extent
        .expect("C1 requires a source VDC extent for generic-coordinate lowering");
    let first = extent
        .normalize(source_clip.first)
        .expect("first clip corner should normalize");
    let second = extent
        .normalize(source_clip.second)
        .expect("second clip corner should normalize");
    let min = [first[0].min(second[0]), first[1].min(second[1])];
    let max = [first[0].max(second[0]), first[1].max(second[1])];
    let clipped = clip_path_to_axis_aligned_rect(&lowered.path, min, max)
        .expect("C1 should use the existing generic rectangle helper");
    assert!(clipped.is_finite());
    let (bounds_min, bounds_max) = clipped.bounds().expect("clipped rectangle has bounds");
    assert!(bounds_min[0] >= min[0] - 1.0e-6);
    assert!(bounds_min[1] >= min[1] - 1.0e-6);
    assert!(bounds_max[0] <= max[0] + 1.0e-6);
    assert!(bounds_max[1] <= max[1] + 1.0e-6);
    assert!(
        bounds_min[0] > lowered.path.bounds().expect("source bounds").0[0],
        "the generic clip must visibly trim the source rectangle's left side"
    );

    let off_fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10/CLIPNG01.cgm");
    let off_inspection = inspect_binary_cgm_file(&off_fixture, DecodeLimits::default())
        .expect("CLIPNG01 should remain inspectable");
    let off_primitive = &off_inspection.pictures[0].primitives[0];
    let off_effective = off_primitive
        .controls
        .resolve_documented_default_on_clip_indicator();
    assert_eq!(off_effective.raw, Some(CgmClipIndicator::Off));
    assert_eq!(off_effective.effective, CgmClipIndicator::Off);
    assert_eq!(
        off_effective.resolution,
        CgmClipIndicatorResolution::Explicit
    );
    assert!(
        off_effective.effective != CgmClipIndicator::On,
        "C1 must not call the generic rectangle helper when CGM explicitly disables clipping"
    );
}

#[test]
fn cgm_clipng05_changing_source_snapshots_expose_the_open_path_clip_boundary() {
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10/CLIPNG05.cgm");
    let inspection = inspect_binary_cgm_file(&fixture, DecodeLimits::default())
        .expect("CLIPNG05 should remain inspectable");
    let picture = inspection
        .pictures
        .first()
        .expect("CLIPNG05 should contain a picture");
    let extent = picture
        .descriptor
        .vdc_extent
        .expect("CLIPNG05 requires a source VDC extent");
    let lowered =
        lower_picture_primitives(picture).expect("CLIPNG05 should remain vector-lowerable");

    for source_element in [32, 34] {
        let source = picture
            .primitives
            .iter()
            .find(|primitive| primitive.source_element == source_element)
            .unwrap_or_else(|| panic!("CLIPNG05 source element {source_element} is absent"));
        let path = lowered
            .iter()
            .find(|primitive| primitive.source_element == source_element)
            .unwrap_or_else(|| panic!("CLIPNG05 vector element {source_element} is absent"));
        let effective = source
            .controls
            .resolve_documented_default_on_clip_indicator();
        assert_eq!(effective.raw, None);
        assert_eq!(effective.effective, CgmClipIndicator::On);
        assert_eq!(
            effective.resolution,
            CgmClipIndicatorResolution::DocumentedDefaultOn
        );
        let clip = source.controls.clip_rectangle.unwrap_or_else(|| {
            panic!("CLIPNG05 source element {source_element} has no clip rectangle")
        });
        let first = extent
            .normalize(clip.first)
            .expect("first clip corner should normalize");
        let second = extent
            .normalize(clip.second)
            .expect("second clip corner should normalize");
        let min = [first[0].min(second[0]), first[1].min(second[1])];
        let max = [first[0].max(second[0]), first[1].max(second[1])];
        let error = clip_path_to_axis_aligned_rect(&path.path, min, max)
            .expect_err("the current generic clip helper is intentionally closed-contour only");
        assert_eq!(error, "convex clipping requires closed polygon contours");
    }
}

#[test]
fn cgm_semantic_control_artifacts_preserve_separate_source_and_derived_authority() {
    let root = write_cgm_semantic_control_artifacts()
        .expect("write independent CGM semantic control artifacts");
    let p1: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("p1-intstl01-explicit-no-edge-fill.json"))
            .expect("read P1 control artifact"),
    )
    .expect("parse P1 control artifact");
    assert_eq!(
        p1["control"],
        "P1-explicit-solid-resolved-colour-hidden-edge"
    );
    assert_eq!(p1["source_element"], 42);
    assert_eq!(p1["source_fill_rgb"], serde_json::json!([0.0, 1.0, 0.0]));
    assert_eq!(p1["source_edge"], "source-hidden");
    assert_eq!(p1["output_triangle_count"], 2);
    assert!(p1["exclusions"]
        .as_array()
        .expect("P1 exclusions")
        .iter()
        .any(|value| value == "no-clipping"));

    let c1: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("c1-clipng04-default-on-rectangle-clip.json"))
            .expect("read C1 control artifact"),
    )
    .expect("parse C1 control artifact");
    assert_eq!(c1["control"], "C1-documented-default-on-subset-rectangle");
    assert_eq!(c1["source_element"], 40);
    assert!(c1["raw_clip_indicator"].is_null());
    assert_eq!(c1["effective_clip_indicator"], "on");
    assert_eq!(c1["clip_resolution"], "documented-default-on");
    assert!(c1["output_triangle_count"].is_null());
    assert!(c1["exclusions"]
        .as_array()
        .expect("C1 exclusions")
        .iter()
        .any(|value| value == "no-composite-CGM-presentation-result"));
}

#[test]
fn admitted_cgm_vector_cases_preserve_structural_geometry_and_source_identity() {
    for case in cgm_cases()
        .iter()
        .copied()
        .filter(|case| case.expectation == CgmExpectation::VectorPass)
    {
        let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10")
            .join(case.file_name);
        let inspection = inspect_binary_cgm_file(&fixture, DecodeLimits::default())
            .unwrap_or_else(|error| panic!("{} should inspect: {error}", case.file_name));
        let picture = inspection
            .pictures
            .first()
            .unwrap_or_else(|| panic!("{} should contain a picture", case.file_name));
        let primitives = lower_picture_primitives(picture)
            .unwrap_or_else(|error| panic!("{} should lower: {error}", case.file_name));

        assert!(
            !primitives.is_empty(),
            "{} must retain at least one admitted source primitive",
            case.file_name
        );
        for primitive in primitives {
            let source = inspection
                .elements
                .get(primitive.source_element)
                .unwrap_or_else(|| panic!("{} lowered an unknown source element", case.file_name));
            assert_eq!(source.source_offset, primitive.source_offset);
            assert_eq!(source.support, ElementSupport::Primitive);
            assert!(primitive.path.is_finite());
            assert!(primitive.path.bounds().is_some());
            assert!(!primitive.path.contours.is_empty());

            for contour in &primitive.path.contours {
                match primitive.topology {
                    CgmPrimitiveTopology::Open => {
                        assert!(!contour.closed);
                        assert!(contour.points.len() >= 2);
                    }
                    CgmPrimitiveTopology::Closed => {
                        assert!(contour.closed);
                        assert!(contour.points.len() >= 3);
                    }
                }
                assert!(contour
                    .points
                    .iter()
                    .all(|point| point[0].is_finite() && point[1].is_finite()));
            }
        }
    }
}

#[test]
fn cgm_polybezier_artifact_preserves_source_records_and_open_vector_output() {
    let cases = [
        ("cgm/webcgm/polybezier-discontinuous-vector", Some(8)),
        ("cgm/webcgm/polybezier-continuity-comparison-vector", None),
    ];

    for (case_id, expected_count) in cases {
        let case = cgm_cases()
            .iter()
            .copied()
            .find(|case| case.id == case_id)
            .expect("polybezier vector case should be registered");
        let root = crate::write_cgm_artifacts(case).expect("write polybezier source artifacts");
        let artifact: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("cgm.json")).expect("read polybezier artifact"),
        )
        .expect("parse polybezier artifact");

        let records = artifact["primitives"]
            .as_array()
            .expect("polybezier source artifact should preserve primitives")
            .iter()
            .filter(|primitive| primitive["kind"]["kind"] == "poly-bezier")
            .collect::<Vec<_>>();
        if let Some(expected_count) = expected_count {
            assert_eq!(records.len(), expected_count);
        } else {
            assert!(
                records.len() > 1,
                "comparison fixture should retain multiple source records"
            );
        }
        assert!(records.iter().all(|record| {
            record["kind"]["continuity"].is_number()
                && record["kind"]["points"]
                    .as_array()
                    .is_some_and(|points| !points.is_empty())
        }));
        let vector: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("vector.json"))
                .expect("read polybezier vector artifact"),
        )
        .expect("parse polybezier vector artifact");
        assert!(vector["contours"]
            .as_array()
            .is_some_and(|contours| !contours.is_empty()));
        assert!(!root.join("mesh.json").exists());
    }
}

#[test]
fn cgm_polymarker_artifact_retains_source_identity_without_vector_output() {
    let case = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/polymarker-source-boundary")
        .expect("polymarker source-boundary case should be registered");
    let root = crate::write_cgm_artifacts(case).expect("write polymarker source artifacts");
    let artifact: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("cgm.json")).expect("read polymarker artifact"),
    )
    .expect("parse polymarker artifact");

    assert!(artifact["primitives"]
        .as_array()
        .expect("polymarker artifact should preserve primitive records")
        .iter()
        .any(|primitive| primitive["kind"]["kind"] == "polymarker"));
    assert!(!root.join("vector.json").exists());
    assert!(!root.join("vector-fingerprint.json").exists());
}

#[test]
fn cgm_color_extent_case_reports_declared_source_range_without_paint_conversion() {
    let case = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/color-value-extent")
        .expect("color value extent case should be registered");
    let report = run_cgm_case(case);

    assert!(report.passed(), "{report:#?}");
    assert!(report.stages[0]
        .summary
        .contains("direct-color-extent=true"));
    assert_eq!(report.stages[1].stage, CorpusStage::Vector);
    assert!(report.stages[1]
        .summary
        .contains("source-solid-fill-primitives="));
}

#[test]
fn cgm_source_only_cases_preserve_inventory_and_vdc_evidence() {
    let inventory = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/element-inventory")
        .expect("element inventory case should be registered");
    let inventory_report = run_cgm_case(inventory);
    assert!(inventory_report.passed(), "{inventory_report:#?}");
    assert_eq!(inventory_report.stages.len(), 1);
    assert!(inventory_report.stages[0].summary.contains("elements="));

    let vdc_extent = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/vdc-extent")
        .expect("VDC extent case should be registered");
    let extent_report = run_cgm_case(vdc_extent);
    assert!(extent_report.passed(), "{extent_report:#?}");
    assert_eq!(extent_report.stages.len(), 1);
    assert!(extent_report.stages[0]
        .summary
        .contains("vdc-extent-pictures=1"));
    assert!(extent_report.stages[0]
        .summary
        .contains("metric-scaling-pictures=1"));
}

#[test]
fn cgm_non_vector_cases_write_source_artifacts_without_fabricating_vectors() {
    let source_only = cgm_cases()[0];
    let source_root = crate::write_cgm_artifacts(source_only).expect("write source-only artifacts");
    assert!(source_root.join("source.cgm").is_file());
    assert!(source_root.join("cgm.json").is_file());
    assert!(source_root.join("graph.json").is_file());
    assert!(!source_root.join("vector.json").exists());
    assert!(!source_root.join("vector-fingerprint.json").exists());

    let polygon_set = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/polygon-set")
        .expect("polygon-set case should be registered");
    let polygon_root =
        crate::write_cgm_artifacts(polygon_set).expect("write expected-boundary source artifacts");
    assert!(!polygon_root.join("vector.json").exists());
    assert!(!polygon_root.join("vector-fingerprint.json").exists());
    let graph = std::fs::read_to_string(polygon_root.join("graph.json"))
        .expect("read expected-boundary graph artifact");
    assert!(graph.contains("expected-failure"));
    assert!(graph.contains("not-produced"));
}

#[test]
fn cgm_real_vdc_case_writes_decoded_and_vector_evidence() {
    let real_vdc = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/real-vdc-fixed32-vector")
        .expect("real VDC vector case should be registered");
    let root = crate::write_cgm_artifacts(real_vdc).expect("write real VDC vector artifacts");

    assert!(root.join("source.cgm").is_file());
    assert!(root.join("cgm.json").is_file());
    assert!(root.join("graph.json").is_file());
    assert!(root.join("vector.json").is_file());
    assert!(root.join("vector-fingerprint.json").is_file());

    let graph =
        std::fs::read_to_string(root.join("graph.json")).expect("read real VDC graph artifact");
    assert!(graph.contains("\"stage\": \"vector\""));
    assert!(graph.contains("\"status\": \"ready\""));
}

#[test]
fn cgm_vector_artifacts_emit_repeatable_structural_fingerprints() {
    let case = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/circle")
        .expect("circle case should be registered");

    let root = crate::write_cgm_artifacts(case).expect("write first CGM vector artifacts");
    let first = std::fs::read_to_string(root.join("vector-fingerprint.json"))
        .expect("read first CGM vector fingerprint");
    crate::write_cgm_artifacts(case).expect("write second CGM vector artifacts");
    let second = std::fs::read_to_string(root.join("vector-fingerprint.json"))
        .expect("read second CGM vector fingerprint");

    assert_eq!(
        first, second,
        "CGM vector artifact fingerprint must be repeatable"
    );
    assert!(first.contains("canonical_path_hash"));
}

#[test]
fn cgm_source_only_artifact_writing_clears_stale_downstream_evidence() {
    let source_only = cgm_cases()[0];
    let root = std::path::PathBuf::from("target/presentation-geometry-corpus")
        .join("test-stale-source-only-artifacts");
    std::fs::create_dir_all(&root).expect("create source-only artifact directory");
    for file_name in [
        "vector.json",
        "vector-fingerprint.json",
        "mesh.json",
        "mesh-fingerprint.json",
        "mesh.svg",
        "image-fingerprint.json",
        "image.png",
    ] {
        std::fs::write(root.join(file_name), "stale")
            .unwrap_or_else(|error| panic!("seed stale {file_name}: {error}"));
    }

    let root = crate::cgm_artifacts::write_cgm_artifacts_at_root(source_only, root)
        .expect("write isolated source-only CGM artifacts");
    assert!(!root.join("vector.json").exists());
    assert!(!root.join("vector-fingerprint.json").exists());
    assert!(!root.join("mesh.json").exists());
    assert!(!root.join("mesh-fingerprint.json").exists());
    assert!(!root.join("mesh.svg").exists());
    assert!(!root.join("image-fingerprint.json").exists());
    assert!(!root.join("image.png").exists());
}

#[test]
fn cgm_vector_artifact_writing_clears_stale_mesh_evidence() {
    let vector_case = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/interior-style")
        .expect("interior-style case should be registered");
    let root = std::path::PathBuf::from("target/presentation-geometry-corpus")
        .join("test-stale-vector-artifacts");
    std::fs::create_dir_all(&root).expect("create vector artifact directory");
    for file_name in ["mesh.json", "mesh-fingerprint.json", "mesh.svg"] {
        std::fs::write(root.join(file_name), "stale")
            .unwrap_or_else(|error| panic!("seed stale {file_name}: {error}"));
    }

    let root = crate::cgm_artifacts::write_cgm_artifacts_at_root(vector_case, root)
        .expect("write isolated CGM vector artifacts");
    assert!(root.join("vector.json").is_file());
    assert!(root.join("vector-fingerprint.json").is_file());
    assert!(!root.join("mesh.json").exists());
    assert!(!root.join("mesh-fingerprint.json").exists());
    assert!(!root.join("mesh.svg").exists());
}

#[test]
fn cgm_polygon_set_is_an_explicit_expected_vector_boundary() {
    let polygon_set = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/polygon-set")
        .expect("polygon-set case should be registered");
    let report = run_cgm_case(polygon_set);

    assert!(report.passed(), "{report:#?}");
    assert_eq!(report.stages[1].status, StageStatus::ExpectedFailure);
    assert!(report.stages[1]
        .summary
        .contains("polygon-set point/flag topology"));
}

#[test]
fn cgm_runner_source_stage_reports_state_and_clip_observations() {
    let direct_color = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/direct-colors")
        .expect("direct-color case should be registered");
    let direct_report = run_cgm_case(direct_color);
    assert!(direct_report.stages[0]
        .summary
        .contains("stateful-primitives=1"));

    let clipping = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/clip-controls")
        .expect("clip-control case should be registered");
    let clip_report = run_cgm_case(clipping);
    assert!(clip_report.stages[0]
        .summary
        .contains("clip-rectangle-primitives=10"));
}

#[test]
fn cgm_artifacts_preserve_source_and_vector_evidence() {
    let rectangle = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/rectangle")
        .expect("rectangle vector case should be registered");
    let root = crate::write_cgm_artifacts(rectangle).expect("write CGM artifacts");

    for artifact in [
        "source.cgm",
        "cgm.json",
        "vector.json",
        "vector-fingerprint.json",
        "graph.json",
    ] {
        assert!(root.join(artifact).is_file(), "missing {artifact}");
    }

    let graph = std::fs::read_to_string(root.join("graph.json")).expect("read graph artifact");
    assert!(graph.contains("expected-failure"));
    assert!(graph.contains("vector.json"));

    let cgm = std::fs::read_to_string(root.join("cgm.json")).expect("read CGM artifact");
    let cgm: serde_json::Value = serde_json::from_str(&cgm).expect("parse CGM artifact");
    let primitives = cgm["primitives"]
        .as_array()
        .expect("CGM artifact should retain primitive source snapshots");
    assert_eq!(
        primitives.len(),
        cgm["primitive_count"]
            .as_u64()
            .expect("CGM artifact should declare a primitive count") as usize
    );
    let attribute_count = cgm["attribute_count"]
        .as_u64()
        .expect("CGM artifact should declare an attribute count");
    assert!(primitives.iter().all(|primitive| {
        primitive["attribute_count"]
            .as_u64()
            .is_some_and(|count| count <= attribute_count)
            && primitive.get("state").is_some()
            && primitive.get("controls").is_some()
    }));
}

#[test]
fn cgm_source_artifacts_preserve_state_oriented_fixture_evidence() {
    let direct_color = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/direct-colors")
        .expect("direct-color case should be registered");
    let direct_root =
        crate::write_cgm_artifacts(direct_color).expect("write direct-color artifacts");
    let direct: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(direct_root.join("cgm.json")).expect("read direct-color artifact"),
    )
    .expect("parse direct-color artifact");
    assert!(direct["primitives"].as_array().is_some_and(|primitives| {
        primitives.iter().any(|primitive| {
            primitive["state"]["line_color"]["kind"] == "direct"
                || primitive["state"]["fill_color"]["kind"] == "direct"
        })
    }));
    assert!(direct["resolved_source_colors"]
        .as_array()
        .is_some_and(|records| records.iter().any(|record| {
            record["line_rgb"] == serde_json::json!([1.0, 1.0, 0.0])
                && record["fill_rgb"] == serde_json::json!([1.0, 0.0, 1.0])
        })));

    let color_extent = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/color-value-extent")
        .expect("color-value-extent case should be registered");
    let color_extent_root =
        crate::write_cgm_artifacts(color_extent).expect("write color-value-extent artifacts");
    let color_extent: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(color_extent_root.join("cgm.json"))
            .expect("read color-value-extent artifact"),
    )
    .expect("parse color-value-extent artifact");
    assert_eq!(
        color_extent["metafile_descriptor"]["color_value_extent"]["minimum"],
        serde_json::json!([0, 0, 0])
    );
    assert_eq!(
        color_extent["metafile_descriptor"]["color_value_extent"]["maximum"],
        serde_json::json!([100, 100, 100])
    );

    let interior_style = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/interior-style")
        .expect("interior-style case should be registered");
    let interior_root =
        crate::write_cgm_artifacts(interior_style).expect("write interior-style artifacts");
    let interior: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(interior_root.join("cgm.json"))
            .expect("read interior-style artifact"),
    )
    .expect("parse interior-style artifact");
    assert!(interior["resolved_source_colors"]
        .as_array()
        .is_some_and(|records| records.iter().any(|record| {
            record["fill_rgb"] == serde_json::json!([0.0, 0.0, 0.0])
                && record["edge_rgb"] == serde_json::json!([1.0, 0.0, 0.0])
        })));
    assert!(interior["primitives"].as_array().is_some_and(|primitives| {
        primitives
            .iter()
            .any(|primitive| primitive["state"]["color_table"]["1"] == serde_json::json!([0, 0, 0]))
    }));
    assert!(interior["solid_fill_candidates"]
        .as_array()
        .is_some_and(|candidates| candidates
            .iter()
            .any(|candidate| { candidate["fill_rgb"] == serde_json::json!([0.0, 0.0, 0.0]) })));

    let defaults_replacement = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/multiple-metafile-defaults-replacement-source-boundary")
        .expect("defaults-replacement case should be registered");
    let defaults_replacement_root = crate::write_cgm_artifacts(defaults_replacement)
        .expect("write defaults-replacement artifacts");
    let defaults_replacement: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(defaults_replacement_root.join("cgm.json"))
            .expect("read defaults-replacement artifact"),
    )
    .expect("parse defaults-replacement artifact");
    let replacements = defaults_replacement["metafile_defaults_replacements"]
        .as_array()
        .expect("CGM artifact should retain defaults-replacement source records");
    assert_eq!(replacements.len(), 2);
    assert!(replacements.iter().all(|record| {
        record["source_element"].as_u64().is_some()
            && record["source_offset"].as_u64().is_some()
            && record["parameters"]
                .as_array()
                .is_some_and(|parameters| !parameters.is_empty())
            && record["embedded_elements"]
                .as_array()
                .is_some_and(|elements| !elements.is_empty())
    }));
    assert!(replacements.iter().all(|record| {
        record["embedded_elements"]
            .as_array()
            .is_some_and(|elements| {
                elements.iter().all(|element| {
                    element["payload_offset"].as_u64().is_some()
                        && element["encoded_length"]
                            .as_u64()
                            .is_some_and(|length| length > 0)
                        && element["parameter_length"].as_u64().is_some()
                        && element["class"].as_u64().is_some()
                        && element["id"].as_u64().is_some()
                })
            })
    }));
    assert_eq!(
        replacements[0]["embedded_elements"]
            .as_array()
            .expect("first replacement inventory should be an array")
            .len(),
        17
    );
    assert_eq!(
        replacements[1]["embedded_elements"]
            .as_array()
            .expect("second replacement inventory should be an array")
            .len(),
        16
    );
    assert_eq!(
        replacements[0]["embedded_elements"][16],
        serde_json::json!({
            "payload_offset": 144,
            "encoded_length": 3,
            "parameter_length": 1,
            "class": 5,
            "id": 29,
        })
    );

    let pattern_interior_style = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/pattern-interior-style-source-boundary")
        .expect("pattern-interior-style source-boundary case should be registered");
    let pattern_root = crate::write_cgm_artifacts(pattern_interior_style)
        .expect("write pattern-interior-style source artifacts");
    let pattern: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(pattern_root.join("cgm.json"))
            .expect("read pattern-interior-style source artifact"),
    )
    .expect("parse pattern-interior-style source artifact");
    assert!(pattern["primitives"].as_array().is_some_and(|primitives| {
        primitives.iter().any(|primitive| {
            primitive["state"]["interior_style"]
                == serde_json::json!({ "kind": "other", "value": 2 })
                && primitive["state"]["pattern_index"].is_number()
        })
    }));
    assert!(
        !pattern_root.join("vector.json").exists() && !pattern_root.join("mesh.json").exists(),
        "pattern source state must not manufacture a generic pattern or mesh realization"
    );
    let clipping = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/clip-controls")
        .expect("clip-control case should be registered");
    let clip_root = crate::write_cgm_artifacts(clipping).expect("write clip-control artifacts");
    let clip: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(clip_root.join("cgm.json")).expect("read clip-control artifact"),
    )
    .expect("parse clip-control artifact");
    assert!(clip["primitives"].as_array().is_some_and(|primitives| {
        primitives.iter().all(|primitive| {
            primitive["controls"]["clip_rectangle"].is_object()
                && primitive["controls"]["clip_indicator"] == "off"
        })
    }));

    let additional_clipping = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/additional-clip-controls")
        .expect("additional clip-control case should be registered");
    let additional_root =
        crate::write_cgm_artifacts(additional_clipping).expect("write additional clip artifacts");
    let additional: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(additional_root.join("cgm.json"))
            .expect("read additional clip-control artifact"),
    )
    .expect("parse additional clip-control artifact");
    assert!(additional["primitives"]
        .as_array()
        .is_some_and(|primitives| {
            primitives.iter().all(|primitive| {
                primitive["controls"]["clip_rectangle"].is_object()
                    && primitive["controls"]["clip_indicator"] != "on"
            })
        }));

    let append_text = cgm_cases()
        .iter()
        .copied()
        .find(|case| case.id == "cgm/webcgm/append-text-boundary")
        .expect("append-text source-boundary case should be registered");
    let append_root = crate::write_cgm_artifacts(append_text)
        .expect("write append-text source-boundary artifacts");
    let append: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(append_root.join("cgm.json"))
            .expect("read append-text source-boundary artifact"),
    )
    .expect("parse append-text source-boundary artifact");
    assert_eq!(append["text_record_count"].as_u64(), Some(12));
    assert!(append["text_records"].as_array().is_some_and(|records| {
        records
            .iter()
            .any(|record| record["kind"]["kind"] == "append" && record["kind"]["text"] == " gjhi")
    }));
    assert!(
        !append["diagnostics"].as_array().is_some_and(|diagnostics| {
            diagnostics.iter().any(|diagnostic| {
                diagnostic["class"] == 4 && (diagnostic["id"] == 5 || diagnostic["id"] == 6)
            })
        })
    );

    // Text state is source evidence only. These fixtures must retain the
    // declared state on their text records without growing layout, glyph, or
    // renderer artifacts as an accidental side effect.
    for (case_id, state_field) in [
        ("cgm/webcgm/character-height-text-state", "character_height"),
        (
            "cgm/webcgm/character-orientation-text-state",
            "character_orientation",
        ),
        ("cgm/webcgm/text-alignment-state", "text_alignment"),
        (
            "cgm/webcgm/character-spacing-text-state",
            "character_spacing",
        ),
        ("cgm/webcgm/text-path-state", "text_path"),
    ] {
        let case = cgm_cases()
            .iter()
            .copied()
            .find(|case| case.id == case_id)
            .expect("text-state source-boundary case should be registered");
        let root = crate::write_cgm_artifacts(case).expect("write text-state artifacts");
        let artifact: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("cgm.json"))
                .expect("read text-state source artifact"),
        )
        .expect("parse text-state source artifact");
        assert!(artifact["text_record_count"]
            .as_u64()
            .is_some_and(|count| count > 0));
        assert!(artifact["text_records"].as_array().is_some_and(|records| {
            records
                .iter()
                .any(|record| !record["state"][state_field].is_null())
        }));
        assert!(
            !root.join("vector.json").exists() && !root.join("mesh.json").exists(),
            "{case_id} must remain source-only while text layout is deferred"
        );
    }

    {
        let case_id = "cgm/webcgm/cell-array-boundary";
        let case = cgm_cases()
            .iter()
            .copied()
            .find(|case| case.id == case_id)
            .expect("deferred source-boundary case should be registered");
        let root = crate::write_cgm_artifacts(case).expect("write source-boundary artifacts");
        let artifact: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("cgm.json")).expect("read source-boundary artifact"),
        )
        .expect("parse source-boundary artifact");
        assert_eq!(artifact["cell_array_count"].as_u64(), Some(1));
        let cell_arrays = artifact["cell_arrays"]
            .as_array()
            .expect("source-boundary artifact should preserve cell-array headers");
        assert!(cell_arrays.iter().any(|record| {
            record["dimensions"] == serde_json::json!([2, 2]) && record["payload_bytes"] == 12
        }));
        let diagnostics = artifact["diagnostics"]
            .as_array()
            .expect("source-boundary artifact should retain diagnostics");
        assert_eq!(
            artifact["diagnostic_count"].as_u64(),
            Some(diagnostics.len() as u64)
        );
        assert!(!diagnostics
            .iter()
            .any(|diagnostic| diagnostic["class"] == 4 && diagnostic["id"] == 9));
        let grouped_count = artifact["deferred_features"]
            .as_array()
            .expect("source-boundary artifact should summarize deferred features")
            .iter()
            .map(|feature| {
                feature["count"]
                    .as_u64()
                    .expect("group count should be numeric")
            })
            .sum::<u64>();
        assert_eq!(grouped_count, diagnostics.len() as u64);
    }
}

#[test]
fn producer_stage_selection_is_explicit() {
    assert_eq!(
        CorpusCase::Glyph(glyph_cases()[0]).selected_stages(),
        &GLYPH_STAGES
    );
    assert_eq!(
        CorpusCase::Svg(svg_cases()[0]).selected_stages(),
        &SVG_STAGES
    );
    assert_eq!(
        CorpusCase::SyntheticSvg(synthetic_svg_cases()[0]).selected_stages(),
        &SVG_STAGES
    );
    assert_eq!(
        CorpusCase::W3cSvg(w3c_svg_cases()[0]).selected_stages(),
        &SVG_STAGES
    );
    assert_eq!(
        CorpusCase::Cgm(cgm_cases()[0]).selected_stages(),
        &CGM_SOURCE_STAGES
    );
    assert_eq!(
        CorpusCase::Cgm(
            cgm_cases()
                .iter()
                .copied()
                .find(|case| case.id == "cgm/webcgm/polyline")
                .expect("polyline case should remain registered"),
        )
        .selected_stages(),
        &CGM_STAGES
    );
}

#[test]
fn xml_stage_retains_parser_neutral_document_evidence() {
    let inspection = inspect_xml_stage(
        "<?xml version=\"1.0\"?><svg><!-- note --><path d=\"M 0 0\"/></svg>",
        XmlSourceId::new(77),
    )
    .expect("valid XML should produce stage evidence");
    assert_eq!(inspection.evidence.start_elements, 2);
    assert_eq!(inspection.evidence.end_elements, 2);
    assert_eq!(inspection.evidence.comments, 1);
    // XML declarations are handled by the parser profile, rather than
    // retained as ordinary processing-instruction document nodes.
    assert_eq!(inspection.evidence.processing_instructions, 0);
    assert_eq!(inspection.evidence.document_roots, 1);
    assert!(inspection.evidence.has_document_element);
    assert_eq!(inspection.events.len(), inspection.evidence.event_count);
}
