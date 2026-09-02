use std::{collections::BTreeSet, path::PathBuf};

use cgm_corpus::{
    cgm_element_name, inspect_binary_cgm_file, lower_picture_primitives, lower_primitive,
    parameter_bytes, summarize_diagnostics, CgmArcClosure, CgmAttributeValue, CgmClipIndicator,
    CgmClipIndicatorResolution, CgmColor, CgmColorSelectionMode, CgmColorValueExtent,
    CgmEdgeIntent, CgmFillIntent, CgmInspection, CgmInteriorStyle, CgmInteriorStyleResolution,
    CgmPolygonSetEdgeFlag, CgmPrimitiveKind, CgmPrimitiveTopology, CgmRealPrecision,
    CgmScalingMode, CgmSpecificationMode, CgmStrokeIntent, CgmTextRecordKind, CgmVdcExtent,
    DecodeLimits, DelimiterElement, ElementSupport,
};

const SELECTED_CASES: &[&str] = &[
    "ALLELM01.cgm",
    "VDCEXT01.cgm",
    "VDCEXT05.cgm",
    "POLYLN01.cgm",
    "POLYGN01.cgm",
    "POLYGN02.cgm",
    "POLYGN03.cgm",
    "RCTNGL01.cgm",
    "CIRCLE01.cgm",
    "ELLIPS01.cgm",
    "ELLIPS02.cgm",
    "ELLIPS03.cgm",
    "LINSTL02.cgm",
    "LINSTL06.cgm",
    "LINCOL01.cgm",
    "REALPR01.cgm",
    "edgstl01.cgm",
    "EDGCOL01.cgm",
    "CRARCC02.cgm",
    "CIRARC01.cgm",
    "CRARCC01.cgm",
    "ELLARC01.cgm",
    "ELLARC02.cgm",
    "ELARCC01.cgm",
    "CRARC301.cgm",
    "CRARC302.cgm",
    "CRARC303.cgm",
    "CRAR3C01.cgm",
    "DPLYLN01.cgm",
    "POLYMK01.cgm",
    "PLGSET01.cgm",
    "PLGSET02.cgm",
    "INTSTL01.cgm",
    "INTSTL04.cgm",
    "INTSTL05.cgm",
    "PATTBL01.cgm",
    "PATTBL02.cgm",
    "INTSTL06.cgm",
    "INTSTL03.cgm",
    "INTSTL02.cgm",
    "BGCOLR04.cgm",
    "SPECMD03.cgm",
    "SPECMD05.cgm",
    "COLTAB01.cgm",
    "SCLMOD01.cgm",
    "DEFVAL01.cgm",
    "MDRTST01.cgm",
    "MDRTST02.cgm",
    "LINCAP01.cgm",
    "LINCAP02.cgm",
    "LNJOIN01.cgm",
    "MITRLM01.cgm",
    "CLIPNG01.cgm",
    "CLIPNG02.cgm",
    "CLIPNG03.cgm",
    "CLIPNG04.cgm",
    "CLIPNG05.cgm",
    "APNTXT01.cgm",
    "CHRHGT01.cgm",
    "CHRORI01.cgm",
    "TXTALN01.cgm",
    "CHRSPA01.cgm",
    "TXTPTH01.cgm",
    "CELARY01.cgm",
    "COLRMD01.cgm",
    "COLRMD02.cgm",
    "COLVAL01.cgm",
    "POLYBZ01.cgm",
    "polybz02.cgm",
    "POLYBZ04.cgm",
];

#[test]
fn deferred_cgm_element_names_remain_provider_owned_and_conservative() {
    assert_eq!(cgm_element_name(4, 2), "CGM disjoint polyline primitive");
    assert_eq!(cgm_element_name(3, 1), "CGM VDC integer precision");
    assert_eq!(cgm_element_name(4, 3), "CGM polymarker primitive");
    assert_eq!(cgm_element_name(4, 4), "CGM text primitive");
    assert_eq!(cgm_element_name(4, 5), "CGM text primitive");
    assert_eq!(cgm_element_name(4, 6), "CGM append text primitive");
    assert_eq!(cgm_element_name(4, 9), "CGM cell array raster primitive");
    assert_eq!(cgm_element_name(4, 26), "CGM polybezier primitive");
    assert_eq!(cgm_element_name(5, 12), "CGM character expansion factor");
    assert_eq!(cgm_element_name(5, 14), "CGM text color");
    assert_eq!(cgm_element_name(5, 42), "CGM mitre limit");
    assert_eq!(cgm_element_name(5, 45), "CGM edge join");
    assert_eq!(cgm_element_name(9, 99), "CGM class 9 element 99");
}

