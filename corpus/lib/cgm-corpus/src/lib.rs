//! Bounded structural inspection for the selected WebCGM corpus.
//!
//! The crate intentionally stops after CGM descriptor and presentation-state
//! inspection and provider-neutral primitive lowering. It makes source
//! framing, lifecycle, and source-to-vector failures observable without
//! admitting CGM concepts into an engine capability.

mod binary;
mod error;
mod lowering;
mod model;
mod s1000d;

pub use binary::{
    decode_binary_real_source_values, inspect_binary_cgm, inspect_binary_cgm_file,
    inspect_binary_cgm_framing, parameter_bytes, DecodeLimits,
};
pub use error::{CgmError, CgmResult};
pub use lowering::{
    lower_picture_primitives, lower_primitive, CgmEdgeIntent, CgmFillIntent,
    CgmPrimitivePresentation, CgmPrimitiveTopology, CgmStrokeIntent, CgmVectorPrimitive,
};
pub use model::{
    cgm_element_name, summarize_diagnostics, CgmArcClosure, CgmAttribute, CgmAttributeValue,
    CgmCellArrayRecord, CgmClipIndicator, CgmClipIndicatorResolution, CgmColor,
    CgmColorSelectionMode, CgmColorTableRecord, CgmColorValueExtent, CgmDeferredFeature,
    CgmDiagnostic, CgmDiagnosticCode, CgmEffectiveClipIndicator, CgmEffectiveInteriorStyle,
    CgmElement, CgmEncoding, CgmInspection, CgmInteriorStyle, CgmInteriorStyleResolution,
    CgmMetafileDefaultsReplacement, CgmMetafileDefaultsReplacementElement, CgmMetafileDescriptor,
    CgmPartition, CgmPatternTableRecord, CgmPicture, CgmPictureControlState, CgmPictureDescriptor,
    CgmPolygonSetEdgeFlag, CgmPolygonSetRecord, CgmPresentationState, CgmPrimitive,
    CgmPrimitiveKind, CgmRealPrecision, CgmRealSourceValue, CgmRealVdcExtent, CgmRealVdcPoint,
    CgmScalingMode, CgmSpecificationMode, CgmTextAlignment, CgmTextOrientation, CgmTextRecord,
    CgmTextRecordKind, CgmVdcExtent, CgmVdcExtentOrigin, CgmVdcType, DelimiterElement,
    ElementSupport,
};
pub use s1000d::{
    scan_s1000d_cgm_root, write_s1000d_scan_report, S1000dCgmFileCounts, S1000dCgmFileRecord,
    S1000dCgmScanError, S1000dCgmScanReport, S1000dCgmScanSummary, S1000dDeferredFeature,
    S1000dFailure, S1000dNumericProfile,
};