#[test]
fn selected_mitre_limit_fixture_preserves_encoded_source_state() {
    let inspection = inspect_binary_cgm_file(fixture("MITRLM01.cgm"), DecodeLimits::default())
        .expect("MITRLM01 should inspect without interpreting mitre limits");
    let picture = inspection
        .pictures
        .first()
        .expect("MITRLM01 should contain one picture");
    let attributes = picture
        .attributes
        .iter()
        .filter_map(|attribute| match &attribute.value {
            CgmAttributeValue::MitreLimit { bytes } => Some(bytes),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert_eq!(attributes.len(), 1, "fixture has one mitre-limit mutation");
    assert_eq!(attributes[0].as_slice(), [0, 2]);
    assert!(
        picture
            .primitives
            .iter()
            .any(|primitive| primitive.state.mitre_limit.is_some()),
        "later primitives should snapshot active encoded mitre-limit state"
    );
}

#[test]
fn closed_circular_arc_fixture_preserves_chord_and_pie_source_selectors() {
    let inspection = inspect_binary_cgm_file(fixture("CRARCC01.cgm"), DecodeLimits::default())
        .expect("closed circular-arc fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("CRARCC01 should contain one picture");
    let closures = picture
        .primitives
        .iter()
        .filter_map(|primitive| match primitive.kind {
            CgmPrimitiveKind::CircularArcClose { closure, .. } => Some(closure),
            _ => None,
        })
        .collect::<BTreeSet<_>>();

    assert_eq!(
        closures,
        BTreeSet::from([CgmArcClosure::Chord, CgmArcClosure::Pie])
    );
}

#[test]
fn closed_circular_arc_comparison_fixture_preserves_chord_topology() {
    let inspection = inspect_binary_cgm_file(fixture("CRARCC02.cgm"), DecodeLimits::default())
        .expect("closed circular-arc comparison fixture should inspect");
    let lowered = lower_picture_primitives(&inspection.pictures[0])
        .expect("closed circular-arc comparison fixture should lower");
    assert!(lowered.iter().any(|primitive| {
        primitive.topology == CgmPrimitiveTopology::Closed && primitive.path.is_finite()
    }));
}

#[test]
fn closed_circular_arc_lowering_keeps_chord_and_pie_topology_distinct() {
    let inspection = inspect_binary_cgm_file(fixture("CRARCC01.cgm"), DecodeLimits::default())
        .expect("closed circular-arc fixture should inspect");
    let source = inspection
        .pictures
        .first()
        .expect("CRARCC01 should contain one picture");
    let lowered = lower_picture_primitives(source)
        .expect("closed circular arcs should lower through the existing vector boundary");
    let source_closures = source
        .primitives
        .iter()
        .filter_map(|primitive| match primitive.kind {
            CgmPrimitiveKind::CircularArcClose { closure, .. } => {
                Some((primitive.source_element, closure))
            }
            _ => None,
        })
        .collect::<Vec<_>>();

    let mut chord_points = Vec::new();
    let mut pie_points = Vec::new();
    for (source_element, closure) in source_closures {
        let primitive = lowered
            .iter()
            .find(|primitive| primitive.source_element == source_element)
            .expect("every selected closed arc must have one lowered counterpart");
        let contour = primitive
            .path
            .contours
            .first()
            .expect("each closed arc must lower to one contour");
        assert!(contour.closed);
        assert!(primitive.path.is_finite());
        match closure {
            CgmArcClosure::Chord => chord_points.push(contour.points.len()),
            CgmArcClosure::Pie => pie_points.push(contour.points.len()),
        }
    }
    assert!(!chord_points.is_empty());
    assert!(!pie_points.is_empty());
    assert!(
        pie_points
            .iter()
            .all(|pie| chord_points.iter().any(|chord| pie == &(chord + 1))),
        "each pie contour must append its source center beyond the corresponding arc samples"
    );
}

#[test]
fn closed_elliptical_arc_fixture_preserves_chord_and_pie_source_selectors() {
    let inspection = inspect_binary_cgm_file(fixture("ELARCC01.cgm"), DecodeLimits::default())
        .expect("closed elliptical-arc fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("ELARCC01 should contain one picture");
    let closures = picture
        .primitives
        .iter()
        .filter_map(|primitive| match primitive.kind {
            CgmPrimitiveKind::EllipticalArcClose { closure, .. } => Some(closure),
            _ => None,
        })
        .collect::<BTreeSet<_>>();

    assert_eq!(
        closures,
        BTreeSet::from([CgmArcClosure::Chord, CgmArcClosure::Pie])
    );
}

#[test]
fn closed_elliptical_arc_lowering_keeps_chord_and_pie_topology_distinct() {
    let inspection = inspect_binary_cgm_file(fixture("ELARCC01.cgm"), DecodeLimits::default())
        .expect("closed elliptical-arc fixture should inspect");
    let source = inspection
        .pictures
        .first()
        .expect("ELARCC01 should contain one picture");
    let lowered = lower_picture_primitives(source)
        .expect("closed elliptical arcs should lower through the existing vector boundary");
    let source_closures = source
        .primitives
        .iter()
        .filter_map(|primitive| match primitive.kind {
            CgmPrimitiveKind::EllipticalArcClose { closure, .. } => {
                Some((primitive.source_element, closure))
            }
            _ => None,
        })
        .collect::<Vec<_>>();

    let mut chord_points = Vec::new();
    let mut pie_points = Vec::new();
    for (source_element, closure) in source_closures {
        let primitive = lowered
            .iter()
            .find(|primitive| primitive.source_element == source_element)
            .expect("every selected closed arc must have one lowered counterpart");
        let contour = primitive
            .path
            .contours
            .first()
            .expect("each closed arc must lower to one contour");
        assert!(contour.closed);
        assert!(primitive.path.is_finite());
        match closure {
            CgmArcClosure::Chord => chord_points.push(contour.points.len()),
            CgmArcClosure::Pie => pie_points.push(contour.points.len()),
        }
    }
    assert!(!chord_points.is_empty());
    assert!(!pie_points.is_empty());
    assert!(
        pie_points
            .iter()
            .all(|pie| chord_points.iter().any(|chord| pie == &(chord + 1))),
        "each pie contour must append its source center beyond the corresponding arc samples"
    );
}

#[test]
fn circular_three_point_arc_fixture_preserves_ordered_source_points() {
    let inspection = inspect_binary_cgm_file(fixture("CRARC301.cgm"), DecodeLimits::default())
        .expect("circular three-point arc fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("CRARC301 should contain one picture");
    let records = picture
        .primitives
        .iter()
        .filter_map(|primitive| match primitive.kind {
            CgmPrimitiveKind::CircularArcThreePoint {
                start,
                intermediate,
                end,
            } => Some((primitive.source_element, start, intermediate, end)),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert!(!records.is_empty());
    assert!(records.iter().all(|(_, start, intermediate, end)| {
        start != intermediate && intermediate != end && start != end
    }));
}

#[test]
fn circular_three_point_arc_lowering_is_finite_and_keeps_open_topology() {
    let inspection = inspect_binary_cgm_file(fixture("CRARC301.cgm"), DecodeLimits::default())
        .expect("circular three-point arc fixture should inspect");
    let source = inspection
        .pictures
        .first()
        .expect("CRARC301 should contain one picture");
    let lowered = lower_picture_primitives(source)
        .expect("circular three-point arcs should lower through the vector boundary");
    let arc_elements = source
        .primitives
        .iter()
        .filter_map(|primitive| match primitive.kind {
            CgmPrimitiveKind::CircularArcThreePoint { .. } => Some(primitive.source_element),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert!(!arc_elements.is_empty());
    for source_element in arc_elements {
        let primitive = lowered
            .iter()
            .find(|primitive| primitive.source_element == source_element)
            .expect("each three-point arc must lower");
        assert_eq!(primitive.topology, CgmPrimitiveTopology::Open);
        assert!(!primitive.path.contours[0].closed);
        assert!(primitive.path.is_finite());
    }
}

#[test]
fn circular_three_point_arc_comparison_fixtures_retain_independent_open_sweeps() {
    for file_name in ["CRARC302.cgm", "CRARC303.cgm"] {
        let inspection = inspect_binary_cgm_file(fixture(file_name), DecodeLimits::default())
            .expect("circular three-point comparison fixture should inspect");
        let picture = inspection
            .pictures
            .first()
            .expect("comparison fixture should contain one picture");
        let arc_elements = picture
            .primitives
            .iter()
            .filter_map(|primitive| match primitive.kind {
                CgmPrimitiveKind::CircularArcThreePoint { .. } => Some(primitive.source_element),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            arc_elements.len(),
            1,
            "{file_name} must retain one source arc"
        );

        let lowered = lower_picture_primitives(picture)
            .expect("comparison arcs should lower through the vector boundary");
        let arc = lowered
            .iter()
            .find(|primitive| primitive.source_element == arc_elements[0])
            .expect("the comparison arc must have one lowered counterpart");
        assert_eq!(arc.topology, CgmPrimitiveTopology::Open);
        assert!(!arc.path.contours[0].closed);
        assert!(lowered.iter().all(|primitive| primitive.path.is_finite()));
    }
}

#[test]
fn closed_circular_three_point_arc_fixture_preserves_chord_and_pie_source_selectors() {
    let inspection = inspect_binary_cgm_file(fixture("CRAR3C01.cgm"), DecodeLimits::default())
        .expect("closed three-point circular-arc fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("CRAR3C01 should contain one picture");
    let closures = picture
        .primitives
        .iter()
        .filter_map(|primitive| match primitive.kind {
            CgmPrimitiveKind::CircularArcThreePointClose { closure, .. } => Some(closure),
            _ => None,
        })
        .collect::<BTreeSet<_>>();

    assert_eq!(
        closures,
        BTreeSet::from([CgmArcClosure::Chord, CgmArcClosure::Pie])
    );
}

#[test]
fn closed_circular_three_point_arc_lowering_keeps_chord_and_pie_topology_distinct() {
    let inspection = inspect_binary_cgm_file(fixture("CRAR3C01.cgm"), DecodeLimits::default())
        .expect("closed three-point circular-arc fixture should inspect");
    let source = inspection
        .pictures
        .first()
        .expect("CRAR3C01 should contain one picture");
    let lowered = lower_picture_primitives(source)
        .expect("closed three-point circular arcs should lower through the vector boundary");
    let source_closures = source
        .primitives
        .iter()
        .filter_map(|primitive| match primitive.kind {
            CgmPrimitiveKind::CircularArcThreePointClose { closure, .. } => {
                Some((primitive.source_element, closure))
            }
            _ => None,
        })
        .collect::<Vec<_>>();

    let mut chord_points = Vec::new();
    let mut pie_points = Vec::new();
    for (source_element, closure) in source_closures {
        let primitive = lowered
            .iter()
            .find(|primitive| primitive.source_element == source_element)
            .expect("every selected closed three-point arc must have one lowered counterpart");
        let contour = primitive
            .path
            .contours
            .first()
            .expect("each closed three-point arc must lower to one contour");
        assert!(contour.closed);
        assert!(primitive.path.is_finite());
        match closure {
            CgmArcClosure::Chord => chord_points.push(contour.points.len()),
            CgmArcClosure::Pie => pie_points.push(contour.points.len()),
        }
    }
    assert!(!chord_points.is_empty());
    assert!(!pie_points.is_empty());
    assert!(
        pie_points
            .iter()
            .all(|pie| chord_points.iter().any(|chord| pie == &(chord + 1))),
        "each pie contour must append its reconstructed circle center"
    );
}

#[test]
fn disjoint_polyline_fixture_preserves_source_point_pairs_as_independent_segments() {
    let inspection = inspect_binary_cgm_file(fixture("DPLYLN01.cgm"), DecodeLimits::default())
        .expect("disjoint-polyline fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("DPLYLN01 should contain one picture");
    let source_segments = picture
        .primitives
        .iter()
        .filter_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::DisjointPolyline { segments } => {
                Some((primitive.source_element, segments))
            }
            _ => None,
        })
        .collect::<Vec<_>>();

    assert!(
        !source_segments.is_empty(),
        "the selected witness must contain at least one disjoint polyline"
    );
    assert!(source_segments
        .iter()
        .all(|(_, segments)| !segments.is_empty()));
    assert!(inspection
        .elements
        .iter()
        .filter(|element| element.class == 4 && element.id == 2)
        .all(|element| element.support == ElementSupport::Primitive));

    let lowered = lower_picture_primitives(picture)
        .expect("disjoint polylines should lower through existing vector paths");
    for (source_element, segments) in source_segments {
        let primitive = lowered
            .iter()
            .find(|primitive| primitive.source_element == source_element)
            .expect("every source disjoint polyline must have one lowered counterpart");
        assert_eq!(primitive.topology, CgmPrimitiveTopology::Open);
        assert_eq!(primitive.path.contours.len(), segments.len());
        assert!(primitive.path.contours.iter().all(|contour| {
            !contour.closed
                && contour.points.len() == 2
                && contour
                    .points
                    .iter()
                    .all(|point| point[0].is_finite() && point[1].is_finite())
        }));
    }
}

#[test]
fn polymarker_fixture_preserves_source_points_without_claiming_marker_realization() {
    let inspection = inspect_binary_cgm_file(fixture("POLYMK01.cgm"), DecodeLimits::default())
        .expect("polymarker fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("POLYMK01 should contain one picture");
    let markers = picture
        .primitives
        .iter()
        .filter_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::Polymarker { points } => Some((
                primitive.source_element,
                primitive.attribute_count,
                points.len(),
            )),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert!(!markers.is_empty());
    assert!(markers.iter().all(|(_, _, point_count)| *point_count > 0));
    assert!(inspection
        .elements
        .iter()
        .filter(|element| element.class == 4 && element.id == 3)
        .all(|element| element.support == ElementSupport::Primitive));
    assert!(picture
        .attributes
        .iter()
        .any(|attribute| matches!(&attribute.value, CgmAttributeValue::MarkerType { .. })));
    assert!(picture
        .attributes
        .iter()
        .any(|attribute| matches!(&attribute.value, CgmAttributeValue::MarkerSize { .. })));
    assert!(picture
        .attributes
        .iter()
        .any(|attribute| matches!(&attribute.value, CgmAttributeValue::MarkerColor { .. })));
    let marker = picture
        .primitives
        .iter()
        .find(|primitive| matches!(&primitive.kind, CgmPrimitiveKind::Polymarker { .. }))
        .expect("fixture must retain a polymarker record");
    let lowered = lower_picture_primitives(picture)
        .expect("source-only markers must not block same-picture path lowering");
    assert!(lowered
        .iter()
        .all(|primitive| primitive.source_element != marker.source_element));
    let extent = picture
        .descriptor
        .vdc_extent
        .expect("fixture picture must declare a VDC extent");
    let error = lower_primitive(marker, extent)
        .expect_err("marker source records must not silently become ordinary paths");
    assert!(matches!(
        error,
        cgm_corpus::CgmError::UnsupportedPrimitiveLowering {
            kind: "polymarker symbol realization",
            ..
        }
    ));
}

#[test]
fn selected_polybezier_fixture_preserves_cgm_continuity_and_control_points() {
    let inspection = inspect_binary_cgm_file(fixture("POLYBZ01.cgm"), DecodeLimits::default())
        .expect("selected POLYBZ01 fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("POLYBZ01 should contain one picture");
    let records = picture
        .primitives
        .iter()
        .filter_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::PolyBezier { continuity, points } => Some((
                primitive.source_element,
                primitive.source_offset,
                *continuity,
                points.len(),
            )),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert_eq!(
        records,
        vec![
            (37, 436, 1, 4),
            (38, 456, 1, 4),
            (39, 476, 1, 4),
            (40, 496, 1, 4),
            (41, 516, 1, 4),
            (42, 536, 1, 8),
            (43, 574, 1, 8),
            (44, 612, 1, 8),
        ],
        "POLYBZ01 must retain ordered source continuity and control-point records"
    );
    assert!(inspection
        .elements
        .iter()
        .filter(|element| element.class == 4 && element.id == 26)
        .all(|element| element.support == ElementSupport::Primitive));

    let lowered = lower_picture_primitives(picture)
        .expect("discontinuous PolyBezier source records should lower to ordinary paths");
    let eight_point = lowered
        .iter()
        .find(|primitive| primitive.source_element == 42)
        .expect("the selected eight-point PolyBezier should lower");
    assert_eq!(eight_point.topology, CgmPrimitiveTopology::Open);
    assert_eq!(eight_point.path.contours.len(), 2);
    assert!(eight_point.path.is_finite());
}

#[test]
fn selected_polybezier_comparison_fixture_preserves_multiple_source_records() {
    let inspection = inspect_binary_cgm_file(fixture("POLYBZ04.cgm"), DecodeLimits::default())
        .expect("selected POLYBZ04 fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("POLYBZ04 should contain one picture");
    let records = picture
        .primitives
        .iter()
        .filter_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::PolyBezier { continuity, points } => Some((
                primitive.source_element,
                primitive.source_offset,
                *continuity,
                points.len(),
            )),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert_eq!(
        records,
        vec![(29, 312, 1, 100), (31, 724, 2, 76)],
        "POLYBZ04 must independently retain both observed source continuity values"
    );
    assert!(inspection
        .elements
        .iter()
        .filter(|element| element.class == 4 && element.id == 26)
        .all(|element| element.support == ElementSupport::Primitive));

    let lowered = lower_picture_primitives(picture)
        .expect("both observed PolyBezier continuity modes should lower");
    let discontinuous = lowered
        .iter()
        .find(|primitive| primitive.source_element == 29)
        .expect("continuity-1 comparison record should lower");
    let continuous = lowered
        .iter()
        .find(|primitive| primitive.source_element == 31)
        .expect("continuity-2 comparison record should lower");
    assert_eq!(discontinuous.path.contours.len(), 25);
    assert_eq!(continuous.path.contours.len(), 1);
    assert_eq!(continuous.path.contours[0].points.len(), 801);
    assert!(discontinuous.path.is_finite());
    assert!(continuous.path.is_finite());
}

#[test]
fn selected_polybezier_continuous_fixture_preserves_one_ordered_source_mode() {
    let inspection = inspect_binary_cgm_file(fixture("polybz02.cgm"), DecodeLimits::default())
        .expect("selected POLYBZ02 fixture should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("POLYBZ02 should contain one picture");
    let records = picture
        .primitives
        .iter()
        .filter_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::PolyBezier { continuity, points } => {
                Some((*continuity, points.len()))
            }
            _ => None,
        })
        .collect::<Vec<_>>();

    assert!(
        records.len() >= 8,
        "POLYBZ02 should preserve its independent continuous PolyBezier records"
    );
    let continuities = records
        .iter()
        .map(|(continuity, _)| *continuity)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        continuities.len(),
        1,
        "the fixture's source continuity mode must remain explicit and uniform"
    );
    assert!(
        records.iter().all(|(_, point_count)| *point_count >= 4),
        "every PolyBezier source record must retain enough VDC points for source diagnostics"
    );
}

#[test]
fn deferred_feature_summary_excludes_preserved_cell_array_source_records() {
    let inspection = inspect_binary_cgm_file(fixture("CELARY01.cgm"), DecodeLimits::default())
        .expect("selected CELARY01 fixture should inspect");
    let summaries = summarize_diagnostics(&inspection.diagnostics);

    assert_eq!(
        summaries.iter().map(|feature| feature.count).sum::<usize>(),
        inspection.diagnostics.len()
    );
    assert!(!summaries
        .iter()
        .any(|feature| feature.class == 4 && feature.id == 9));
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream/static10")
        .join(name)
}

fn selection_manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/selected/selection-v1.toml")
}

fn upstream_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/webcgm-test-suite/upstream")
}

#[test]
fn selected_fixture_test_inventory_matches_the_pinned_selection_manifest() {
    let declared = std::fs::read_to_string(selection_manifest())
        .expect("read the pinned WebCGM selection manifest")
        .lines()
        .filter_map(|line| line.trim().strip_prefix("source = \"")?.strip_suffix('\"'))
        .filter_map(|source| {
            PathBuf::from(source)
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        })
        .collect::<Vec<_>>();
    let declared_unique = declared.iter().cloned().collect::<BTreeSet<_>>();
    assert_eq!(
        declared.len(),
        declared_unique.len(),
        "the pinned selection manifest must not name a fixture twice"
    );
    let exercised = SELECTED_CASES
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    let exercised_unique = exercised.iter().cloned().collect::<BTreeSet<_>>();
    assert_eq!(
        exercised.len(),
        exercised_unique.len(),
        "the importer provenance sweep must not exercise one selected fixture twice"
    );

    assert_eq!(
        declared_unique, exercised_unique,
        "the full importer provenance sweep must cover every selected upstream fixture exactly once"
    );
    assert!(
        SELECTED_CASES.iter().all(|name| fixture(name).is_file()),
        "each selected fixture must still resolve under the pinned upstream tree"
    );
}

#[test]
fn pinned_selection_retains_one_existing_upstream_reference_image_per_case() {
    let manifest = std::fs::read_to_string(selection_manifest())
        .expect("read the pinned WebCGM selection manifest");
    let selections = manifest
        .split("[[case]]")
        .skip(1)
        .map(|case| {
            let value = |key| {
                case.lines()
                    .find_map(|line| line.trim().strip_prefix(key)?.strip_suffix('\"'))
                    .unwrap_or_else(|| panic!("selected case must declare {key}"))
            };
            (
                value("id = \"").to_owned(),
                value("source = \"").to_owned(),
                value("reference_image = \"").to_owned(),
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(selections.len(), SELECTED_CASES.len());
    for (id, source, reference_image) in selections {
        assert!(
            upstream_root().join(&source).is_file(),
            "{id} must retain an existing upstream source fixture at {source}"
        );
        assert!(
            upstream_root().join(&reference_image).is_file(),
            "{id} must retain an existing upstream reference image at {reference_image}"
        );
    }
}

#[test]
fn selected_polyline_fixture_has_stable_binary_lifecycle() {
    let inspection = inspect_binary_cgm_file(fixture("POLYLN01.cgm"), DecodeLimits::default())
        .expect("selected POLYLN01 fixture should inspect");

    assert_eq!(inspection.metafile_name, "POLYLN01");
    assert_eq!(inspection.pictures.len(), 1);
    assert_eq!(inspection.pictures[0].name, "picture 1");
    assert!(inspection.elements.len() > 10);
    assert_eq!(inspection.trailing_padding_bytes, 2);
    assert_eq!(
        inspection
            .elements
            .first()
            .and_then(|element| element.delimiter),
        Some(DelimiterElement::BeginMetafile)
    );
    assert_eq!(
        inspection
            .elements
            .last()
            .and_then(|element| element.delimiter),
        Some(DelimiterElement::EndMetafile)
    );
    assert!(
        !inspection.diagnostics.is_empty(),
        "non-lifecycle elements should remain visible as unsupported diagnostics"
    );

    for pair in inspection.elements.windows(2) {
        assert_eq!(
            pair[0].source_offset + pair[0].encoded_length,
            pair[1].source_offset,
            "element offsets should account for headers, partitions, and padding"
        );
    }
}

#[test]
fn every_selected_binary_fixture_reaches_a_complete_lifecycle() {
    for name in SELECTED_CASES {
        let inspection = inspect_binary_cgm_file(fixture(name), DecodeLimits::default())
            .unwrap_or_else(|error| panic!("{name} should inspect: {error}"));

        assert!(
            !inspection.metafile_name.is_empty(),
            "{name} should name its metafile"
        );
        assert!(
            !inspection.pictures.is_empty(),
            "{name} should contain at least one picture"
        );
        assert_eq!(
            inspection
                .elements
                .first()
                .and_then(|element| element.delimiter),
            Some(DelimiterElement::BeginMetafile),
            "{name} should start with BEGIN METAFILE"
        );
        assert_eq!(
            inspection
                .elements
                .last()
                .and_then(|element| element.delimiter),
            Some(DelimiterElement::EndMetafile),
            "{name} should end with END METAFILE"
        );
        assert!(
            inspection.trailing_padding_bytes <= 2,
            "{name} should contain at most two bytes of record padding"
        );
    }
}

#[test]
fn preserved_source_records_retain_exact_binary_element_provenance() {
    for name in SELECTED_CASES {
        let inspection = inspect_binary_cgm_file(fixture(name), DecodeLimits::default())
            .unwrap_or_else(|error| panic!("{name} should inspect: {error}"));

        for picture in &inspection.pictures {
            for attribute in &picture.attributes {
                assert_record_source(
                    &inspection,
                    name,
                    "attribute",
                    attribute.source_element,
                    attribute.source_offset,
                    ElementSupport::Attribute,
                );
                assert_record_in_picture_body(
                    name,
                    "attribute",
                    attribute.source_element,
                    picture.begin_element,
                    picture.body_element,
                    picture.end_element,
                );
            }
            for primitive in &picture.primitives {
                assert_record_source(
                    &inspection,
                    name,
                    "primitive",
                    primitive.source_element,
                    primitive.source_offset,
                    ElementSupport::Primitive,
                );
                assert_record_in_picture_body(
                    name,
                    "primitive",
                    primitive.source_element,
                    picture.begin_element,
                    picture.body_element,
                    picture.end_element,
                );
                assert!(
                    primitive.attribute_count <= picture.attributes.len(),
                    "{name} primitive at element {} claims {} attributes but picture contains {}",
                    primitive.source_element,
                    primitive.attribute_count,
                    picture.attributes.len(),
                );
                assert!(
                    picture.attributes[..primitive.attribute_count]
                        .iter()
                        .all(|attribute| attribute.source_element < primitive.source_element),
                    "{name} primitive at element {} must retain only earlier attribute mutations",
                    primitive.source_element,
                );
            }
            for text in &picture.text_records {
                assert_record_source(
                    &inspection,
                    name,
                    "text record",
                    text.source_element,
                    text.source_offset,
                    ElementSupport::Text,
                );
                assert_record_in_picture_body(
                    name,
                    "text record",
                    text.source_element,
                    picture.begin_element,
                    picture.body_element,
                    picture.end_element,
                );
                assert!(
                    text.attribute_count <= picture.attributes.len(),
                    "{name} text record at element {} claims {} attributes but picture contains {}",
                    text.source_element,
                    text.attribute_count,
                    picture.attributes.len(),
                );
                assert!(
                    picture.attributes[..text.attribute_count]
                        .iter()
                        .all(|attribute| attribute.source_element < text.source_element),
                    "{name} text record at element {} must retain only earlier attribute mutations",
                    text.source_element,
                );
            }
            for cell_array in &picture.cell_arrays {
                assert_record_source(
                    &inspection,
                    name,
                    "cell array",
                    cell_array.source_element,
                    cell_array.source_offset,
                    ElementSupport::Raster,
                );
                assert_record_in_picture_body(
                    name,
                    "cell array",
                    cell_array.source_element,
                    picture.begin_element,
                    picture.body_element,
                    picture.end_element,
                );
                assert!(
                    cell_array.attribute_count <= picture.attributes.len(),
                    "{name} cell array at element {} claims {} attributes but picture contains {}",
                    cell_array.source_element,
                    cell_array.attribute_count,
                    picture.attributes.len(),
                );
                assert!(
                    picture.attributes[..cell_array.attribute_count]
                        .iter()
                        .all(|attribute| attribute.source_element < cell_array.source_element),
                    "{name} cell array at element {} must retain only earlier attribute mutations",
                    cell_array.source_element,
                );
            }
        }
    }
}

fn assert_record_source(
    inspection: &CgmInspection,
    fixture_name: &str,
    record_kind: &str,
    source_element: usize,
    source_offset: usize,
    expected_support: ElementSupport,
) {
    let element = inspection
        .elements
        .iter()
        .find(|element| element.index == source_element)
        .unwrap_or_else(|| {
            panic!(
                "{fixture_name} {record_kind} references missing source element {source_element}"
            )
        });
    assert_eq!(
        element.source_offset, source_offset,
        "{fixture_name} {record_kind} source offset must identify its exact binary element"
    );
    assert_eq!(
        element.support, expected_support,
        "{fixture_name} {record_kind} must retain its importer-owned element classification"
    );
}

fn assert_record_in_picture_body(
    fixture_name: &str,
    record_kind: &str,
    source_element: usize,
    picture_begin: usize,
    picture_body: Option<usize>,
    picture_end: usize,
) {
    let body = picture_body.unwrap_or_else(|| {
        panic!("{fixture_name} picture with a {record_kind} must have a picture body")
    });
    assert!(
        picture_begin < body && body < source_element && source_element < picture_end,
        "{fixture_name} {record_kind} element {source_element} must remain within its picture body ({picture_begin} < {body} < record < {picture_end})",
    );
}

#[test]
fn broad_inventory_fixture_decodes_without_losing_offsets() {
    let inspection = inspect_binary_cgm_file(fixture("ALLELM01.cgm"), DecodeLimits::default())
        .expect("selected ALLELM01 fixture should inspect");

    assert_eq!(inspection.metafile_name, "ALLELM01");
    assert_eq!(inspection.pictures.len(), 1);
    let identities = inspection
        .elements
        .iter()
        .map(|element| (element.class, element.id))
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        identities.len() >= 40,
        "ALLELM01 should expose a broad element inventory, found {} identities",
        identities.len()
    );
    assert!(inspection
        .elements
        .iter()
        .all(|element| element.encoded_length >= 2));
}

#[test]
fn selected_extent_fixture_exposes_picture_local_coordinate_state() {
    let inspection = inspect_binary_cgm_file(fixture("VDCEXT01.cgm"), DecodeLimits::default())
        .expect("selected VDC extent fixture should inspect");
    let descriptor = &inspection.pictures[0].descriptor;

    assert_eq!(descriptor.scaling_mode, CgmScalingMode::Metric);
    assert_eq!(
        descriptor.color_selection_mode,
        CgmColorSelectionMode::Indexed
    );
    assert_eq!(
        descriptor.vdc_extent,
        Some(CgmVdcExtent {
            first: [0, 1000],
            second: [1000, 0],
        })
    );
}

#[test]
fn real_vdc_extent_fixture_preserves_and_lowers_fixed_source_coordinates() {
    let inspection = inspect_binary_cgm_file(fixture("VDCEXT05.cgm"), DecodeLimits::default())
        .expect("selected real VDC extent fixture should inspect");
    let picture = &inspection.pictures[0];
    assert_eq!(picture.descriptor.vdc_extent, None);
    let extent = picture.descriptor.real_vdc_extent.as_ref().unwrap();
    assert_eq!(extent.first[0].value(), 0.0);
    assert_eq!(extent.first[1].value(), 0.0);
    assert_eq!(extent.second[0].value(), 1000.0);
    assert_eq!(extent.second[1].value(), 1000.0);
    assert_eq!(picture.primitives.len(), 8);
    assert!(picture.primitives.iter().all(|primitive| matches!(
        &primitive.kind,
        CgmPrimitiveKind::RealPolyline { .. } | CgmPrimitiveKind::RealRectangle { .. }
    )));

    let lowered = lower_picture_primitives(picture).expect("real VDC paths should lower");
    assert_eq!(lowered.len(), 8);
    assert!(lowered.iter().all(|primitive| primitive
        .path
        .contours
        .iter()
        .flat_map(|contour| &contour.points)
        .all(|point| point.iter().all(|value| value.is_finite()))));
}

#[test]
fn selected_attribute_fixtures_preserve_presentation_mutations() {
    let polyline = inspect_binary_cgm_file(fixture("POLYLN01.cgm"), DecodeLimits::default())
        .expect("selected polyline fixture should inspect");
    let attributes = &polyline.pictures[0].attributes;
    assert!(attributes
        .iter()
        .any(|attribute| matches!(attribute.value, CgmAttributeValue::LineWidth { .. })));
    assert!(polyline
        .elements
        .iter()
        .any(|element| element.support == ElementSupport::Attribute));

    let polygon = inspect_binary_cgm_file(fixture("INTSTL01.cgm"), DecodeLimits::default())
        .expect("selected interior-style fixture should inspect");
    let attributes = &polygon.pictures[0].attributes;
    assert!(attributes.iter().any(|attribute| {
        matches!(
            attribute.value,
            CgmAttributeValue::InteriorStyle {
                style: CgmInteriorStyle::Solid
            }
        )
    }));
    assert!(attributes
        .iter()
        .any(|attribute| matches!(attribute.value, CgmAttributeValue::FillColor { .. })));
    assert!(attributes
        .iter()
        .any(|attribute| matches!(attribute.value, CgmAttributeValue::EdgeVisibility { .. })));

    let color_modes = inspect_binary_cgm_file(fixture("COLRMD01.cgm"), DecodeLimits::default())
        .expect("selected colour-mode fixture should inspect");
    assert!(color_modes
        .pictures
        .iter()
        .flat_map(|picture| &picture.attributes)
        .any(|attribute| matches!(
            attribute.value,
            CgmAttributeValue::LineColor {
                color: CgmColor::Direct(_)
            } | CgmAttributeValue::FillColor {
                color: CgmColor::Direct(_)
            }
        )));

    let alternating_modes =
        inspect_binary_cgm_file(fixture("COLRMD02.cgm"), DecodeLimits::default())
            .expect("selected alternating colour-mode fixture should inspect");
    let alternating_bytes = std::fs::read(fixture("COLRMD02.cgm"))
        .expect("selected alternating colour-mode fixture bytes should read");
    let modes = alternating_modes
        .elements
        .iter()
        .filter(|element| (element.class, element.id) == (2, 2))
        .map(|element| {
            let bytes = parameter_bytes(&alternating_bytes, element)
                .expect("colour-mode parameter bytes should remain available");
            u16::from_be_bytes(bytes.try_into().expect("colour mode must be one u16"))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        modes,
        vec![1, 0, 1, 0, 0, 1],
        "COLRMD02 must retain its exact indexed/direct source-mode sequence"
    );
    assert!(alternating_modes
        .pictures
        .iter()
        .flat_map(|picture| &picture.attributes)
        .any(|attribute| matches!(attribute.value, CgmAttributeValue::ColorTable { .. })));
}

#[test]
fn line_color_fixture_preserves_source_color_without_claiming_generic_paint() {
    let inspection = inspect_binary_cgm_file(fixture("LINCOL01.cgm"), DecodeLimits::default())
        .expect("line-colour fixture should inspect");
    let picture = &inspection.pictures[0];
    assert!(picture
        .attributes
        .iter()
        .any(|attribute| { matches!(attribute.value, CgmAttributeValue::LineColor { .. }) }));
    assert!(picture
        .primitives
        .iter()
        .any(|primitive| primitive.state.line_color.is_some()));

    let lowered = lower_picture_primitives(picture)
        .expect("line-colour fixture should lower through existing paths");
    assert!(lowered.iter().all(|primitive| {
        primitive.topology == CgmPrimitiveTopology::Open
            && primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
            && primitive
                .path
                .contours
                .iter()
                .flat_map(|contour| &contour.points)
                .all(|point| point.iter().all(|value| value.is_finite()))
    }));
}

#[test]
fn real_precision_fixture_retains_descriptor_without_fabricating_attribute_values() {
    let inspection = inspect_binary_cgm_file(fixture("REALPR01.cgm"), DecodeLimits::default())
        .expect("REALPR01 binary lifecycle should remain inspectable");
    assert_eq!(
        inspection.metafile.real_precision,
        CgmRealPrecision::Fixed32
    );
    assert!(!inspection
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.class == 1 && diagnostic.id == 5));
    assert!(inspection.pictures[0].attributes.iter().any(|attribute| {
        matches!(
            attribute.value,
            CgmAttributeValue::LineWidth { ref bytes } if bytes.len() == 4
        )
    }));
}

#[test]
fn selected_color_value_extent_preserves_direct_component_range() {
    let inspection = inspect_binary_cgm_file(fixture("COLVAL01.cgm"), DecodeLimits::default())
        .expect("selected color-value-extent fixture should inspect");

    assert_eq!(
        inspection.metafile.color_value_extent,
        Some(CgmColorValueExtent {
            minimum: [0, 0, 0],
            maximum: [100, 100, 100],
        }),
        "COLVAL01 must preserve its source component range rather than imply 0..255"
    );
}

#[test]
fn selected_interior_style_fixture_resolves_only_its_explicit_palette_entries() {
    let inspection = inspect_binary_cgm_file(fixture("INTSTL01.cgm"), DecodeLimits::default())
        .expect("selected interior-style fixture should inspect");
    let primitive = inspection.pictures[0]
        .primitives
        .iter()
        .find(|primitive| primitive.state.fill_color == Some(CgmColor::Indexed(vec![1])))
        .expect("INTSTL01 should carry an indexed fill using its explicit palette");

    assert_eq!(primitive.state.color_table.get(&1), Some(&[0, 0, 0]));
    assert_eq!(
        primitive.state.normalize_explicit_color(
            &inspection.metafile,
            primitive
                .state
                .fill_color
                .as_ref()
                .expect("selected primitive must carry its fill color"),
        ),
        Some([0.0, 0.0, 0.0]),
        "indexed color resolution must use the picture-local explicit palette"
    );
    assert!(
        primitive
            .state
            .normalize_explicit_color(&inspection.metafile, &CgmColor::Indexed(vec![200]))
            .is_none(),
        "missing palette entries must remain unresolved rather than fall back"
    );
}

#[test]
fn hatch_interior_style_fixture_preserves_source_style_without_hatch_realization() {
    let inspection = inspect_binary_cgm_file(fixture("INTSTL04.cgm"), DecodeLimits::default())
        .expect("INTSTL04 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("INTSTL04 should contain a picture");
    let authored_fill_primitives = picture
        .primitives
        .iter()
        .filter(|primitive| matches!(primitive.source_element, 32 | 36 | 40 | 45 | 49 | 53))
        .collect::<Vec<_>>();
    assert_eq!(authored_fill_primitives.len(), 6);
    assert!(authored_fill_primitives
        .iter()
        .all(|primitive| { primitive.state.interior_style == Some(CgmInteriorStyle::Other(3)) }));
    let explicit_hatch_primitives = authored_fill_primitives
        .iter()
        .filter(|primitive| matches!(primitive.source_element, 36 | 40 | 45 | 49 | 53))
        .collect::<Vec<_>>();
    assert_eq!(
        explicit_hatch_primitives
            .iter()
            .map(|primitive| primitive.state.hatch_index)
            .collect::<Vec<_>>(),
        vec![Some(2), Some(3), Some(4), Some(5), Some(6)],
        "explicit hatch-index changes must remain attached to their source primitives"
    );
    assert!(
        lower_picture_primitives(picture)
            .expect("INTSTL04 should remain structurally lowerable")
            .iter()
            .filter(|primitive| matches!(primitive.source_element, 32 | 36 | 40 | 45 | 49 | 53))
            .all(|primitive| primitive.presentation.fill == CgmFillIntent::SourceOther),
        "hatch style must remain CGM source intent rather than generic fill realization"
    );
}

#[test]
fn pattern_interior_style_fixture_preserves_pattern_index_without_pattern_realization() {
    let inspection = inspect_binary_cgm_file(fixture("INTSTL05.cgm"), DecodeLimits::default())
        .expect("INTSTL05 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("INTSTL05 should contain a picture");
    let authored_pattern_primitives = picture
        .primitives
        .iter()
        .filter(|primitive| matches!(primitive.source_element, 43 | 47 | 52 | 56 | 60))
        .collect::<Vec<_>>();
    assert_eq!(authored_pattern_primitives.len(), 5);
    assert!(authored_pattern_primitives
        .iter()
        .all(|primitive| { primitive.state.interior_style == Some(CgmInteriorStyle::Other(2)) }));
    assert_eq!(
        authored_pattern_primitives
            .iter()
            .map(|primitive| primitive.state.pattern_index)
            .collect::<Vec<_>>(),
        vec![Some(2), Some(3), Some(4), Some(5), Some(6)],
        "each primitive must retain the active CGM pattern-index snapshot"
    );
    assert!(
        lower_picture_primitives(picture)
            .expect("INTSTL05 should remain structurally lowerable")
            .iter()
            .filter(|primitive| matches!(primitive.source_element, 43 | 47 | 52 | 56 | 60))
            .all(|primitive| primitive.presentation.fill == CgmFillIntent::SourceOther),
        "pattern style must remain CGM source intent rather than generic pattern realization"
    );
}

#[test]
fn pattern_table_fixture_preserves_headers_and_payload_spans_without_cell_decoding() {
    let inspection = inspect_binary_cgm_file(fixture("PATTBL01.cgm"), DecodeLimits::default())
        .expect("PATTBL01 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("PATTBL01 should contain a picture");
    assert_eq!(picture.color_tables.len(), 1);
    assert_eq!(picture.color_tables[0].start_index_bytes, vec![0, 1]);
    assert_eq!(picture.color_tables[0].payload_bytes, 9);
    assert_eq!(picture.pattern_tables.len(), 64);
    assert!(picture.pattern_tables.iter().all(|table| {
        table.dimensions == [32, 32]
            && table.local_color_precision == 0
            && table.payload_bytes == 2048
    }));
    assert_eq!(
        picture.pattern_tables.first().map(|table| table.index),
        Some(1)
    );
    assert_eq!(
        picture.pattern_tables.last().map(|table| table.index),
        Some(64)
    );
    assert!(
        !inspection
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.class == 5 && diagnostic.id == 32),
        "retained pattern-table headers must not be reported as unsupported"
    );
}

#[test]
fn varying_pattern_table_fixture_preserves_each_source_dimension_and_payload_span() {
    let inspection = inspect_binary_cgm_file(fixture("PATTBL02.cgm"), DecodeLimits::default())
        .expect("PATTBL02 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("PATTBL02 should contain a picture");
    assert_eq!(picture.pattern_tables.len(), 9);
    assert_eq!(
        picture
            .pattern_tables
            .iter()
            .map(|table| (table.index, table.dimensions, table.payload_bytes))
            .collect::<Vec<_>>(),
        vec![
            (1, [8, 8], 128),
            (2, [8, 16], 256),
            (3, [8, 32], 512),
            (4, [16, 8], 256),
            (5, [16, 16], 512),
            (6, [16, 32], 1024),
            (7, [32, 8], 512),
            (8, [32, 16], 1024),
            (9, [32, 32], 2048),
        ]
    );
    assert!(picture
        .pattern_tables
        .iter()
        .all(|table| table.local_color_precision == 0));
}

#[test]
fn pattern_inverted_vdc_fixture_preserves_pattern_and_edge_state_without_realization() {
    let inspection = inspect_binary_cgm_file(fixture("INTSTL06.cgm"), DecodeLimits::default())
        .expect("INTSTL06 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("INTSTL06 should contain a picture");
    assert_eq!(
        picture.descriptor.vdc_extent,
        Some(CgmVdcExtent {
            first: [1000, 1000],
            second: [0, 0],
        }),
        "the source-inverted VDC extent must retain its authored ordering"
    );
    assert_eq!(
        picture
            .pattern_tables
            .iter()
            .map(|table| (table.index, table.dimensions, table.payload_bytes))
            .collect::<Vec<_>>(),
        vec![
            (1, [8, 8], 64),
            (2, [8, 8], 64),
            (3, [8, 8], 64),
            (4, [8, 8], 64),
            (5, [8, 8], 64),
            (6, [8, 8], 64),
        ],
        "pattern-table source records must remain distinct from pattern realization"
    );

    let fill_primitives = picture
        .primitives
        .iter()
        .filter(|primitive| matches!(primitive.source_element, 36 | 40 | 44 | 49 | 53 | 57))
        .collect::<Vec<_>>();
    assert_eq!(fill_primitives.len(), 6);
    assert!(fill_primitives
        .iter()
        .all(|primitive| { primitive.state.interior_style == Some(CgmInteriorStyle::Other(2)) }));
    assert_eq!(
        fill_primitives
            .iter()
            .map(|primitive| primitive.state.pattern_index)
            .collect::<Vec<_>>(),
        vec![None, Some(2), Some(3), Some(4), Some(5), Some(6)],
        "the first primitive must retain its absent pattern-index state rather than receive an invented default"
    );
    assert_eq!(
        fill_primitives
            .iter()
            .map(|primitive| primitive.state.edge_visible)
            .collect::<Vec<_>>(),
        vec![
            Some(true),
            Some(true),
            Some(true),
            Some(false),
            Some(false),
            Some(false)
        ],
        "each fill primitive must retain its active edge-visibility snapshot"
    );
    assert!(
        lower_picture_primitives(picture)
            .expect("INTSTL06 should remain structurally lowerable")
            .iter()
            .filter(|primitive| matches!(primitive.source_element, 36 | 40 | 44 | 49 | 53 | 57))
            .all(|primitive| primitive.presentation.fill == CgmFillIntent::SourceOther),
        "pattern fills must remain CGM source intent rather than generic pattern realization"
    );
}

#[test]
fn empty_interior_style_fixture_preserves_edge_state_without_no_fill_realization() {
    let inspection = inspect_binary_cgm_file(fixture("INTSTL03.cgm"), DecodeLimits::default())
        .expect("INTSTL03 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("INTSTL03 should contain a picture");
    let fill_primitives = picture
        .primitives
        .iter()
        .filter(|primitive| matches!(primitive.source_element, 32 | 35 | 38 | 42 | 45 | 48))
        .collect::<Vec<_>>();
    assert_eq!(fill_primitives.len(), 6);
    assert!(fill_primitives
        .iter()
        .all(|primitive| { primitive.state.interior_style == Some(CgmInteriorStyle::Other(4)) }));
    assert_eq!(
        fill_primitives
            .iter()
            .map(|primitive| primitive.state.edge_visible)
            .collect::<Vec<_>>(),
        vec![
            Some(true),
            Some(true),
            Some(true),
            Some(false),
            Some(false),
            Some(false)
        ],
        "empty interior style must retain its source edge-visibility transition"
    );
    assert!(
        lower_picture_primitives(picture)
            .expect("INTSTL03 should remain structurally lowerable")
            .iter()
            .filter(|primitive| matches!(primitive.source_element, 32 | 35 | 38 | 42 | 45 | 48))
            .all(|primitive| primitive.presentation.fill == CgmFillIntent::SourceOther),
        "the imported empty style must not acquire a generic no-fill realization"
    );
}

#[test]
fn hollow_interior_style_fixture_resolves_documented_default_without_presentation_synthesis() {
    let inspection = inspect_binary_cgm_file(fixture("INTSTL02.cgm"), DecodeLimits::default())
        .expect("INTSTL02 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("INTSTL02 should contain a picture");
    let fill_primitives = picture
        .primitives
        .iter()
        .filter(|primitive| matches!(primitive.source_element, 31 | 34 | 37 | 41 | 44 | 47))
        .collect::<Vec<_>>();
    assert_eq!(fill_primitives.len(), 6);
    assert!(
        fill_primitives
            .iter()
            .all(|primitive| primitive.state.interior_style.is_none()),
        "the raw source omits INTERIOR STYLE; suite documentation does not authorize a synthesized default"
    );
    assert!(fill_primitives.iter().all(|primitive| {
        let effective = primitive
            .state
            .resolve_documented_default_hollow_interior_style();
        effective.raw.is_none()
            && effective.effective == CgmInteriorStyle::Other(0)
            && effective.resolution == CgmInteriorStyleResolution::DocumentedDefaultHollow
    }));
    assert_eq!(
        fill_primitives
            .iter()
            .map(|primitive| primitive.state.edge_visible)
            .collect::<Vec<_>>(),
        vec![
            Some(true),
            Some(true),
            Some(true),
            Some(false),
            Some(false),
            Some(false)
        ],
        "the independent edge-visibility transition remains explicit source evidence"
    );
    assert!(
        lower_picture_primitives(picture)
            .expect("INTSTL02 should remain structurally lowerable")
            .iter()
            .filter(|primitive| matches!(primitive.source_element, 31 | 34 | 37 | 41 | 44 | 47))
            .all(|primitive| primitive.presentation.fill == CgmFillIntent::SourceOther),
        "the documented hollow source default must not become generic hollow or no-fill realization"
    );
}

#[test]
fn background_color_fixture_preserves_picture_descriptor_source_state() {
    let inspection = inspect_binary_cgm_file(fixture("BGCOLR04.cgm"), DecodeLimits::default())
        .expect("BGCOLR04 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("BGCOLR04 should contain a picture");
    assert_eq!(
        picture.descriptor.background_color,
        Some(CgmColor::Indexed(vec![0, 0, 0])),
        "background colour remains the encoded indexed source value"
    );
    assert!(
        !inspection
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.class == 2 && diagnostic.id == 7),
        "retained picture-descriptor background colour must not be reported as unsupported"
    );
}

#[test]
fn specification_mode_fixture_snapshots_descriptor_and_body_source_state() {
    let inspection = inspect_binary_cgm_file(fixture("SPECMD03.cgm"), DecodeLimits::default())
        .expect("SPECMD03 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("SPECMD03 should contain one picture");
    assert_eq!(
        picture.descriptor.line_width_specification_mode,
        Some(CgmSpecificationMode::Scaled),
        "the final descriptor state preserves the final explicit line mode"
    );
    assert_eq!(
        picture.descriptor.marker_size_specification_mode,
        Some(CgmSpecificationMode::Scaled),
        "the final descriptor state preserves the final explicit marker mode"
    );
    assert_eq!(
        picture.descriptor.edge_width_specification_mode,
        Some(CgmSpecificationMode::Scaled),
        "the final descriptor state preserves the final explicit edge mode"
    );
    assert!(
        picture.primitives.iter().all(|primitive| {
            primitive.state.line_width_specification_mode
                == primitive.state.marker_size_specification_mode
                && primitive.state.line_width_specification_mode
                    == primitive.state.edge_width_specification_mode
        }),
        "SPECMD03 changes the three encoded mode families together"
    );
    assert!(
        picture.primitives.iter().any(|primitive| {
            primitive.state.line_width_specification_mode == Some(CgmSpecificationMode::Absolute)
        }),
        "a picture-body absolute-mode snapshot remains attached to its primitives"
    );
    assert!(
        picture.primitives.iter().any(|primitive| {
            primitive.state.line_width_specification_mode == Some(CgmSpecificationMode::Scaled)
        }),
        "descriptor and later body scaled-mode snapshots remain attached to their primitives"
    );
    assert_eq!(
        inspection
            .elements
            .iter()
            .filter(|element| element.class == 2 && matches!(element.id, 3..=5))
            .count(),
        9,
        "three ordered mode records occur in the descriptor and in two picture-body changes"
    );
    assert!(
        !inspection
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.class == 2 && matches!(diagnostic.id, 3..=5)),
        "explicit source modes no longer fall through as unsupported elements"
    );
}

#[test]
fn extended_specification_mode_fixture_preserves_each_encoded_line_mode() {
    let inspection = inspect_binary_cgm_file(fixture("SPECMD05.cgm"), DecodeLimits::default())
        .expect("SPECMD05 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("SPECMD05 should contain one picture");
    let line_modes = picture
        .primitives
        .iter()
        .filter_map(|primitive| primitive.state.line_width_specification_mode)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        line_modes,
        BTreeSet::from([
            CgmSpecificationMode::Absolute,
            CgmSpecificationMode::Scaled,
            CgmSpecificationMode::Fractional,
            CgmSpecificationMode::Millimeter,
        ]),
        "SPECMD05 retains each explicit source line-width unit convention"
    );
    assert!(
        picture.primitives.iter().all(|primitive| {
            primitive.state.marker_size_specification_mode
                == Some(CgmSpecificationMode::Absolute)
                && primitive.state.edge_width_specification_mode
                    == Some(CgmSpecificationMode::Absolute)
        }),
        "the independently explicit marker and edge source modes remain distinct from line mode changes"
    );
}

#[test]
fn color_table_control_inspects_before_selection_admission() {
    let inspection = inspect_binary_cgm_file(fixture("COLTAB01.cgm"), DecodeLimits::default())
        .expect("COLTAB01 should inspect before selection admission");
    let picture = inspection
        .pictures
        .first()
        .expect("COLTAB01 should contain one picture");
    assert_eq!(
        picture
            .attributes
            .iter()
            .filter(|attribute| matches!(attribute.value, CgmAttributeValue::ColorTable { .. }))
            .count(),
        5,
        "the 256-entry source palette remains represented as five ordered CGM updates"
    );
    assert!(
        picture.primitives.iter().any(|primitive| {
            primitive.state.color_table.get(&241) == Some(&[0, 0, 0])
                && primitive.state.color_table.get(&242) == Some(&[255, 255, 255])
        }),
        "the authored black and white indices survive in the source snapshot without paint realization"
    );
    assert!(
        inspection
            .diagnostics
            .iter()
            .all(|diagnostic| !(diagnostic.class == 5 && diagnostic.id == 34)),
        "all colour-table chunks stay in the supported source-state path"
    );
}

#[test]
fn metric_scaling_control_preserves_encoded_calibration_without_conversion() {
    let inspection = inspect_binary_cgm_file(fixture("SCLMOD01.cgm"), DecodeLimits::default())
        .expect("SCLMOD01 should inspect");
    let descriptor = &inspection
        .pictures
        .first()
        .expect("SCLMOD01 should contain one picture")
        .descriptor;
    assert_eq!(descriptor.scaling_mode, CgmScalingMode::Metric);
    assert!(
        descriptor
            .metric_scale_bytes
            .as_ref()
            .is_some_and(|bytes| !bytes.is_empty()),
        "the metric calibration remains encoded source bytes until a coordinate-conversion policy is admitted"
    );
}

#[test]
fn default_values_control_preserves_raw_absence_without_device_default_realization() {
    let inspection = inspect_binary_cgm_file(fixture("DEFVAL01.cgm"), DecodeLimits::default())
        .expect("DEFVAL01 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("DEFVAL01 should contain one picture");

    assert_eq!(picture.primitives.len(), 10);
    assert_eq!(picture.cell_arrays.len(), 1);
    assert_eq!(picture.attributes.len(), 5);
    assert!(picture.primitives[..3].iter().all(|primitive| {
        primitive.attribute_count == 0
            && primitive.state.is_default()
            && primitive.controls.clip_rectangle.is_none()
            && primitive.controls.clip_indicator.is_none()
    }));
    assert!(matches!(
        picture.primitives[0].kind,
        CgmPrimitiveKind::Polyline { .. }
    ));
    assert!(matches!(
        picture.primitives[1].kind,
        CgmPrimitiveKind::Polymarker { .. }
    ));
    assert!(matches!(
        picture.primitives[2].kind,
        CgmPrimitiveKind::Rectangle { .. }
    ));
    assert!(picture.cell_arrays.iter().all(|record| {
        record.attribute_count == 0
            && record.state.is_default()
            && record.controls.clip_rectangle.is_none()
            && record.controls.clip_indicator.is_none()
    }));
    assert!(picture.primitives[3..]
        .iter()
        .all(|primitive| primitive.attribute_count >= 3));
}

#[test]
fn metafile_defaults_replacement_control_remains_a_deferred_source_boundary() {
    let inspection = inspect_binary_cgm_file(fixture("MDRTST01.cgm"), DecodeLimits::default())
        .expect("MDRTST01 should inspect without applying defaults replacement");
    assert_eq!(inspection.metafile_defaults_replacements.len(), 1);
    let replacement = &inspection.metafile_defaults_replacements[0];
    assert!(!replacement.parameters.is_empty());
    assert_eq!(replacement.embedded_elements.len(), 1);
    assert_eq!(replacement.embedded_elements[0].payload_offset, 0);
    assert_eq!(replacement.embedded_elements[0].class, 5);
    assert_eq!(replacement.embedded_elements[0].id, 6);
    assert_eq!(replacement.embedded_elements[0].parameter_length, 2);
    assert!(inspection.elements.iter().any(|element| {
        element.class == 1 && element.id == 12 && element.support == ElementSupport::Descriptor
    }));
    assert!(inspection
        .diagnostics
        .iter()
        .all(|diagnostic| !(diagnostic.class == 1 && diagnostic.id == 12)));
    assert!(inspection.pictures[0]
        .primitives
        .iter()
        .any(|primitive| matches!(primitive.kind, CgmPrimitiveKind::Polymarker { .. })));
}

#[test]
fn multiple_metafile_defaults_replacements_remain_deferred_source_boundaries() {
    let inspection = inspect_binary_cgm_file(fixture("MDRTST02.cgm"), DecodeLimits::default())
        .expect("MDRTST02 should inspect without applying defaults replacements");
    assert_eq!(
        inspection
            .elements
            .iter()
            .filter(|element| element.class == 1 && element.id == 12)
            .count(),
        2
    );
    assert_eq!(inspection.metafile_defaults_replacements.len(), 2);
    let replacements = &inspection.metafile_defaults_replacements;
    assert!(replacements
        .iter()
        .all(|replacement| !replacement.parameters.is_empty()));
    assert_eq!(
        replacements
            .iter()
            .map(|replacement| replacement.embedded_elements.len())
            .collect::<Vec<_>>(),
        vec![17, 16]
    );
    assert_eq!(replacements[0].embedded_elements[16].payload_offset, 144);
    assert_eq!(replacements[0].embedded_elements[16].class, 5);
    assert_eq!(replacements[0].embedded_elements[16].id, 29);
    assert_eq!(replacements[0].embedded_elements[16].parameter_length, 1);
    assert_eq!(replacements[1].embedded_elements[15].payload_offset, 82);
    assert_eq!(replacements[1].embedded_elements[15].class, 5);
    assert_eq!(replacements[1].embedded_elements[15].id, 23);
    assert_eq!(replacements[1].embedded_elements[15].parameter_length, 1);
    assert!(inspection
        .diagnostics
        .iter()
        .all(|diagnostic| !(diagnostic.class == 1 && diagnostic.id == 12)));
}

#[test]
fn selected_append_text_fixture_preserves_text_source_records_without_rendering_them() {
    let inspection = inspect_binary_cgm_file(fixture("APNTXT01.cgm"), DecodeLimits::default())
        .expect("selected append-text fixture should inspect");
    assert!(inspection.elements.iter().any(|element| {
        element.class == 4 && element.id == 6 && element.support == ElementSupport::Text
    }));
    assert!(!inspection
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.class == 4 && matches!(diagnostic.id, 5 | 6)));

    let records = &inspection.pictures[0].text_records;
    assert_eq!(
        records.len(),
        12,
        "fixture should retain all text source records"
    );
    assert!(records
        .iter()
        .all(|record| record.source_offset < inspection.source_bytes));
    assert!(records
        .iter()
        .all(|record| record.attribute_count <= inspection.pictures[0].attributes.len()));
    assert!(matches!(
        records.first().map(|record| &record.kind),
        Some(CgmTextRecordKind::Restricted { text, .. }) if text == "Restricted text"
    ));
    assert!(matches!(
        records.iter().find(|record| matches!(record.kind, CgmTextRecordKind::Append { .. })).map(|record| &record.kind),
        Some(CgmTextRecordKind::Append { text, .. }) if text == " gjhi"
    ));
    assert!(
        inspection.pictures[0]
            .primitives
            .iter()
            .all(|primitive| primitive.source_offset < inspection.source_bytes),
        "text preservation must not corrupt surrounding geometry source records"
    );
}

#[test]
fn selected_character_height_fixture_preserves_text_state_without_layout() {
    let inspection = inspect_binary_cgm_file(fixture("CHRHGT01.cgm"), DecodeLimits::default())
        .expect("selected character-height fixture should inspect");
    let picture = &inspection.pictures[0];

    let heights = picture
        .attributes
        .iter()
        .filter_map(|attribute| match &attribute.value {
            CgmAttributeValue::CharacterHeight { value } => Some(*value),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(heights, vec![100, 50, 25, 10, 19, 10]);
    assert!(picture.attributes.iter().any(|attribute| matches!(
        &attribute.value,
        CgmAttributeValue::CharacterOrientation {
            up: [0, 1],
            base: [1, 0],
        }
    )));
    assert!(picture.attributes.iter().any(|attribute| matches!(
        &attribute.value,
        CgmAttributeValue::TextAlignment {
            horizontal: 3,
            vertical: 0,
            continuous_horizontal: [0, 0, 0, 0],
            continuous_vertical: [0, 0, 0, 0],
        }
    )));
    assert!(picture.text_records.iter().any(|record| {
        record.state.character_orientation.is_some() && record.state.text_alignment.is_some()
    }));
    assert!(picture.text_records.iter().all(|record| {
        record.state.character_height.is_some()
            || record.state.character_orientation.is_none() && record.state.text_alignment.is_none()
    }));
    assert!(!inspection.elements.iter().any(|element| {
        element.class == 5
            && matches!(element.id, 15 | 16 | 18)
            && element.support == ElementSupport::Unsupported
    }));
}

#[test]
fn selected_character_orientation_fixture_preserves_source_state_without_layout() {
    let inspection = inspect_binary_cgm_file(fixture("CHRORI01.cgm"), DecodeLimits::default())
        .expect("selected character-orientation fixture should inspect");
    let picture = &inspection.pictures[0];

    assert!(picture.attributes.iter().any(|attribute| matches!(
        &attribute.value,
        CgmAttributeValue::CharacterOrientation { .. }
    )));
    assert!(picture
        .text_records
        .iter()
        .any(|record| record.state.character_orientation.is_some()));
    assert!(inspection.elements.iter().any(|element| {
        element.class == 5 && element.id == 16 && element.support == ElementSupport::Attribute
    }));
}

#[test]
fn selected_text_alignment_fixture_preserves_source_state_without_layout() {
    let inspection = inspect_binary_cgm_file(fixture("TXTALN01.cgm"), DecodeLimits::default())
        .expect("selected text-alignment fixture should inspect");
    let picture = &inspection.pictures[0];

    assert!(picture
        .attributes
        .iter()
        .any(|attribute| matches!(&attribute.value, CgmAttributeValue::TextAlignment { .. })));
    assert!(picture
        .text_records
        .iter()
        .any(|record| record.state.text_alignment.is_some()));
    assert!(inspection.elements.iter().any(|element| {
        element.class == 5 && element.id == 18 && element.support == ElementSupport::Attribute
    }));
}

#[test]
fn selected_character_spacing_fixture_preserves_encoded_source_state_without_layout() {
    let inspection = inspect_binary_cgm_file(fixture("CHRSPA01.cgm"), DecodeLimits::default())
        .expect("selected character-spacing fixture should inspect");
    let picture = &inspection.pictures[0];

    assert!(picture.attributes.iter().any(|attribute| matches!(
        &attribute.value,
        CgmAttributeValue::CharacterSpacing { bytes } if !bytes.is_empty()
    )));
    assert!(picture
        .text_records
        .iter()
        .any(|record| record.state.character_spacing.is_some()));
    assert!(inspection.elements.iter().any(|element| {
        element.class == 5 && element.id == 13 && element.support == ElementSupport::Attribute
    }));
}

#[test]
fn selected_text_path_fixture_preserves_direction_source_state_without_layout() {
    let inspection = inspect_binary_cgm_file(fixture("TXTPTH01.cgm"), DecodeLimits::default())
        .expect("selected text-path fixture should inspect");
    let picture = &inspection.pictures[0];

    assert!(picture.attributes.iter().any(|attribute| matches!(
        &attribute.value,
        CgmAttributeValue::TextPath { value } if *value <= 3
    )));
    assert!(picture
        .text_records
        .iter()
        .any(|record| record.state.text_path.is_some()));
    assert!(inspection.elements.iter().any(|element| {
        element.class == 5 && element.id == 17 && element.support == ElementSupport::Attribute
    }));
}

#[test]
fn selected_cell_array_fixture_preserves_its_raster_header_without_decoding_pixels() {
    let inspection = inspect_binary_cgm_file(fixture("CELARY01.cgm"), DecodeLimits::default())
        .expect("selected cell-array fixture should inspect");
    assert!(inspection.elements.iter().any(|element| {
        element.class == 4 && element.id == 9 && element.support == ElementSupport::Raster
    }));
    assert!(!inspection
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.class == 4 && diagnostic.id == 9));
    let record = inspection.pictures[0]
        .cell_arrays
        .first()
        .expect("fixture should preserve one cell array header");
    assert_eq!(record.first, [400, 700]);
    assert_eq!(record.second, [600, 500]);
    assert_eq!(record.third, [600, 700]);
    assert_eq!(record.dimensions, [2, 2]);
    assert_eq!(record.local_color_precision, 8);
    assert_eq!(record.representation, 0);
    assert_eq!(record.payload_bytes, 12);
    assert!(
        inspection.pictures.iter().all(|picture| {
            picture
                .primitives
                .iter()
                .all(|primitive| primitive.source_offset < inspection.source_bytes)
        }),
        "deferred cell-array records must not corrupt the surrounding picture lifecycle"
    );
}

#[test]
fn selected_primitives_capture_their_explicit_cgm_presentation_state() {
    let line_type = inspect_binary_cgm_file(fixture("LINSTL02.cgm"), DecodeLimits::default())
        .expect("selected line-type fixture should inspect");
    assert!(
        line_type
            .pictures
            .iter()
            .flat_map(|picture| &picture.primitives)
            .any(|primitive| primitive.state.line_type == Some(2)),
        "LINSTL02 must attach its source dash line type to later primitives"
    );
    let paths = lower_picture_primitives(&line_type.pictures[0])
        .expect("LINSTL02 should preserve ordinary open paths");
    assert!(paths.iter().any(|primitive| {
        primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
            && primitive.state.line_type == Some(2)
    }));

    let arrow_type = inspect_binary_cgm_file(fixture("LINSTL06.cgm"), DecodeLimits::default())
        .expect("selected arrow line-type fixture should inspect");
    let arrow_paths = lower_picture_primitives(&arrow_type.pictures[0])
        .expect("LINSTL06 should preserve ordinary open paths");
    assert!(arrow_paths.iter().any(|primitive| {
        primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
            && primitive.state.line_type == Some(6)
            && primitive.topology == CgmPrimitiveTopology::Open
    }), "LINSTL06 must retain arrow line type as source state without creating generic arrow geometry");

    let line_caps = inspect_binary_cgm_file(fixture("LINCAP01.cgm"), DecodeLimits::default())
        .expect("selected line-cap fixture should inspect");
    let capped_primitives = line_caps
        .pictures
        .iter()
        .flat_map(|picture| &picture.primitives)
        .filter(|primitive| primitive.state.line_cap.is_some())
        .count();
    assert!(
        capped_primitives > 0,
        "LINCAP01 should attach its explicit cap state to later primitives"
    );

    let interior = inspect_binary_cgm_file(fixture("INTSTL01.cgm"), DecodeLimits::default())
        .expect("selected interior-style fixture should inspect");
    assert!(interior
        .pictures
        .iter()
        .flat_map(|picture| &picture.primitives)
        .any(|primitive| {
            primitive.state.interior_style.is_some()
                || primitive.state.fill_color.is_some()
                || primitive.state.edge_visible.is_some()
        }));

    let edge_types = inspect_binary_cgm_file(fixture("edgstl01.cgm"), DecodeLimits::default())
        .expect("selected edge-type fixture should inspect");
    let observed = edge_types
        .pictures
        .iter()
        .flat_map(|picture| &picture.primitives)
        .filter_map(|primitive| primitive.state.edge_type)
        .collect::<BTreeSet<_>>();
    assert_eq!(observed, BTreeSet::from([2, 3, 4, 5]));
    assert!(edge_types.pictures[0]
        .primitives
        .iter()
        .any(|primitive| primitive.state.edge_type.is_none()),
        "EDGSTL01's type-1 default must remain absent rather than be invented as explicit source state"
    );
    let paths = lower_picture_primitives(&edge_types.pictures[0])
        .expect("edge-type source fixture should retain ordinary vector paths");
    assert!(paths.iter().all(|primitive| primitive.path.is_finite()));

    let edge_colors = inspect_binary_cgm_file(fixture("EDGCOL01.cgm"), DecodeLimits::default())
        .expect("selected edge-color fixture should inspect");
    assert!(
        edge_colors
            .pictures
            .iter()
            .flat_map(|picture| &picture.primitives)
            .filter_map(|primitive| primitive.state.edge_color.as_ref())
            .any(|color| matches!(color, CgmColor::Indexed(_))),
        "EDGCOL01 must retain explicit indexed edge-colour source state"
    );
}

#[test]
fn selected_line_cap_comparison_preserves_distinct_encoded_source_state() {
    let inspection = inspect_binary_cgm_file(fixture("LINCAP02.cgm"), DecodeLimits::default())
        .expect("LINCAP02 should inspect without interpreting line caps");
    let observed = inspection
        .pictures
        .iter()
        .flat_map(|picture| &picture.primitives)
        .filter_map(|primitive| primitive.state.line_cap.clone())
        .collect::<BTreeSet<_>>();

    assert_eq!(
        observed,
        BTreeSet::from([
            vec![0, 2, 0, 2],
            vec![0, 2, 0, 3],
            vec![0, 3, 0, 2],
            vec![0, 3, 0, 3],
            vec![0, 4, 0, 2],
            vec![0, 4, 0, 3],
        ]),
        "LINCAP02 must retain each authored line-end/dash-cap pair exactly"
    );
    assert!(inspection.pictures.iter().any(|picture| {
        lower_picture_primitives(picture).is_ok_and(|primitives| {
            primitives.iter().any(|primitive| {
                primitive.topology == CgmPrimitiveTopology::Open
                    && primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
                    && primitive.state.line_cap.is_some()
                    && primitive.path.is_finite()
            })
        })
    }));
}

#[test]
fn polygon_set_records_and_clipping_controls_remain_explicit_source_state() {
    let polygon_set = inspect_binary_cgm_file(fixture("PLGSET01.cgm"), DecodeLimits::default())
        .expect("selected polygon-set fixture should inspect");
    let records = polygon_set.pictures[0]
        .primitives
        .iter()
        .find_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::PolygonSet { records } => Some(records),
            _ => None,
        })
        .expect("PLGSET01 should preserve point/flag records");
    assert_eq!(records.len(), 6);
    assert_eq!(records[0].point, [200, 400]);
    assert_eq!(records[2].point, [800, 400]);
    assert_eq!(
        records.iter().map(|record| record.edge).collect::<Vec<_>>(),
        vec![
            CgmPolygonSetEdgeFlag::Visible,
            CgmPolygonSetEdgeFlag::Invisible,
            CgmPolygonSetEdgeFlag::CloseVisible,
            CgmPolygonSetEdgeFlag::Visible,
            CgmPolygonSetEdgeFlag::Visible,
            CgmPolygonSetEdgeFlag::CloseInvisible,
        ],
        "PLGSET01 preserves the outer boundary and triangular cut-out edge semantics"
    );
    let error = lower_picture_primitives(&polygon_set.pictures[0])
        .expect_err("polygon-set topology must not lower as an ordinary polygon");
    assert!(matches!(
        error,
        cgm_corpus::CgmError::UnsupportedPrimitiveLowering {
            kind: "polygon-set point/flag topology",
            ..
        }
    ));

    let clipping = inspect_binary_cgm_file(fixture("CLIPNG01.cgm"), DecodeLimits::default())
        .expect("selected clipping fixture should inspect");
    assert!(clipping.elements.iter().any(|element| {
        element.class == 3 && element.id == 5 && element.support == ElementSupport::Control
    }));
    assert!(clipping.elements.iter().any(|element| {
        element.class == 3 && element.id == 6 && element.support == ElementSupport::Control
    }));
    let picture = clipping
        .pictures
        .first()
        .expect("CLIPNG01 should contain a picture");
    assert_eq!(
        picture.controls.clip_rectangle,
        Some(CgmVdcExtent {
            first: [0, 0],
            second: [1000, 1000],
        })
    );
    assert_eq!(picture.controls.clip_indicator, Some(CgmClipIndicator::Off));
    assert!(picture.primitives.iter().all(|primitive| {
        primitive.controls.clip_rectangle == picture.controls.clip_rectangle
            && primitive.controls.clip_indicator == picture.controls.clip_indicator
    }));

    let additional = inspect_binary_cgm_file(fixture("CLIPNG02.cgm"), DecodeLimits::default())
        .expect("additional selected clipping fixture should inspect");
    let additional_picture = additional
        .pictures
        .first()
        .expect("CLIPNG02 should contain a picture");
    assert!(additional_picture.controls.clip_rectangle.is_some());
    assert_eq!(
        additional_picture.controls.clip_indicator,
        None,
        "CLIPNG02 has no explicit binary indicator record; its suite-described ON state requires a deferred CGM default interpretation"
    );
    assert!(additional_picture.primitives.iter().all(|primitive| {
        primitive.controls.clip_rectangle.is_some()
            && primitive.controls.clip_indicator != Some(CgmClipIndicator::On)
    }));
    assert!(additional_picture.primitives.iter().all(|primitive| {
        let effective = primitive
            .controls
            .resolve_documented_default_on_clip_indicator();
        effective.raw.is_none()
            && effective.effective == CgmClipIndicator::On
            && effective.resolution == CgmClipIndicatorResolution::DocumentedDefaultOn
    }));

    let explicit_off_subset =
        inspect_binary_cgm_file(fixture("CLIPNG03.cgm"), DecodeLimits::default())
            .expect("explicit-off subset clipping fixture should inspect");
    let picture = explicit_off_subset
        .pictures
        .first()
        .expect("CLIPNG03 should contain a picture");
    assert_eq!(picture.controls.clip_indicator, Some(CgmClipIndicator::Off));
    assert!(picture.controls.clip_rectangle.is_some());
    assert!(!picture.primitives.is_empty());
    assert!(picture.primitives.iter().all(|primitive| {
        primitive.controls.clip_indicator == Some(CgmClipIndicator::Off)
            && primitive.controls.clip_rectangle.is_some()
    }));

    let subset = inspect_binary_cgm_file(fixture("CLIPNG04.cgm"), DecodeLimits::default())
        .expect("subset clipping witness should inspect");
    let subset_picture = subset
        .pictures
        .first()
        .expect("CLIPNG04 should contain a picture");
    assert_eq!(
        subset_picture.controls.clip_indicator,
        None,
        "CLIPNG04 also omits an explicit indicator record; its suite-documented ON state requires deferred CGM default interpretation"
    );
    assert_eq!(
        subset_picture.controls.clip_rectangle,
        Some(CgmVdcExtent {
            first: [0, 0],
            second: [1000, 1000],
        }),
        "the final picture control is full extent after the subset-controlled primitives"
    );
    let active_subset = Some(CgmVdcExtent {
        first: [175, 250],
        second: [750, 950],
    });
    let subset_primitives = subset_picture
        .primitives
        .iter()
        .filter(|primitive| matches!(primitive.source_element, 37 | 40))
        .collect::<Vec<_>>();
    assert_eq!(
        subset_primitives.len(),
        2,
        "CLIPNG04 must retain both graphics primitives authored under the subset control"
    );
    assert!(
        subset_primitives.iter().all(|primitive| {
            primitive.controls.clip_rectangle == active_subset
                && primitive.controls.clip_indicator.is_none()
        }),
        "CLIPNG04 must retain the subset control on its affected primitive snapshots"
    );
    assert!(subset_primitives.iter().all(|primitive| {
        let effective = primitive
            .controls
            .resolve_documented_default_on_clip_indicator();
        effective.raw.is_none()
            && effective.effective == CgmClipIndicator::On
            && effective.resolution == CgmClipIndicatorResolution::DocumentedDefaultOn
    }));
    assert!(
        subset_picture.cell_arrays.iter().any(|cell_array| {
            cell_array.source_element == 41
                && cell_array.controls.clip_rectangle == active_subset
                && cell_array.controls.clip_indicator.is_none()
        }),
        "CLIPNG04 must retain the subset control on its affected cell-array snapshot"
    );

    let multiple = inspect_binary_cgm_file(fixture("CLIPNG05.cgm"), DecodeLimits::default())
        .expect("multiple-area clipping witness should inspect");
    let multiple_picture = multiple
        .pictures
        .first()
        .expect("CLIPNG05 should contain a picture");
    let first_clip = Some(CgmVdcExtent {
        first: [100, 600],
        second: [400, 900],
    });
    let second_clip = Some(CgmVdcExtent {
        first: [600, 100],
        second: [900, 400],
    });
    let first_primitive = multiple_picture
        .primitives
        .iter()
        .find(|primitive| primitive.source_element == 32)
        .expect("CLIPNG05 should retain the first clipped diagonal");
    let second_primitive = multiple_picture
        .primitives
        .iter()
        .find(|primitive| primitive.source_element == 34)
        .expect("CLIPNG05 should retain the second clipped diagonal");
    assert_eq!(first_primitive.controls.clip_rectangle, first_clip);
    assert_eq!(second_primitive.controls.clip_rectangle, second_clip);
    assert_eq!(first_primitive.controls.clip_indicator, None);
    assert_eq!(second_primitive.controls.clip_indicator, None);
    assert_ne!(
        first_primitive.controls.clip_rectangle, second_primitive.controls.clip_rectangle,
        "multiple clip areas must remain distinct source snapshots rather than one picture-level control"
    );
}

#[test]
fn polygon_set_edge_visibility_control_preserves_open_source_edge_records() {
    let inspection = inspect_binary_cgm_file(fixture("PLGSET02.cgm"), DecodeLimits::default())
        .expect("PLGSET02 should inspect");
    let picture = inspection
        .pictures
        .first()
        .expect("PLGSET02 should contain one picture");
    let flags = picture
        .primitives
        .iter()
        .filter_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::PolygonSet { records } => Some(records),
            _ => None,
        })
        .flatten()
        .map(|record| record.edge)
        .collect::<Vec<_>>();

    assert!(
        !flags.is_empty(),
        "PLGSET02 should preserve polygon-set records"
    );
    assert!(flags.contains(&CgmPolygonSetEdgeFlag::Visible));
    assert!(flags.contains(&CgmPolygonSetEdgeFlag::Invisible));
    assert!(
        flags.iter().all(|flag| {
            !matches!(
                flag,
                CgmPolygonSetEdgeFlag::CloseVisible | CgmPolygonSetEdgeFlag::CloseInvisible
            )
        }),
        "the independent open-edge control must not fabricate a close-edge flag"
    );
}

#[test]
fn selected_polyline_and_polygon_preserve_source_points_before_vector_lowering() {
    let polyline = inspect_binary_cgm_file(fixture("POLYLN01.cgm"), DecodeLimits::default())
        .expect("selected polyline fixture should inspect");
    let lines = polyline.pictures[0]
        .primitives
        .iter()
        .filter_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::Polyline { points } => Some((primitive, points)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(!lines.is_empty(), "POLYLN01 should preserve polylines");
    assert!(lines.iter().all(|(_, points)| !points.is_empty()));
    assert!(polyline
        .elements
        .iter()
        .any(|element| element.support == ElementSupport::Primitive));

    let polygon = inspect_binary_cgm_file(fixture("POLYGN01.cgm"), DecodeLimits::default())
        .expect("selected polygon fixture should inspect");
    let polygons = polygon.pictures[0]
        .primitives
        .iter()
        .filter_map(|primitive| match &primitive.kind {
            CgmPrimitiveKind::Polygon { points } => Some(points),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(!polygons.is_empty(), "POLYGN01 should preserve polygons");
    assert!(polygons.iter().all(|points| points.len() >= 3));
}

#[test]
fn selected_primitives_lower_through_the_shared_vector_contract() {
    let polyline = inspect_binary_cgm_file(fixture("POLYLN01.cgm"), DecodeLimits::default())
        .expect("selected polyline fixture should inspect");
    let paths = lower_picture_primitives(&polyline.pictures[0])
        .expect("POLYLN01 straight primitives should lower");
    assert!(!paths.is_empty());
    assert!(paths.iter().all(|primitive| primitive.path.is_finite()));
    assert!(paths
        .iter()
        .any(|primitive| primitive.topology == CgmPrimitiveTopology::Open));

    let polygon = inspect_binary_cgm_file(fixture("POLYGN01.cgm"), DecodeLimits::default())
        .expect("selected polygon fixture should inspect");
    let paths =
        lower_picture_primitives(&polygon.pictures[0]).expect("POLYGN01 primitives should lower");
    assert!(paths.iter().any(|primitive| {
        primitive.topology == CgmPrimitiveTopology::Closed
            && primitive.path.contours[0].points.len() >= 3
            && primitive.path.is_finite()
    }));

    let polygon_comparison =
        inspect_binary_cgm_file(fixture("POLYGN02.cgm"), DecodeLimits::default())
            .expect("POLYGN02 should inspect");
    let paths = lower_picture_primitives(&polygon_comparison.pictures[0])
        .expect("POLYGN02 primitives should lower through the existing vector contract");
    assert!(paths.iter().any(|primitive| {
        primitive.topology == CgmPrimitiveTopology::Closed
            && primitive.path.contours.iter().all(|contour| {
                contour.closed
                    && contour.points.len() >= 3
                    && contour
                        .points
                        .iter()
                        .all(|point| point[0].is_finite() && point[1].is_finite())
            })
            && primitive.path.is_finite()
    }));

    let polygon_comparison =
        inspect_binary_cgm_file(fixture("POLYGN03.cgm"), DecodeLimits::default())
            .expect("POLYGN03 should inspect");
    let paths = lower_picture_primitives(&polygon_comparison.pictures[0])
        .expect("POLYGN03 primitives should lower through the existing vector contract");
    assert!(paths.iter().any(|primitive| {
        primitive.topology == CgmPrimitiveTopology::Closed
            && primitive.path.contours.iter().all(|contour| {
                contour.closed
                    && contour.points.len() >= 3
                    && contour
                        .points
                        .iter()
                        .all(|point| point[0].is_finite() && point[1].is_finite())
            })
            && primitive.path.is_finite()
    }));

    let rectangle = inspect_binary_cgm_file(fixture("RCTNGL01.cgm"), DecodeLimits::default())
        .expect("selected rectangle fixture should inspect");
    let paths = lower_picture_primitives(&rectangle.pictures[0])
        .expect("RCTNGL01 straight primitives should lower");
    assert!(paths
        .iter()
        .any(|primitive| primitive.topology == CgmPrimitiveTopology::Closed));

    let circle = inspect_binary_cgm_file(fixture("CIRCLE01.cgm"), DecodeLimits::default())
        .expect("selected circle fixture should inspect");
    let paths = lower_picture_primitives(&circle.pictures[0])
        .expect("CIRCLE01 should lower through deterministic flattening");
    assert!(paths.iter().any(|primitive| {
        primitive.topology == CgmPrimitiveTopology::Closed
            && primitive.path.contours[0].points.len() == 32
    }));

    for name in ["ELLIPS01.cgm", "ELLIPS02.cgm", "ELLIPS03.cgm"] {
        let ellipse = inspect_binary_cgm_file(fixture(name), DecodeLimits::default())
            .unwrap_or_else(|error| panic!("{name} should inspect: {error}"));
        let paths = lower_picture_primitives(&ellipse.pictures[0]).unwrap_or_else(|error| {
            panic!("{name} should lower through conjugate-diameter flattening: {error}")
        });
        assert!(paths.iter().any(|primitive| {
            primitive.topology == CgmPrimitiveTopology::Closed
                && primitive.path.contours[0].points.len() == 32
                && primitive.path.is_finite()
        }));
    }

    let edge_width_ellipse =
        inspect_binary_cgm_file(fixture("ELLIPS03.cgm"), DecodeLimits::default())
            .expect("selected edge-width ellipse fixture should inspect");
    assert!(
        edge_width_ellipse.pictures[0]
            .primitives
            .iter()
            .any(|primitive| primitive.state.edge_width.is_some()),
        "ELLIPS03 must retain its explicit source edge-width state beside vector geometry"
    );

    for name in ["CIRARC01.cgm", "ELLARC01.cgm"] {
        let inspection = inspect_binary_cgm_file(fixture(name), DecodeLimits::default())
            .unwrap_or_else(|error| panic!("{name} should inspect: {error}"));
        let paths = lower_picture_primitives(&inspection.pictures[0])
            .unwrap_or_else(|error| panic!("{name} should lower: {error}"));
        assert!(paths.iter().any(|primitive| {
            primitive.topology == CgmPrimitiveTopology::Open
                && primitive.path.contours[0].points.len() == 33
                && primitive.path.is_finite()
        }));
    }
}

#[test]
fn selected_lowering_keeps_fill_edge_and_stroke_intent_distinct() {
    let line = inspect_binary_cgm_file(fixture("POLYLN01.cgm"), DecodeLimits::default())
        .expect("selected polyline fixture should inspect");
    let line_primitives = lower_picture_primitives(&line.pictures[0])
        .expect("selected polyline fixture should lower");
    assert!(line_primitives.iter().any(|primitive| {
        primitive.topology == CgmPrimitiveTopology::Open
            && primitive.presentation.stroke == CgmStrokeIntent::SourceDefined
            && primitive.presentation.fill == CgmFillIntent::NotApplicable
            && primitive.presentation.edge == CgmEdgeIntent::NotApplicable
    }));

    let polygon = inspect_binary_cgm_file(fixture("INTSTL01.cgm"), DecodeLimits::default())
        .expect("selected interior-style fixture should inspect");
    let polygon_primitives = lower_picture_primitives(&polygon.pictures[0])
        .expect("selected interior-style fixture should lower");
    assert!(polygon_primitives.iter().any(|primitive| {
        primitive.topology == CgmPrimitiveTopology::Closed
            && primitive.presentation.fill == CgmFillIntent::SourceSolid
            && matches!(
                primitive.presentation.edge,
                CgmEdgeIntent::SourceVisible | CgmEdgeIntent::SourceHidden
            )
            && primitive.presentation.stroke == CgmStrokeIntent::NotApplicable
    }));
}

#[test]
fn selected_state_fixtures_lower_without_claiming_paint_or_clip_execution() {
    for name in [
        "INTSTL01.cgm",
        "LINCAP01.cgm",
        "LNJOIN01.cgm",
        "CLIPNG01.cgm",
        "COLRMD01.cgm",
    ] {
        let inspection = inspect_binary_cgm_file(fixture(name), DecodeLimits::default())
            .unwrap_or_else(|error| panic!("{name} should inspect: {error}"));
        let picture = inspection
            .pictures
            .first()
            .unwrap_or_else(|| panic!("{name} should contain a picture"));
        let primitives = lower_picture_primitives(picture)
            .unwrap_or_else(|error| panic!("{name} should lower its admitted primitives: {error}"));
        assert!(
            !primitives.is_empty(),
            "{name} should lower at least one source primitive"
        );
        assert!(
            primitives
                .iter()
                .all(|primitive| primitive.path.is_finite()),
            "{name} should not produce non-finite vector geometry"
        );
    }
}

#[test]
fn selected_vector_lowering_is_repeatable_and_has_finite_bounds() {
    for name in [
        "POLYLN01.cgm",
        "POLYGN01.cgm",
        "POLYGN02.cgm",
        "POLYGN03.cgm",
        "RCTNGL01.cgm",
        "CIRCLE01.cgm",
        "ELLIPS01.cgm",
        "CIRARC01.cgm",
        "ELLARC01.cgm",
    ] {
        let inspection = inspect_binary_cgm_file(fixture(name), DecodeLimits::default())
            .unwrap_or_else(|error| panic!("{name} should inspect: {error}"));
        let first = lower_picture_primitives(&inspection.pictures[0])
            .unwrap_or_else(|error| panic!("{name} should lower: {error}"));
        let second = lower_picture_primitives(&inspection.pictures[0])
            .unwrap_or_else(|error| panic!("{name} should lower repeatedly: {error}"));

        assert_eq!(first, second, "{name} lowering should be deterministic");
        assert!(
            first.iter().all(|primitive| {
                primitive.path.is_finite() && primitive.path.bounds().is_some()
            }),
            "{name} paths should retain finite structural bounds"
        );
    }
}

#[test]
fn selected_closed_primitives_preserve_source_parameters_before_vector_lowering() {
    let rectangle = inspect_binary_cgm_file(fixture("RCTNGL01.cgm"), DecodeLimits::default())
        .expect("selected rectangle fixture should inspect");
    assert!(rectangle.pictures[0]
        .primitives
        .iter()
        .any(|primitive| matches!(primitive.kind, CgmPrimitiveKind::Rectangle { .. })));

    let circle = inspect_binary_cgm_file(fixture("CIRCLE01.cgm"), DecodeLimits::default())
        .expect("selected circle fixture should inspect");
    assert!(circle.pictures[0]
        .primitives
        .iter()
        .any(|primitive| matches!(
            primitive.kind,
            CgmPrimitiveKind::Circle { radius, .. } if radius > 0
        )));

    let ellipse = inspect_binary_cgm_file(fixture("ELLIPS01.cgm"), DecodeLimits::default())
        .expect("selected ellipse fixture should inspect");
    assert!(ellipse.pictures[0]
        .primitives
        .iter()
        .any(|primitive| matches!(primitive.kind, CgmPrimitiveKind::Ellipse { .. })));

    let circular_arc = inspect_binary_cgm_file(fixture("CIRARC01.cgm"), DecodeLimits::default())
        .expect("selected circular arc fixture should inspect");
    assert!(circular_arc.pictures[0]
        .primitives
        .iter()
        .any(|primitive| matches!(
            primitive.kind,
            CgmPrimitiveKind::CircularArc { radius, .. } if radius > 0
        )));

    let elliptical_arc = inspect_binary_cgm_file(fixture("ELLARC01.cgm"), DecodeLimits::default())
        .expect("selected elliptical arc fixture should inspect");
    assert!(elliptical_arc.pictures[0]
        .primitives
        .iter()
        .any(|primitive| matches!(primitive.kind, CgmPrimitiveKind::EllipticalArc { .. })));
}

#[test]
fn circular_arc_preserves_counter_clockwise_source_endpoints() {
    let inspection = inspect_binary_cgm_file(fixture("CIRARC01.cgm"), DecodeLimits::default())
        .expect("selected circular arc fixture should inspect");
    let picture = &inspection.pictures[0];
    let source = picture
        .primitives
        .iter()
        .find(|primitive| matches!(primitive.kind, CgmPrimitiveKind::CircularArc { .. }))
        .expect("fixture should contain a circular arc");
    let lowered = cgm_corpus::lower_primitive(
        source,
        picture.descriptor.vdc_extent.expect("fixture VDC extent"),
    )
    .expect("circular arc should lower");
    let points = &lowered.path.contours[0].points;

    assert_eq!(lowered.topology, CgmPrimitiveTopology::Open);
    assert_eq!(points.len(), 33);
    // The first CIRARC01 arc has center=(125,800), start=(100,0),
    // end=(0,100), and VDC extent=(0,0)..(1000,1000). The adapted path
    // therefore starts at (225,800) and ends at (125,900), preserving the
    // source counter-clockwise sweep in the fixture's VDC coordinate order.
    assert_close(points[0], [0.225, 0.8]);
    assert_close(points[16], [0.195_710_69, 0.870_710_7]);
    assert_close(*points.last().expect("arc endpoint"), [0.125, 0.9]);
}

#[test]
fn elliptical_arc_preserves_source_derived_endpoints_and_bounds() {
    let inspection = inspect_binary_cgm_file(fixture("ELLARC01.cgm"), DecodeLimits::default())
        .expect("selected elliptical arc fixture should inspect");
    let picture = &inspection.pictures[0];
    let extent = picture.descriptor.vdc_extent.expect("fixture VDC extent");
    let source = picture
        .primitives
        .iter()
        .find(|primitive| matches!(primitive.kind, CgmPrimitiveKind::EllipticalArc { .. }))
        .expect("fixture should contain an elliptical arc");
    let (center, start_vector, end_vector) = match source.kind {
        CgmPrimitiveKind::EllipticalArc {
            center,
            start_vector,
            end_vector,
            ..
        } => (center, start_vector, end_vector),
        _ => unreachable!("selected source is an elliptical arc"),
    };
    let lowered = cgm_corpus::lower_primitive(source, extent).expect("elliptical arc should lower");
    let points = &lowered.path.contours[0].points;
    let expected_start = extent
        .normalize([center[0] + start_vector[0], center[1] + start_vector[1]])
        .expect("source start point should normalize");
    let expected_end = extent
        .normalize([center[0] + end_vector[0], center[1] + end_vector[1]])
        .expect("source end point should normalize");

    assert_eq!(lowered.topology, CgmPrimitiveTopology::Open);
    assert_eq!(points.len(), 33);
    assert_close(points[0], expected_start);
    assert_close(*points.last().expect("arc endpoint"), expected_end);
    let (minimum, maximum) = lowered.path.bounds().expect("arc should have bounds");
    for endpoint in [expected_start, expected_end] {
        assert!(
            endpoint[0] >= minimum[0]
                && endpoint[0] <= maximum[0]
                && endpoint[1] >= minimum[1]
                && endpoint[1] <= maximum[1],
            "endpoint {endpoint:?} must remain inside the lowered arc bounds"
        );
    }
}

#[test]
fn rotated_elliptical_arc_preserves_source_derived_endpoints_and_bounds() {
    let inspection = inspect_binary_cgm_file(fixture("ELLARC02.cgm"), DecodeLimits::default())
        .expect("rotated elliptical-arc control should inspect");
    let picture = &inspection.pictures[0];
    let extent = picture.descriptor.vdc_extent.expect("fixture VDC extent");
    let source = picture
        .primitives
        .iter()
        .find(|primitive| matches!(primitive.kind, CgmPrimitiveKind::EllipticalArc { .. }))
        .expect("fixture should contain an elliptical arc");
    let (center, start_vector, end_vector) = match source.kind {
        CgmPrimitiveKind::EllipticalArc {
            center,
            start_vector,
            end_vector,
            ..
        } => (center, start_vector, end_vector),
        _ => unreachable!("selected source is an elliptical arc"),
    };
    let lowered = cgm_corpus::lower_primitive(source, extent)
        .expect("rotated elliptical arc should lower through the existing vector boundary");
    let points = &lowered.path.contours[0].points;

    assert_eq!(lowered.topology, CgmPrimitiveTopology::Open);
    assert_eq!(points.len(), 33);
    // Unlike ELLARC01, this fixture supplies ray directions that do not already
    // terminate on the rotated ellipse. CGM uses them to select the ellipse
    // intersections, so preservation means the lowered endpoints stay on the
    // same center-relative source rays rather than equalling the raw vectors.
    let normalized_center = extent.normalize(center).expect("center should normalize");
    let normalized_start_direction = extent
        .normalize([center[0] + start_vector[0], center[1] + start_vector[1]])
        .expect("start direction should normalize");
    let normalized_end_direction = extent
        .normalize([center[0] + end_vector[0], center[1] + end_vector[1]])
        .expect("end direction should normalize");
    assert_same_ray(points[0], normalized_center, normalized_start_direction);
    assert_same_ray(
        *points.last().expect("arc endpoint"),
        normalized_center,
        normalized_end_direction,
    );
    assert!(points
        .iter()
        .all(|point| point.iter().all(|value| value.is_finite())));
    let (minimum, maximum) = lowered.path.bounds().expect("arc should have bounds");
    for endpoint in [points[0], *points.last().expect("arc endpoint")] {
        assert!(
            endpoint[0] >= minimum[0]
                && endpoint[0] <= maximum[0]
                && endpoint[1] >= minimum[1]
                && endpoint[1] <= maximum[1],
            "endpoint {endpoint:?} must remain inside the lowered arc bounds"
        );
    }
}

fn assert_same_ray(
    point: [f32; 2],
    normalized_center: [f32; 2],
    normalized_direction_point: [f32; 2],
) {
    let actual = [
        f64::from(point[0] - normalized_center[0]),
        f64::from(point[1] - normalized_center[1]),
    ];
    let expected = [
        f64::from(normalized_direction_point[0] - normalized_center[0]),
        f64::from(normalized_direction_point[1] - normalized_center[1]),
    ];
    let cross = actual[0] * expected[1] - actual[1] * expected[0];
    let dot = actual[0] * expected[0] + actual[1] * expected[1];
    assert!(
        cross.abs() <= 0.000_01,
        "endpoint must remain on source ray"
    );
    assert!(
        dot > 0.0,
        "endpoint must remain on the source ray's forward side"
    );
}

fn assert_close(actual: [f32; 2], expected: [f32; 2]) {
    for index in 0..2 {
        assert!(
            (actual[index] - expected[index]).abs() <= 0.000_001,
            "coordinate {index}: expected {}, got {}",
            expected[index],
            actual[index]
        );
    }
}
