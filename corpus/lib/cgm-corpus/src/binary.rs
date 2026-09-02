use std::{fs, path::Path};

use crate::{
    CgmArcClosure, CgmAttribute, CgmAttributeValue, CgmCellArrayRecord, CgmClipIndicator, CgmColor,
    CgmColorSelectionMode, CgmColorTableRecord, CgmDiagnostic, CgmDiagnosticCode, CgmElement,
    CgmEncoding, CgmError, CgmInspection, CgmMetafileDefaultsReplacement,
    CgmMetafileDefaultsReplacementElement, CgmMetafileDescriptor, CgmPartition,
    CgmPatternTableRecord, CgmPicture, CgmPictureControlState, CgmPictureDescriptor,
    CgmPolygonSetEdgeFlag, CgmPolygonSetRecord, CgmPresentationState, CgmPrimitive,
    CgmPrimitiveKind, CgmRealPrecision, CgmRealSourceValue, CgmRealVdcExtent, CgmRealVdcPoint,
    CgmResult, CgmScalingMode, CgmSpecificationMode, CgmTextRecord, CgmTextRecordKind,
    CgmVdcExtent, CgmVdcExtentOrigin, CgmVdcType, DelimiterElement, ElementSupport,
};

const LONG_FORM_LENGTH: usize = 31;

/// Decodes the two 32-bit binary real representations evidenced by the local
/// S1000D profile while retaining exact source bytes and precision provenance.
/// It does not normalize or otherwise assign presentation-coordinate meaning.
pub fn decode_binary_real_source_values(
    bytes: &[u8],
    precision: CgmRealPrecision,
    source_offset: usize,
) -> CgmResult<Vec<CgmRealSourceValue>> {
    if !bytes.len().is_multiple_of(4) {
        return Err(CgmError::InvalidRealValue {
            offset: source_offset,
            precision,
            reason: format!(
                "32-bit real data requires a multiple of four bytes, found {}",
                bytes.len()
            ),
        });
    }
    bytes
        .chunks_exact(4)
        .enumerate()
        .map(|(index, encoded)| {
            let value = match precision {
                CgmRealPrecision::Floating32 => {
                    let bits = u32::from_be_bytes(encoded.try_into().expect("four-byte chunk"));
                    f64::from(f32::from_bits(bits))
                }
                CgmRealPrecision::Fixed32 => {
                    let whole = i16::from_be_bytes([encoded[0], encoded[1]]);
                    let fraction = u16::from_be_bytes([encoded[2], encoded[3]]);
                    f64::from(whole) + f64::from(fraction) / 65_536.0
                }
                CgmRealPrecision::Floating64 | CgmRealPrecision::Fixed64 => {
                    return Err(CgmError::InvalidRealValue {
                        offset: source_offset + index * 4,
                        precision,
                        reason: "64-bit real values are outside the observed S1000D profile"
                            .to_owned(),
                    });
                }
            };
            if !value.is_finite() {
                return Err(CgmError::InvalidRealValue {
                    offset: source_offset + index * 4,
                    precision,
                    reason: "non-finite values are not admitted".to_owned(),
                });
            }
            Ok(CgmRealSourceValue {
                precision,
                encoded: encoded.to_vec(),
            })
        })
        .collect()
}

/// Resolves the Part 3 binary-encoding default real VDC extent without
/// pretending that the generated representation appeared in source bytes.
fn default_real_vdc_extent(precision: CgmRealPrecision) -> CgmResult<CgmRealVdcExtent> {
    let (zero, upper) = match precision {
        CgmRealPrecision::Fixed32 => ([0, 0, 0, 0], [0, 0, 0xff, 0xff]),
        CgmRealPrecision::Floating32 => ([0, 0, 0, 0], [0x3f, 0x7f, 0xff, 0xff]),
        CgmRealPrecision::Floating64 | CgmRealPrecision::Fixed64 => {
            return Err(CgmError::InvalidRealValue {
                offset: 0,
                precision,
                reason: "default real VDC extent requires an admitted 32-bit precision".to_owned(),
            })
        }
    };
    let value = |encoded: [u8; 4]| CgmRealSourceValue {
        precision,
        encoded: encoded.to_vec(),
    };
    Ok(CgmRealVdcExtent {
        first: [value(zero), value(zero)],
        second: [value(upper), value(upper)],
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecodeLimits {
    pub max_input_bytes: usize,
    pub max_elements: usize,
    pub max_parameter_bytes: usize,
    pub max_partitions_per_element: usize,
}

impl Default for DecodeLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 16 * 1024 * 1024,
            max_elements: 100_000,
            max_parameter_bytes: 8 * 1024 * 1024,
            max_partitions_per_element: 4_096,
        }
    }
}

pub fn inspect_binary_cgm_file(
    path: impl AsRef<Path>,
    limits: DecodeLimits,
) -> CgmResult<CgmInspection> {
    let path = path.as_ref();
    let bytes = fs::read(path).map_err(|source| CgmError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    inspect_binary_cgm(&bytes, limits)
}

pub fn inspect_binary_cgm(bytes: &[u8], limits: DecodeLimits) -> CgmResult<CgmInspection> {
    if bytes.len() > limits.max_input_bytes {
        return Err(CgmError::InputTooLarge {
            actual: bytes.len(),
            limit: limits.max_input_bytes,
        });
    }

    let first_word = read_u16(bytes, 0, "binary element header")?;
    let first_class = (first_word >> 12) as u8;
    let first_id = ((first_word >> 5) & 0x7f) as u8;
    if first_class != 0 || first_id != 1 {
        return Err(CgmError::UnsupportedEncoding {
            class: first_class,
            id: first_id,
        });
    }

    let mut elements = Vec::new();
    let mut diagnostics = Vec::new();
    let mut lifecycle = Lifecycle::BeforeMetafile;
    let mut metafile_name = None;
    let mut metafile = CgmMetafileDescriptor::default();
    let mut metafile_defaults_replacements = Vec::new();
    let mut pictures = Vec::new();
    let mut current_picture: Option<PictureBuilder> = None;
    let mut offset = 0;

    while offset < bytes.len() {
        if elements.len() >= limits.max_elements {
            return Err(CgmError::ElementLimit {
                limit: limits.max_elements,
            });
        }

        let mut element = decode_element(bytes, offset, elements.len(), limits)?;
        let parameters = parameter_bytes(bytes, &element)?;
        let delimiter = element.delimiter;

        if let Some(delimiter) = delimiter {
            apply_delimiter(
                delimiter,
                &element,
                &parameters,
                &mut lifecycle,
                &mut metafile_name,
                &mut current_picture,
                &mut pictures,
            )?;
            if delimiter == DelimiterElement::BeginPicture && metafile.vdc_type == CgmVdcType::Real
            {
                let picture = current_picture
                    .as_mut()
                    .expect("BEGIN PICTURE creates an active picture");
                picture.descriptor.real_vdc_extent =
                    Some(default_real_vdc_extent(metafile.vdc_real_precision)?);
                picture.descriptor.real_vdc_extent_origin =
                    Some(CgmVdcExtentOrigin::StandardDefault);
            }
        } else if apply_metafile_defaults_replacement(
            &element,
            &parameters,
            lifecycle,
            limits,
            &mut metafile_defaults_replacements,
        )? || apply_descriptor(
            &element,
            &parameters,
            lifecycle,
            &mut metafile,
            &mut current_picture,
        )? {
            element.support = ElementSupport::Descriptor;
        } else if apply_control(
            &element,
            &parameters,
            lifecycle,
            &metafile,
            &mut current_picture,
        )? {
            element.support = ElementSupport::Control;
        } else if apply_pattern_table(&element, &parameters, lifecycle, &mut current_picture)?
            || apply_wide_color_table(
                &element,
                &parameters,
                lifecycle,
                &metafile,
                &mut current_picture,
            )?
            || apply_attribute(
                &element,
                &parameters,
                lifecycle,
                &metafile,
                &mut current_picture,
            )?
        {
            element.support = ElementSupport::Attribute;
        } else if apply_text(
            &element,
            &parameters,
            lifecycle,
            &metafile,
            &mut current_picture,
        )? {
            element.support = ElementSupport::Text;
        } else if apply_raster(
            &element,
            &parameters,
            lifecycle,
            &metafile,
            &mut current_picture,
        )? {
            element.support = ElementSupport::Raster;
        } else if apply_primitive(
            &element,
            &parameters,
            lifecycle,
            &metafile,
            &mut current_picture,
        )? {
            element.support = ElementSupport::Primitive;
        } else {
            diagnostics.push(CgmDiagnostic {
                code: CgmDiagnosticCode::UnsupportedElement,
                source_offset: element.source_offset,
                class: element.class,
                id: element.id,
                picture: current_picture.as_ref().map(|picture| picture.name.clone()),
                message: format!(
                    "CGM class {} element {} is not decoded by the lifecycle profile",
                    element.class, element.id
                ),
            });
        }

        offset = element.source_offset + element.encoded_length;
        elements.push(element);

        if delimiter == Some(DelimiterElement::EndMetafile) {
            let trailing = &bytes[offset..];
            let valid_record_padding = trailing.is_empty()
                || (trailing.len() == 2 && trailing.iter().all(|byte| *byte == 0));
            if !valid_record_padding {
                return Err(CgmError::TrailingData {
                    count: trailing.len(),
                });
            }
            break;
        }
    }

    if lifecycle != Lifecycle::Ended {
        return Err(CgmError::MissingEndMetafile);
    }

    Ok(CgmInspection {
        encoding: CgmEncoding::Binary,
        source_bytes: bytes.len(),
        trailing_padding_bytes: bytes.len() - offset,
        metafile_name: metafile_name.unwrap_or_default(),
        metafile,
        metafile_defaults_replacements,
        elements,
        pictures,
        diagnostics,
    })
}

/// Inventories top-level binary element framing without interpreting CGM
/// descriptor, control, attribute, or primitive semantics.
///
/// This remains useful when semantic inspection deliberately rejects an
/// unsupported source profile early. Parameter payloads stay in the supplied
/// byte slice and can be retrieved selectively with [`parameter_bytes`].
pub fn inspect_binary_cgm_framing(
    bytes: &[u8],
    limits: DecodeLimits,
) -> CgmResult<Vec<CgmElement>> {
    if bytes.len() > limits.max_input_bytes {
        return Err(CgmError::InputTooLarge {
            actual: bytes.len(),
            limit: limits.max_input_bytes,
        });
    }

    let first_word = read_u16(bytes, 0, "binary element header")?;
    let first_class = (first_word >> 12) as u8;
    let first_id = ((first_word >> 5) & 0x7f) as u8;
    if first_class != 0 || first_id != 1 {
        return Err(CgmError::UnsupportedEncoding {
            class: first_class,
            id: first_id,
        });
    }

    let mut elements = Vec::new();
    let mut offset = 0;
    let mut ended = false;
    while offset < bytes.len() {
        if elements.len() >= limits.max_elements {
            return Err(CgmError::ElementLimit {
                limit: limits.max_elements,
            });
        }
        let element = decode_element(bytes, offset, elements.len(), limits)?;
        let _ = parameter_bytes(bytes, &element)?;
        offset = element.source_offset + element.encoded_length;
        ended = element.delimiter == Some(DelimiterElement::EndMetafile);
        elements.push(element);
        if ended {
            let trailing = &bytes[offset..];
            let valid_record_padding = trailing.is_empty()
                || (trailing.len() == 2 && trailing.iter().all(|byte| *byte == 0));
            if !valid_record_padding {
                return Err(CgmError::TrailingData {
                    count: trailing.len(),
                });
            }
            break;
        }
    }

    if !ended {
        return Err(CgmError::MissingEndMetafile);
    }
    Ok(elements)
}

fn apply_metafile_defaults_replacement(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    limits: DecodeLimits,
    replacements: &mut Vec<CgmMetafileDefaultsReplacement>,
) -> CgmResult<bool> {
    if (element.class, element.id) != (1, 12) {
        return Ok(false);
    }

    expect_state(lifecycle, Lifecycle::Metafile, element)?;
    replacements.push(CgmMetafileDefaultsReplacement {
        source_element: element.index,
        source_offset: element.source_offset,
        parameters: parameters.to_vec(),
        embedded_elements: inspect_metafile_defaults_replacement_elements(parameters, limits)?,
    });
    Ok(true)
}

/// Inventories framing inside one `METAFILE DEFAULTS REPLACEMENT` payload.
///
/// Embedded records have no independent metafile lifecycle here. This parser
/// validates only binary element boundaries and records framing; applying
/// their CGM descriptor or attribute semantics remains a separate importer
/// policy.
fn inspect_metafile_defaults_replacement_elements(
    parameters: &[u8],
    limits: DecodeLimits,
) -> CgmResult<Vec<CgmMetafileDefaultsReplacementElement>> {
    let mut embedded_elements = Vec::new();
    let mut offset = 0;

    while offset < parameters.len() {
        if embedded_elements.len() >= limits.max_elements {
            return Err(CgmError::ElementLimit {
                limit: limits.max_elements,
            });
        }

        let element = decode_metafile_defaults_replacement_element(
            parameters,
            offset,
            embedded_elements.len(),
            limits,
        )?;
        let _ = parameter_bytes(parameters, &element)?;
        embedded_elements.push(CgmMetafileDefaultsReplacementElement {
            payload_offset: element.source_offset,
            encoded_length: element.encoded_length,
            parameter_length: element.parameter_length,
            class: element.class,
            id: element.id,
        });
        offset = offset
            .checked_add(element.encoded_length)
            .ok_or(CgmError::Truncated {
                offset,
                context: "metafile defaults replacement embedded element",
            })?;
    }

    Ok(embedded_elements)
}

/// Decodes one embedded defaults-replacement element without changing ordinary
/// top-level padding rules. WebCGM `MDRTST02` proves that the final odd-length
/// embedded record may omit its otherwise-unused trailing pad at the end of
/// the enclosing parameter stream.
fn decode_metafile_defaults_replacement_element(
    bytes: &[u8],
    offset: usize,
    index: usize,
    limits: DecodeLimits,
) -> CgmResult<CgmElement> {
    match decode_element(bytes, offset, index, limits) {
        Ok(element) => Ok(element),
        Err(CgmError::Truncated {
            context: "short-form parameter padding",
            ..
        }) => {
            let word = read_u16(bytes, offset, "embedded binary element header")?;
            let short_length = (word & 0x1f) as usize;
            let parameter_offset = offset.checked_add(2).ok_or(CgmError::Truncated {
                offset,
                context: "embedded short-form parameters",
            })?;
            let parameter_end =
                parameter_offset
                    .checked_add(short_length)
                    .ok_or(CgmError::Truncated {
                        offset: parameter_offset,
                        context: "embedded short-form parameters",
                    })?;
            if short_length == LONG_FORM_LENGTH
                || short_length.is_multiple_of(2)
                || parameter_end != bytes.len()
            {
                return decode_element(bytes, offset, index, limits);
            }
            require_range(
                bytes,
                parameter_offset,
                short_length,
                "embedded short-form parameters",
            )?;
            Ok(CgmElement {
                index,
                source_offset: offset,
                encoded_length: parameter_end - offset,
                header_length: 2,
                class: (word >> 12) as u8,
                id: ((word >> 5) & 0x7f) as u8,
                parameter_length: short_length,
                partitions: vec![CgmPartition {
                    parameter_offset,
                    parameter_length: short_length,
                    continues: false,
                }],
                support: ElementSupport::Unsupported,
                delimiter: None,
            })
        }
        Err(error) => Err(error),
    }
}

pub fn parameter_bytes(bytes: &[u8], element: &CgmElement) -> CgmResult<Vec<u8>> {
    let mut parameters = Vec::with_capacity(element.parameter_length);
    for partition in &element.partitions {
        let end = partition
            .parameter_offset
            .checked_add(partition.parameter_length)
            .ok_or(CgmError::Truncated {
                offset: partition.parameter_offset,
                context: "element parameters",
            })?;
        let slice = bytes
            .get(partition.parameter_offset..end)
            .ok_or(CgmError::Truncated {
                offset: partition.parameter_offset,
                context: "element parameters",
            })?;
        parameters.extend_from_slice(slice);
    }
    Ok(parameters)
}

fn decode_element(
    bytes: &[u8],
    offset: usize,
    index: usize,
    limits: DecodeLimits,
) -> CgmResult<CgmElement> {
    let word = read_u16(bytes, offset, "binary element header")?;
    let class = (word >> 12) as u8;
    let id = ((word >> 5) & 0x7f) as u8;
    let short_length = (word & 0x1f) as usize;
    let mut partitions = Vec::new();
    let mut parameter_length = 0usize;
    let mut cursor = offset + 2;

    if short_length < LONG_FORM_LENGTH {
        require_range(bytes, cursor, short_length, "short-form parameters")?;
        partitions.push(CgmPartition {
            parameter_offset: cursor,
            parameter_length: short_length,
            continues: false,
        });
        parameter_length = short_length;
        cursor = padded_end(bytes, cursor, short_length, "short-form parameter padding")?;
    } else {
        loop {
            if partitions.len() >= limits.max_partitions_per_element {
                return Err(CgmError::PartitionLimit {
                    offset,
                    limit: limits.max_partitions_per_element,
                });
            }

            let partition_word = read_u16(bytes, cursor, "long-form partition header")?;
            cursor += 2;
            let continues = (partition_word & 0x8000) != 0;
            let partition_length = (partition_word & 0x7fff) as usize;
            require_range(
                bytes,
                cursor,
                partition_length,
                "long-form partition parameters",
            )?;
            parameter_length =
                parameter_length
                    .checked_add(partition_length)
                    .ok_or(CgmError::ParameterLimit {
                        offset,
                        actual: usize::MAX,
                        limit: limits.max_parameter_bytes,
                    })?;
            if parameter_length > limits.max_parameter_bytes {
                return Err(CgmError::ParameterLimit {
                    offset,
                    actual: parameter_length,
                    limit: limits.max_parameter_bytes,
                });
            }

            partitions.push(CgmPartition {
                parameter_offset: cursor,
                parameter_length: partition_length,
                continues,
            });
            cursor = padded_end(
                bytes,
                cursor,
                partition_length,
                "long-form partition padding",
            )?;
            if !continues {
                break;
            }
        }
    }

    if parameter_length > limits.max_parameter_bytes {
        return Err(CgmError::ParameterLimit {
            offset,
            actual: parameter_length,
            limit: limits.max_parameter_bytes,
        });
    }

    let delimiter = (class == 0)
        .then(|| DelimiterElement::from_id(id))
        .flatten();
    let support = if delimiter.is_some() {
        ElementSupport::Lifecycle
    } else {
        ElementSupport::Unsupported
    };

    Ok(CgmElement {
        index,
        source_offset: offset,
        encoded_length: cursor - offset,
        header_length: partitions
            .first()
            .map_or(2, |partition| partition.parameter_offset - offset),
        class,
        id,
        parameter_length,
        partitions,
        support,
        delimiter,
    })
}

#[allow(clippy::too_many_arguments)]
fn apply_delimiter(
    delimiter: DelimiterElement,
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: &mut Lifecycle,
    metafile_name: &mut Option<String>,
    current_picture: &mut Option<PictureBuilder>,
    pictures: &mut Vec<CgmPicture>,
) -> CgmResult<()> {
    match delimiter {
        DelimiterElement::BeginMetafile => {
            expect_state(*lifecycle, Lifecycle::BeforeMetafile, element)?;
            *metafile_name = Some(decode_string(parameters, element.source_offset)?);
            *lifecycle = Lifecycle::Metafile;
        }
        DelimiterElement::EndMetafile => {
            expect_state(*lifecycle, Lifecycle::Metafile, element)?;
            *lifecycle = Lifecycle::Ended;
        }
        DelimiterElement::BeginPicture => {
            expect_state(*lifecycle, Lifecycle::Metafile, element)?;
            let name = decode_string(parameters, element.source_offset)?;
            *current_picture = Some(PictureBuilder {
                name,
                begin_element: element.index,
                body_element: None,
                descriptor: CgmPictureDescriptor::default(),
                controls: CgmPictureControlState::default(),
                state: CgmPresentationState::default(),
                attributes: Vec::new(),
                primitives: Vec::new(),
                text_records: Vec::new(),
                cell_arrays: Vec::new(),
                color_tables: Vec::new(),
                pattern_tables: Vec::new(),
            });
            *lifecycle = Lifecycle::PictureDescriptor;
        }
        DelimiterElement::BeginPictureBody => {
            expect_state(*lifecycle, Lifecycle::PictureDescriptor, element)?;
            let picture = current_picture
                .as_mut()
                .ok_or_else(|| CgmError::InvalidLifecycle {
                    offset: element.source_offset,
                    reason: "BEGIN PICTURE BODY has no active picture".to_owned(),
                })?;
            picture.body_element = Some(element.index);
            picture.state.line_width_specification_mode =
                picture.descriptor.line_width_specification_mode;
            picture.state.marker_size_specification_mode =
                picture.descriptor.marker_size_specification_mode;
            picture.state.edge_width_specification_mode =
                picture.descriptor.edge_width_specification_mode;
            *lifecycle = Lifecycle::PictureBody;
        }
        DelimiterElement::EndPicture => {
            if !matches!(
                lifecycle,
                Lifecycle::PictureDescriptor | Lifecycle::PictureBody
            ) {
                return Err(CgmError::InvalidLifecycle {
                    offset: element.source_offset,
                    reason: format!("END PICTURE is invalid while in state {lifecycle:?}"),
                });
            }
            let picture = current_picture
                .take()
                .ok_or_else(|| CgmError::InvalidLifecycle {
                    offset: element.source_offset,
                    reason: "END PICTURE has no active picture".to_owned(),
                })?;
            pictures.push(CgmPicture {
                name: picture.name,
                begin_element: picture.begin_element,
                body_element: picture.body_element,
                end_element: element.index,
                descriptor: picture.descriptor,
                controls: picture.controls,
                attributes: picture.attributes,
                primitives: picture.primitives,
                text_records: picture.text_records,
                cell_arrays: picture.cell_arrays,
                color_tables: picture.color_tables,
                pattern_tables: picture.pattern_tables,
            });
            *lifecycle = Lifecycle::Metafile;
        }
    }
    Ok(())
}

/// Records picture-body control elements without applying source-format paint
/// semantics in the provider-neutral vector layer.
fn apply_control(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    metafile: &CgmMetafileDescriptor,
    current_picture: &mut Option<PictureBuilder>,
) -> CgmResult<bool> {
    if lifecycle != Lifecycle::PictureBody || element.class != 3 {
        return Ok(false);
    }

    let picture = current_picture
        .as_mut()
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "picture body control has no active picture".to_owned(),
        })?;
    match element.id {
        // CLIP RECTANGLE: two VDC points. Preserve their original order for
        // the same orientation reasons as the picture VDC extent.
        5 => {
            let points = decode_fixed_integer_vdc_points(parameters, metafile, element, 2)?;
            if points[0][0] == points[1][0] || points[0][1] == points[1][1] {
                return Err(CgmError::InvalidVdcExtent {
                    offset: element.source_offset,
                    reason: "clip rectangle has zero width or height".to_owned(),
                });
            }
            picture.controls.clip_rectangle = Some(CgmVdcExtent {
                first: points[0],
                second: points[1],
            });
            Ok(true)
        }
        // CLIP INDICATOR: CGM encodes 0 as OFF and 1 as ON.
        6 => {
            let value = read_parameter_u16(parameters, element, "clip indicator")?;
            picture.controls.clip_indicator = Some(match value {
                0 => CgmClipIndicator::Off,
                1 => CgmClipIndicator::On,
                _ => {
                    return Err(CgmError::InvalidPrimitive {
                        offset: element.source_offset,
                        reason: format!("unsupported clip indicator value {value}"),
                    })
                }
            });
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Retains the bounded PATTERN TABLE header and its encoded payload span. The
/// payload stays source data; pattern cells, texture resources, and sampling
/// policy are outside this importer profile.
fn apply_pattern_table(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    current_picture: &mut Option<PictureBuilder>,
) -> CgmResult<bool> {
    if lifecycle != Lifecycle::PictureBody || element.class != 5 || element.id != 32 {
        return Ok(false);
    }
    let header = parameters
        .get(..8)
        .ok_or_else(|| CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "pattern table requires index, dimensions, and local color precision"
                .to_owned(),
        })?;
    let picture = current_picture
        .as_mut()
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "pattern table has no active picture".to_owned(),
        })?;
    picture.pattern_tables.push(CgmPatternTableRecord {
        source_element: element.index,
        source_offset: element.source_offset,
        index: u16::from_be_bytes([header[0], header[1]]),
        dimensions: [
            u16::from_be_bytes([header[2], header[3]]),
            u16::from_be_bytes([header[4], header[5]]),
        ],
        local_color_precision: u16::from_be_bytes([header[6], header[7]]),
        payload_bytes: parameters.len() - header.len(),
    });
    Ok(true)
}

/// Preserves a wide-index COLOR TABLE record without widening the existing
/// explicit 8-bit palette resolver or resolving any source colour.
fn apply_wide_color_table(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    metafile: &CgmMetafileDescriptor,
    current_picture: &mut Option<PictureBuilder>,
) -> CgmResult<bool> {
    if lifecycle != Lifecycle::PictureBody
        || element.class != 5
        || element.id != 34
        || metafile.color_index_precision != 16
    {
        return Ok(false);
    }
    let start_index = parameters
        .get(..2)
        .ok_or_else(|| CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "wide color table requires a 16-bit start index".to_owned(),
        })?;
    let picture = current_picture
        .as_mut()
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "wide color table has no active picture".to_owned(),
        })?;
    picture.color_tables.push(CgmColorTableRecord {
        source_element: element.index,
        source_offset: element.source_offset,
        start_index_bytes: start_index.to_vec(),
        payload_bytes: parameters.len() - start_index.len(),
    });
    Ok(true)
}

/// Records the small, explicit attribute profile exercised by the selected
/// WebCGM fixtures. This is intentionally source-state only: primitive
/// lowering will later decide how a snapshot of these mutations becomes
/// provider-neutral presentation geometry.
fn apply_attribute(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    metafile: &CgmMetafileDescriptor,
    current_picture: &mut Option<PictureBuilder>,
) -> CgmResult<bool> {
    if lifecycle != Lifecycle::PictureBody || element.class != 5 {
        return Ok(false);
    }
    if metafile.vdc_type == CgmVdcType::Real && matches!(element.id, 15 | 16) {
        return Ok(false);
    }

    let value = match element.id {
        2 => Some(CgmAttributeValue::LineType {
            value: read_parameter_u16(parameters, element, "line type")?,
        }),
        3 => Some(CgmAttributeValue::LineWidth {
            bytes: parameters.to_vec(),
        }),
        4 => Some(CgmAttributeValue::LineColor {
            color: decode_color(parameters, metafile, current_picture, element)?,
        }),
        6 => Some(CgmAttributeValue::MarkerType {
            value: read_parameter_u16(parameters, element, "marker type")?,
        }),
        7 => Some(CgmAttributeValue::MarkerSize {
            bytes: parameters.to_vec(),
        }),
        8 => Some(CgmAttributeValue::MarkerColor {
            color: decode_color(parameters, metafile, current_picture, element)?,
        }),
        14 => Some(CgmAttributeValue::TextColor {
            color: decode_color(parameters, metafile, current_picture, element)?,
        }),
        12 => Some(CgmAttributeValue::CharacterExpansion {
            bytes: parameters.to_vec(),
        }),
        22 => Some(CgmAttributeValue::InteriorStyle {
            style: read_parameter_u16(parameters, element, "interior style")?.into(),
        }),
        24 => Some(CgmAttributeValue::HatchIndex {
            value: read_parameter_u16(parameters, element, "hatch index")?,
        }),
        25 => Some(CgmAttributeValue::PatternIndex {
            value: read_parameter_u16(parameters, element, "pattern index")?,
        }),
        23 => Some(CgmAttributeValue::FillColor {
            color: decode_color(parameters, metafile, current_picture, element)?,
        }),
        27 => Some(CgmAttributeValue::EdgeType {
            value: read_parameter_u16(parameters, element, "edge type")?,
        }),
        28 => Some(CgmAttributeValue::EdgeWidth {
            bytes: parameters.to_vec(),
        }),
        29 => Some(CgmAttributeValue::EdgeColor {
            color: decode_color(parameters, metafile, current_picture, element)?,
        }),
        30 => Some(CgmAttributeValue::EdgeVisibility {
            visible: read_parameter_u16(parameters, element, "edge visibility")? != 0,
        }),
        37 => Some(CgmAttributeValue::LineCap {
            bytes: parameters.to_vec(),
        }),
        38 => Some(CgmAttributeValue::LineJoin {
            value: read_parameter_u16(parameters, element, "line join")?,
        }),
        42 => Some(CgmAttributeValue::MitreLimit {
            bytes: parameters.to_vec(),
        }),
        45 => Some(CgmAttributeValue::EdgeJoin {
            value: read_parameter_u16(parameters, element, "edge join")?,
        }),
        15 => Some(CgmAttributeValue::CharacterHeight {
            value: decode_fixed_i16_values(parameters, metafile, element, 1)?[0],
        }),
        13 => Some(CgmAttributeValue::CharacterSpacing {
            bytes: parameters.to_vec(),
        }),
        16 => {
            let values = decode_fixed_i16_values(parameters, metafile, element, 4)?;
            Some(CgmAttributeValue::CharacterOrientation {
                up: [values[0], values[1]],
                base: [values[2], values[3]],
            })
        }
        17 => Some(CgmAttributeValue::TextPath {
            value: read_parameter_u16(parameters, element, "text path")?,
        }),
        18 => Some(decode_text_alignment(parameters, element)?),
        34 => Some(decode_color_table(parameters, metafile, element)?),
        _ => None,
    };

    let Some(value) = value else {
        return Ok(false);
    };
    let picture = current_picture
        .as_mut()
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "picture body attribute has no active picture".to_owned(),
        })?;
    picture.state.apply(&value);
    picture.attributes.push(CgmAttribute {
        source_element: element.index,
        source_offset: element.source_offset,
        value,
    });
    Ok(true)
}

/// Retains the bounded alignment profile exercised by `CHRHGT01`. The final
/// two values use the CGM real-number representation, so their exact source
/// bytes remain visible rather than being guessed as renderer offsets.
fn decode_text_alignment(parameters: &[u8], element: &CgmElement) -> CgmResult<CgmAttributeValue> {
    const ALIGNMENT_BYTES: usize = 12;
    if parameters.len() != ALIGNMENT_BYTES {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!(
                "text alignment requires {ALIGNMENT_BYTES} bytes in the admitted profile, found {}",
                parameters.len()
            ),
        });
    }
    Ok(CgmAttributeValue::TextAlignment {
        horizontal: u16::from_be_bytes([parameters[0], parameters[1]]),
        vertical: u16::from_be_bytes([parameters[2], parameters[3]]),
        continuous_horizontal: parameters[4..8]
            .try_into()
            .expect("bounded text alignment slice has four bytes"),
        continuous_vertical: parameters[8..12]
            .try_into()
            .expect("bounded text alignment slice has four bytes"),
    })
}

fn decode_color(
    parameters: &[u8],
    _metafile: &CgmMetafileDescriptor,
    current_picture: &Option<PictureBuilder>,
    element: &CgmElement,
) -> CgmResult<CgmColor> {
    let picture = current_picture
        .as_ref()
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "colour attribute has no active picture".to_owned(),
        })?;
    Ok(match picture.descriptor.color_selection_mode {
        CgmColorSelectionMode::Indexed => CgmColor::Indexed(parameters.to_vec()),
        CgmColorSelectionMode::Direct => CgmColor::Direct(parameters.to_vec()),
    })
}

/// Decodes the selected `COLOR TABLE` profile: an 8-bit start index followed
/// by one or more 8-bit direct RGB entries. This is source-state preservation,
/// not a CGM default palette or renderer color policy.
fn decode_color_table(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    element: &CgmElement,
) -> CgmResult<CgmAttributeValue> {
    if metafile.color_index_precision != 8 || metafile.color_precision != 8 {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "color table requires the admitted 8-bit index and direct color precisions"
                .to_owned(),
        });
    }
    let Some((&start_index, colors)) = parameters.split_first() else {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "color table requires an index and at least one RGB entry".to_owned(),
        });
    };
    if colors.is_empty() || !colors.len().is_multiple_of(3) {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "color table RGB entries must contain exactly three 8-bit components"
                .to_owned(),
        });
    }
    let entry_count = colors.len() / 3;
    if usize::from(start_index) + entry_count > usize::from(u8::MAX) + 1 {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "color table entries exceed the admitted 8-bit index range".to_owned(),
        });
    }

    Ok(CgmAttributeValue::ColorTable {
        start_index,
        colors: colors
            .chunks_exact(3)
            .map(|entry| [entry[0], entry[1], entry[2]])
            .collect(),
    })
}

/// Decodes the first selected CGM geometry forms without lowering them into a
/// shared vector path. The source type remains visible in `CgmPrimitiveKind`
/// until the later primitive-lowering slice earns a provider-neutral contract.
fn apply_primitive(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    metafile: &CgmMetafileDescriptor,
    current_picture: &mut Option<PictureBuilder>,
) -> CgmResult<bool> {
    if lifecycle != Lifecycle::PictureBody || element.class != 4 {
        return Ok(false);
    }
    let picture = current_picture
        .as_mut()
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "picture body primitive has no active picture".to_owned(),
        })?;

    let kind = match element.id {
        1 if metafile.vdc_type == CgmVdcType::Real => CgmPrimitiveKind::RealPolyline {
            points: decode_real_vdc_points(
                parameters,
                picture
                    .controls
                    .vdc_real_precision
                    .unwrap_or(metafile.vdc_real_precision),
                element,
            )?,
        },
        1 => CgmPrimitiveKind::Polyline {
            points: decode_integer_vdc_points(parameters, metafile, element)?,
        },
        2 => {
            let points = decode_integer_vdc_points(parameters, metafile, element)?;
            if !points.len().is_multiple_of(2) {
                return Err(CgmError::InvalidPrimitive {
                    offset: element.source_offset,
                    reason: format!(
                        "disjoint polyline requires point pairs, found {} points",
                        points.len()
                    ),
                });
            }
            CgmPrimitiveKind::DisjointPolyline {
                segments: points
                    .chunks_exact(2)
                    .map(|pair| [pair[0], pair[1]])
                    .collect(),
            }
        }
        3 => CgmPrimitiveKind::Polymarker {
            points: decode_integer_vdc_points(parameters, metafile, element)?,
        },
        7 if metafile.vdc_type == CgmVdcType::Real => CgmPrimitiveKind::RealPolygon {
            points: decode_real_vdc_points_for_picture(parameters, metafile, picture, element)?,
        },
        7 => CgmPrimitiveKind::Polygon {
            points: decode_integer_vdc_points(parameters, metafile, element)?,
        },
        8 => CgmPrimitiveKind::PolygonSet {
            records: decode_polygon_set_records(parameters, metafile, element)?,
        },
        26 if metafile.vdc_type == CgmVdcType::Real => {
            let continuity = read_parameter_u16(parameters, element, "polybezier continuity")?;
            let points = decode_real_vdc_points_for_picture(
                parameters
                    .get(2..)
                    .ok_or_else(|| CgmError::InvalidPrimitive {
                        offset: element.source_offset,
                        reason: "real polybezier requires a continuity value".to_owned(),
                    })?,
                metafile,
                picture,
                element,
            )?;
            validate_polybezier_point_count(continuity, points.len(), element)?;
            CgmPrimitiveKind::RealPolyBezier { continuity, points }
        }
        26 => {
            let (continuity, points) = decode_polybezier_records(parameters, metafile, element)?;
            CgmPrimitiveKind::PolyBezier { continuity, points }
        }
        11 if metafile.vdc_type == CgmVdcType::Real => {
            let points = decode_real_vdc_points(
                parameters,
                picture
                    .controls
                    .vdc_real_precision
                    .unwrap_or(metafile.vdc_real_precision),
                element,
            )?;
            if points.len() != 2 {
                return Err(CgmError::InvalidPrimitive {
                    offset: element.source_offset,
                    reason: format!("real rectangle requires two points, found {}", points.len()),
                });
            }
            CgmPrimitiveKind::RealRectangle {
                first: points[0].clone(),
                second: points[1].clone(),
            }
        }
        11 => {
            let points = decode_fixed_integer_vdc_points(parameters, metafile, element, 2)?;
            CgmPrimitiveKind::Rectangle {
                first: points[0],
                second: points[1],
            }
        }
        12 if metafile.vdc_type == CgmVdcType::Real => {
            let values =
                decode_real_vdc_values_for_picture(parameters, metafile, picture, element, 3)?;
            CgmPrimitiveKind::RealCircle {
                center: [values[0].clone(), values[1].clone()],
                radius: values[2].clone(),
            }
        }
        12 => {
            let values = decode_fixed_i16_values(parameters, metafile, element, 3)?;
            CgmPrimitiveKind::Circle {
                center: [values[0], values[1]],
                radius: values[2],
            }
        }
        13 => {
            let points = decode_fixed_integer_vdc_points(parameters, metafile, element, 3)?;
            CgmPrimitiveKind::CircularArcThreePoint {
                start: points[0],
                intermediate: points[1],
                end: points[2],
            }
        }
        14 => {
            let values = decode_fixed_i16_values(parameters, metafile, element, 7)?;
            CgmPrimitiveKind::CircularArcThreePointClose {
                start: [values[0], values[1]],
                intermediate: [values[2], values[3]],
                end: [values[4], values[5]],
                closure: decode_arc_closure(values[6], element)?,
            }
        }
        17 if metafile.vdc_type == CgmVdcType::Real => {
            let points =
                decode_real_vdc_points_for_picture(parameters, metafile, picture, element)?;
            require_real_point_count(&points, 3, element, "real ellipse")?;
            CgmPrimitiveKind::RealEllipse {
                center: points[0].clone(),
                first_axis: points[1].clone(),
                second_axis: points[2].clone(),
            }
        }
        17 => {
            let points = decode_fixed_integer_vdc_points(parameters, metafile, element, 3)?;
            CgmPrimitiveKind::Ellipse {
                center: points[0],
                first_axis: points[1],
                second_axis: points[2],
            }
        }
        15 if metafile.vdc_type == CgmVdcType::Real => {
            let values =
                decode_real_vdc_values_for_picture(parameters, metafile, picture, element, 7)?;
            CgmPrimitiveKind::RealCircularArc {
                center: [values[0].clone(), values[1].clone()],
                start_vector: [values[2].clone(), values[3].clone()],
                end_vector: [values[4].clone(), values[5].clone()],
                radius: values[6].clone(),
            }
        }
        15 => {
            let values = decode_fixed_i16_values(parameters, metafile, element, 7)?;
            CgmPrimitiveKind::CircularArc {
                center: [values[0], values[1]],
                start_vector: [values[2], values[3]],
                end_vector: [values[4], values[5]],
                radius: values[6],
            }
        }
        16 => {
            let values = decode_fixed_i16_values(parameters, metafile, element, 8)?;
            CgmPrimitiveKind::CircularArcClose {
                center: [values[0], values[1]],
                start_vector: [values[2], values[3]],
                end_vector: [values[4], values[5]],
                radius: values[6],
                closure: decode_arc_closure(values[7], element)?,
            }
        }
        18 if metafile.vdc_type == CgmVdcType::Real => {
            let points =
                decode_real_vdc_points_for_picture(parameters, metafile, picture, element)?;
            require_real_point_count(&points, 5, element, "real elliptical arc")?;
            CgmPrimitiveKind::RealEllipticalArc {
                center: points[0].clone(),
                first_axis: points[1].clone(),
                second_axis: points[2].clone(),
                start_vector: points[3].clone(),
                end_vector: points[4].clone(),
            }
        }
        18 => {
            let points = decode_fixed_integer_vdc_points(parameters, metafile, element, 5)?;
            CgmPrimitiveKind::EllipticalArc {
                center: points[0],
                first_axis: points[1],
                second_axis: points[2],
                start_vector: points[3],
                end_vector: points[4],
            }
        }
        19 => {
            let values = decode_fixed_i16_values(parameters, metafile, element, 11)?;
            CgmPrimitiveKind::EllipticalArcClose {
                center: [values[0], values[1]],
                first_axis: [values[2], values[3]],
                second_axis: [values[4], values[5]],
                start_vector: [values[6], values[7]],
                end_vector: [values[8], values[9]],
                closure: decode_arc_closure(values[10], element)?,
            }
        }
        _ => return Ok(false),
    };
    picture.primitives.push(CgmPrimitive {
        source_element: element.index,
        source_offset: element.source_offset,
        attribute_count: picture.attributes.len(),
        state: picture.state.clone(),
        controls: picture.controls.clone(),
        kind,
    });
    Ok(true)
}

/// Preserves the selected source-text records without lowering them into
/// geometry. Text layout, font selection, shaping, and rendering are separate
/// presentation responsibilities.
fn apply_text(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    metafile: &CgmMetafileDescriptor,
    current_picture: &mut Option<PictureBuilder>,
) -> CgmResult<bool> {
    if lifecycle != Lifecycle::PictureBody || element.class != 4 {
        return Ok(false);
    }
    if metafile.vdc_type == CgmVdcType::Real && matches!(element.id, 4 | 5) {
        return Ok(false);
    }

    let kind = match element.id {
        4 => decode_text(parameters, metafile, element)?,
        5 => decode_restricted_text(parameters, metafile, element)?,
        6 => decode_append_text(parameters, element)?,
        _ => return Ok(false),
    };
    let picture = current_picture
        .as_mut()
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "picture body text has no active picture".to_owned(),
        })?;
    picture.text_records.push(CgmTextRecord {
        source_element: element.index,
        source_offset: element.source_offset,
        attribute_count: picture.attributes.len(),
        state: picture.state.clone(),
        controls: picture.controls.clone(),
        kind,
    });
    Ok(true)
}

/// Preserves admitted cell-array source metadata without decoding its raster
/// payload. Texture selection and pixel presentation remain later consumer
/// responsibilities.
fn apply_raster(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    metafile: &CgmMetafileDescriptor,
    current_picture: &mut Option<PictureBuilder>,
) -> CgmResult<bool> {
    if lifecycle != Lifecycle::PictureBody || element.class != 4 || element.id != 9 {
        return Ok(false);
    }
    if metafile.vdc_type != CgmVdcType::Integer || metafile.integer_precision != 16 {
        return Err(CgmError::UnsupportedIntegerPrecision {
            offset: element.source_offset,
            value: metafile.integer_precision,
        });
    }

    const HEADER_BYTES: usize = 20;
    let header = parameters
        .get(..HEADER_BYTES)
        .ok_or_else(|| CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "cell array requires three corners and raster header fields".to_owned(),
        })?;
    let values = decode_fixed_i16_values(header, metafile, element, 10)?;
    let picture = current_picture
        .as_mut()
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "picture body raster has no active picture".to_owned(),
        })?;
    picture.cell_arrays.push(CgmCellArrayRecord {
        source_element: element.index,
        source_offset: element.source_offset,
        attribute_count: picture.attributes.len(),
        state: picture.state.clone(),
        controls: picture.controls.clone(),
        first: [values[0], values[1]],
        second: [values[2], values[3]],
        third: [values[4], values[5]],
        dimensions: [values[6] as u16, values[7] as u16],
        local_color_precision: values[8] as u16,
        representation: values[9] as u16,
        payload_bytes: parameters.len() - HEADER_BYTES,
    });
    Ok(true)
}

fn decode_text(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    element: &CgmElement,
) -> CgmResult<CgmTextRecordKind> {
    const PREFIX_BYTES: usize = 6;
    let prefix = parameters
        .get(..PREFIX_BYTES)
        .ok_or_else(|| CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "text requires position and final flag".to_owned(),
        })?;
    let values = decode_fixed_i16_values(prefix, metafile, element, 3)?;
    let text = decode_string(&parameters[PREFIX_BYTES..], element.source_offset)?;
    Ok(CgmTextRecordKind::Text {
        position: [values[0], values[1]],
        final_flag: values[2] as u16,
        text,
    })
}

fn decode_restricted_text(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    element: &CgmElement,
) -> CgmResult<CgmTextRecordKind> {
    const PREFIX_BYTES: usize = 10;
    let prefix = parameters
        .get(..PREFIX_BYTES)
        .ok_or_else(|| CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "restricted text requires position, restrictions, and final flag".to_owned(),
        })?;
    let values = decode_fixed_i16_values(prefix, metafile, element, 5)?;
    let text = decode_string(&parameters[PREFIX_BYTES..], element.source_offset)?;
    Ok(CgmTextRecordKind::Restricted {
        position: [values[0], values[1]],
        restrictions: [values[2], values[3]],
        final_flag: values[4] as u16,
        text,
    })
}

fn decode_append_text(parameters: &[u8], element: &CgmElement) -> CgmResult<CgmTextRecordKind> {
    let final_flag = parameters
        .get(..2)
        .map(|bytes| u16::from_be_bytes([bytes[0], bytes[1]]))
        .ok_or_else(|| CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "append text requires a 16-bit final flag".to_owned(),
        })?;
    let text = decode_string(&parameters[2..], element.source_offset)?;
    Ok(CgmTextRecordKind::Append { final_flag, text })
}

fn decode_polygon_set_records(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    element: &CgmElement,
) -> CgmResult<Vec<CgmPolygonSetRecord>> {
    if metafile.vdc_type != CgmVdcType::Integer || metafile.integer_precision != 16 {
        return Err(CgmError::UnsupportedIntegerPrecision {
            offset: element.source_offset,
            value: metafile.integer_precision,
        });
    }
    const RECORD_BYTES: usize = 6;
    if !parameters.len().is_multiple_of(RECORD_BYTES) {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!(
                "expected 16-bit polygon-set point/flag records, found {} parameter bytes",
                parameters.len()
            ),
        });
    }
    let mut records = Vec::with_capacity(parameters.len() / RECORD_BYTES);
    for record in parameters.chunks_exact(RECORD_BYTES) {
        let edge = match u16::from_be_bytes([record[4], record[5]]) {
            0 => CgmPolygonSetEdgeFlag::Invisible,
            1 => CgmPolygonSetEdgeFlag::Visible,
            2 => CgmPolygonSetEdgeFlag::CloseInvisible,
            3 => CgmPolygonSetEdgeFlag::CloseVisible,
            value => {
                return Err(CgmError::InvalidPrimitive {
                    offset: element.source_offset,
                    reason: format!("unsupported polygon-set edge flag {value}"),
                });
            }
        };
        records.push(CgmPolygonSetRecord {
            point: [
                i16::from_be_bytes([record[0], record[1]]) as i32,
                i16::from_be_bytes([record[2], record[3]]) as i32,
            ],
            edge,
        });
    }
    if records.is_empty() {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "polygon set has no point/flag records".to_owned(),
        });
    }
    Ok(records)
}

fn decode_integer_vdc_points(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    element: &CgmElement,
) -> CgmResult<Vec<[i32; 2]>> {
    if metafile.vdc_type != CgmVdcType::Integer || metafile.integer_precision != 16 {
        return Err(CgmError::UnsupportedIntegerPrecision {
            offset: element.source_offset,
            value: metafile.integer_precision,
        });
    }
    if !parameters.len().is_multiple_of(4) {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!(
                "expected 16-bit VDC coordinate pairs, found {} parameter bytes",
                parameters.len()
            ),
        });
    }
    let points = parameters
        .chunks_exact(4)
        .map(|pair| {
            [
                i16::from_be_bytes([pair[0], pair[1]]) as i32,
                i16::from_be_bytes([pair[2], pair[3]]) as i32,
            ]
        })
        .collect::<Vec<_>>();
    if points.is_empty() {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "primitive has no VDC points".to_owned(),
        });
    }
    Ok(points)
}

fn decode_real_vdc_points(
    parameters: &[u8],
    precision: CgmRealPrecision,
    element: &CgmElement,
) -> CgmResult<Vec<CgmRealVdcPoint>> {
    let values = decode_binary_real_source_values(parameters, precision, element.source_offset)?;
    if !values.len().is_multiple_of(2) {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!(
                "real VDC points require coordinate pairs, found {} values",
                values.len()
            ),
        });
    }
    Ok(values
        .chunks_exact(2)
        .map(|pair| [pair[0].clone(), pair[1].clone()])
        .collect())
}

fn decode_real_vdc_points_for_picture(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    picture: &PictureBuilder,
    element: &CgmElement,
) -> CgmResult<Vec<CgmRealVdcPoint>> {
    decode_real_vdc_points(
        parameters,
        picture
            .controls
            .vdc_real_precision
            .unwrap_or(metafile.vdc_real_precision),
        element,
    )
}

fn decode_real_vdc_values_for_picture(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    picture: &PictureBuilder,
    element: &CgmElement,
    expected: usize,
) -> CgmResult<Vec<CgmRealSourceValue>> {
    let precision = picture
        .controls
        .vdc_real_precision
        .unwrap_or(metafile.vdc_real_precision);
    let values = decode_binary_real_source_values(parameters, precision, element.source_offset)?;
    if values.len() != expected {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!(
                "real primitive requires {expected} VDC values, found {}",
                values.len()
            ),
        });
    }
    Ok(values)
}

fn require_real_point_count(
    points: &[CgmRealVdcPoint],
    expected: usize,
    element: &CgmElement,
    kind: &str,
) -> CgmResult<()> {
    if points.len() != expected {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!("{kind} requires {expected} points, found {}", points.len()),
        });
    }
    Ok(())
}

/// Decodes the bounded integer-VDC form of CGM POLYBEZIER.
///
/// The first 16-bit value is the CGM continuity indicator; the remaining
/// parameters are VDC coordinate pairs. The adapter deliberately retains this
/// source record rather than mapping it to generic cubic segments before the
/// selected corpus has established that mapping's topology and continuity
/// policy.
fn decode_polybezier_records(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    element: &CgmElement,
) -> CgmResult<(u16, Vec<[i32; 2]>)> {
    if metafile.vdc_type != CgmVdcType::Integer || metafile.integer_precision != 16 {
        return Err(CgmError::UnsupportedIntegerPrecision {
            offset: element.source_offset,
            value: metafile.integer_precision,
        });
    }
    if parameters.len() < 6 || !(parameters.len() - 2).is_multiple_of(4) {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!(
                "polybezier requires one continuity value followed by 16-bit VDC pairs, found {} parameter bytes",
                parameters.len()
            ),
        });
    }

    let continuity = u16::from_be_bytes([parameters[0], parameters[1]]);
    let points = parameters[2..]
        .chunks_exact(4)
        .map(|pair| {
            [
                i16::from_be_bytes([pair[0], pair[1]]) as i32,
                i16::from_be_bytes([pair[2], pair[3]]) as i32,
            ]
        })
        .collect::<Vec<_>>();
    validate_polybezier_point_count(continuity, points.len(), element)?;
    Ok((continuity, points))
}

fn validate_polybezier_point_count(
    continuity: u16,
    point_count: usize,
    element: &CgmElement,
) -> CgmResult<()> {
    let valid = match continuity {
        1 => point_count >= 4 && point_count.is_multiple_of(4),
        2 => point_count >= 4 && (point_count - 1).is_multiple_of(3),
        _ => false,
    };
    if valid {
        return Ok(());
    }
    let expected = match continuity {
        1 => "4n points for discontinuous continuity 1",
        2 => "3n+1 points for continuous continuity 2",
        _ => "continuity 1 (discontinuous) or 2 (continuous)",
    };
    Err(CgmError::InvalidPrimitive {
        offset: element.source_offset,
        reason: format!(
            "polybezier requires {expected}; found continuity {continuity} with {point_count} points"
        ),
    })
}

fn decode_fixed_integer_vdc_points(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    element: &CgmElement,
    point_count: usize,
) -> CgmResult<Vec<[i32; 2]>> {
    let expected_values = point_count
        .checked_mul(2)
        .ok_or_else(|| CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "fixed coordinate count overflowed".to_owned(),
        })?;
    let values = decode_fixed_i16_values(parameters, metafile, element, expected_values)?;
    Ok(values
        .chunks_exact(2)
        .map(|pair| [pair[0], pair[1]])
        .collect())
}

fn decode_arc_closure(value: i32, element: &CgmElement) -> CgmResult<CgmArcClosure> {
    match value {
        0 => Ok(CgmArcClosure::Chord),
        1 => Ok(CgmArcClosure::Pie),
        other => Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!("closed arc closure must be CHORD (0) or PIE (1), found {other}"),
        }),
    }
}

fn decode_fixed_i16_values(
    parameters: &[u8],
    metafile: &CgmMetafileDescriptor,
    element: &CgmElement,
    value_count: usize,
) -> CgmResult<Vec<i32>> {
    if metafile.vdc_type != CgmVdcType::Integer || metafile.integer_precision != 16 {
        return Err(CgmError::UnsupportedIntegerPrecision {
            offset: element.source_offset,
            value: metafile.integer_precision,
        });
    }
    let expected_bytes = value_count
        .checked_mul(2)
        .ok_or_else(|| CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: "fixed parameter length overflowed".to_owned(),
        })?;
    if parameters.len() != expected_bytes {
        return Err(CgmError::InvalidPrimitive {
            offset: element.source_offset,
            reason: format!(
                "expected {expected_bytes} bytes for {value_count} integer values, found {}",
                parameters.len()
            ),
        });
    }
    Ok(parameters
        .chunks_exact(2)
        .map(|pair| i16::from_be_bytes([pair[0], pair[1]]) as i32)
        .collect())
}

/// Resolves the small descriptor profile needed before primitive parameters
/// have coordinate meaning. This deliberately stops before attributes and
/// primitive lowering; those remain later CGM-owned stages.
fn apply_descriptor(
    element: &CgmElement,
    parameters: &[u8],
    lifecycle: Lifecycle,
    metafile: &mut CgmMetafileDescriptor,
    current_picture: &mut Option<PictureBuilder>,
) -> CgmResult<bool> {
    match (element.class, element.id) {
        // VDC TYPE selects coordinate representation before picture data. Both
        // standards-defined enum values are retained here; coordinate values
        // remain gated independently by their precision profile.
        (1, 3) if lifecycle == Lifecycle::Metafile => {
            let value = read_parameter_u16(parameters, element, "VDC type")?;
            metafile.vdc_type = match value {
                0 => CgmVdcType::Integer,
                1 => CgmVdcType::Real,
                _ => {
                    return Err(CgmError::UnsupportedVdcType {
                        offset: element.source_offset,
                        value,
                    })
                }
            };
            Ok(true)
        }
        (1, 5) if lifecycle == Lifecycle::Metafile => {
            metafile.real_precision = decode_real_precision(parameters, element, "REAL PRECISION")?;
            Ok(true)
        }
        (1, 4) if lifecycle == Lifecycle::Metafile => {
            let value = read_parameter_u16(parameters, element, "integer precision")?;
            if value != 16 {
                return Err(CgmError::UnsupportedIntegerPrecision {
                    offset: element.source_offset,
                    value,
                });
            }
            metafile.integer_precision = value;
            Ok(true)
        }
        (1, 7) if lifecycle == Lifecycle::Metafile => {
            let value = read_parameter_u16(parameters, element, "color precision")?;
            if value != 8 {
                return Err(CgmError::UnsupportedColorPrecision {
                    offset: element.source_offset,
                    kind: "direct color",
                    value,
                });
            }
            metafile.color_precision = value;
            Ok(true)
        }
        (1, 8) if lifecycle == Lifecycle::Metafile => {
            let value = read_parameter_u16(parameters, element, "color index precision")?;
            if !matches!(value, 8 | 16) {
                return Err(CgmError::UnsupportedColorPrecision {
                    offset: element.source_offset,
                    kind: "color index",
                    value,
                });
            }
            metafile.color_index_precision = value;
            Ok(true)
        }
        (1, 10) if lifecycle == Lifecycle::Metafile => {
            if metafile.color_precision != 8 {
                return Err(CgmError::UnsupportedColorPrecision {
                    offset: element.source_offset,
                    kind: "direct color value extent",
                    value: metafile.color_precision,
                });
            }
            let values: [u8; 6] =
                parameters
                    .try_into()
                    .map_err(|_| CgmError::InvalidLifecycle {
                        offset: element.source_offset,
                        reason: format!(
                            "color value extent requires six 8-bit RGB components, found {} bytes",
                            parameters.len()
                        ),
                    })?;
            metafile.color_value_extent = Some(crate::CgmColorValueExtent {
                minimum: [values[0], values[1], values[2]],
                maximum: [values[3], values[4], values[5]],
            });
            Ok(true)
        }
        (2, 1) if lifecycle == Lifecycle::PictureDescriptor => {
            let picture = active_picture_descriptor(element, current_picture)?;
            let mode = read_parameter_u16(parameters, element, "scaling mode")?;
            picture.scaling_mode = match mode {
                0 => CgmScalingMode::Abstract,
                1 => CgmScalingMode::Metric,
                _ => {
                    return Err(CgmError::InvalidLifecycle {
                        offset: element.source_offset,
                        reason: format!("unsupported scaling mode {mode}"),
                    });
                }
            };
            picture.metric_scale_bytes = (mode == 1).then(|| parameters[2..].to_vec());
            Ok(true)
        }
        (2, 2) if lifecycle == Lifecycle::PictureDescriptor => {
            let picture = active_picture_descriptor(element, current_picture)?;
            let mode = read_parameter_u16(parameters, element, "color selection mode")?;
            picture.color_selection_mode = match mode {
                0 => CgmColorSelectionMode::Indexed,
                1 => CgmColorSelectionMode::Direct,
                _ => {
                    return Err(CgmError::InvalidLifecycle {
                        offset: element.source_offset,
                        reason: format!("unsupported color selection mode {mode}"),
                    });
                }
            };
            Ok(true)
        }
        (2, id @ 3..=5)
            if matches!(
                lifecycle,
                Lifecycle::PictureDescriptor | Lifecycle::PictureBody
            ) =>
        {
            let mode = CgmSpecificationMode::from_source_value(read_parameter_u16(
                parameters,
                element,
                "specification mode",
            )?);
            let picture = current_picture
                .as_mut()
                .ok_or_else(|| CgmError::InvalidLifecycle {
                    offset: element.source_offset,
                    reason: "specification mode has no active picture".to_owned(),
                })?;
            match id {
                3 => {
                    picture.descriptor.line_width_specification_mode = Some(mode);
                    picture.state.line_width_specification_mode = Some(mode);
                }
                4 => {
                    picture.descriptor.marker_size_specification_mode = Some(mode);
                    picture.state.marker_size_specification_mode = Some(mode);
                }
                5 => {
                    picture.descriptor.edge_width_specification_mode = Some(mode);
                    picture.state.edge_width_specification_mode = Some(mode);
                }
                _ => unreachable!("specification-mode element ID is constrained by the match"),
            }
            Ok(true)
        }
        (2, 7) if lifecycle == Lifecycle::PictureDescriptor => {
            let color = decode_color(parameters, metafile, current_picture, element)?;
            active_picture_descriptor(element, current_picture)?.background_color = Some(color);
            Ok(true)
        }
        (3, 1) if lifecycle == Lifecycle::PictureBody => {
            let value = read_parameter_u16(parameters, element, "VDC integer precision")?;
            if value != 16 {
                return Err(CgmError::UnsupportedIntegerPrecision {
                    offset: element.source_offset,
                    value,
                });
            }
            current_picture
                .as_mut()
                .ok_or_else(|| CgmError::InvalidLifecycle {
                    offset: element.source_offset,
                    reason: "VDC integer precision has no active picture".to_owned(),
                })?
                .controls
                .vdc_integer_precision = Some(value);
            Ok(true)
        }
        (3, 2) if lifecycle == Lifecycle::PictureBody => {
            let precision = decode_real_precision(parameters, element, "VDC REAL PRECISION")?;
            current_picture
                .as_mut()
                .ok_or_else(|| CgmError::InvalidLifecycle {
                    offset: element.source_offset,
                    reason: "VDC real precision has no active picture".to_owned(),
                })?
                .controls
                .vdc_real_precision = Some(precision);
            Ok(true)
        }
        (2, 6) if lifecycle == Lifecycle::PictureDescriptor => {
            if metafile.vdc_type == CgmVdcType::Real {
                let points =
                    decode_real_vdc_points(parameters, metafile.vdc_real_precision, element)?;
                if points.len() != 2 {
                    return Err(CgmError::InvalidVdcExtent {
                        offset: element.source_offset,
                        reason: format!(
                            "real VDC extent requires two points, found {}",
                            points.len()
                        ),
                    });
                }
                if points[0][0].value() == points[1][0].value()
                    || points[0][1].value() == points[1][1].value()
                {
                    return Err(CgmError::InvalidVdcExtent {
                        offset: element.source_offset,
                        reason: "real extent has zero width or height".to_owned(),
                    });
                }
                let descriptor = active_picture_descriptor(element, current_picture)?;
                descriptor.real_vdc_extent = Some(CgmRealVdcExtent {
                    first: points[0].clone(),
                    second: points[1].clone(),
                });
                descriptor.real_vdc_extent_origin = Some(CgmVdcExtentOrigin::ExplicitSource);
                return Ok(true);
            }
            if metafile.integer_precision != 16 {
                return Err(CgmError::UnsupportedIntegerPrecision {
                    offset: element.source_offset,
                    value: metafile.integer_precision,
                });
            }
            if parameters.len() != 8 {
                return Err(CgmError::InvalidVdcExtent {
                    offset: element.source_offset,
                    reason: format!(
                        "expected four 16-bit coordinates, found {} bytes",
                        parameters.len()
                    ),
                });
            }
            let coordinates = parameters
                .chunks_exact(2)
                .map(|pair| i16::from_be_bytes([pair[0], pair[1]]) as i32)
                .collect::<Vec<_>>();
            let extent = CgmVdcExtent {
                first: [coordinates[0], coordinates[1]],
                second: [coordinates[2], coordinates[3]],
            };
            if extent.first[0] == extent.second[0] || extent.first[1] == extent.second[1] {
                return Err(CgmError::InvalidVdcExtent {
                    offset: element.source_offset,
                    reason: "extent has zero width or height".to_owned(),
                });
            }
            active_picture_descriptor(element, current_picture)?.vdc_extent = Some(extent);
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Decodes the three signed 16-bit fields defined by FIPS PUB 128 / ANSI
/// X3.122 Part 3 for REAL PRECISION and VDC REAL PRECISION. Only the observed
/// S1000D `(0,9,23)` representation is admitted as descriptor meaning in this
/// slice; other legal shapes remain explicit unsupported profiles.
fn decode_real_precision(
    parameters: &[u8],
    element: &CgmElement,
    kind: &'static str,
) -> CgmResult<CgmRealPrecision> {
    if parameters.len() != 6 {
        return Err(CgmError::InvalidRealPrecision {
            offset: element.source_offset,
            kind,
            reason: format!(
                "expected three 16-bit fields, found {} bytes",
                parameters.len()
            ),
        });
    }
    let values = parameters
        .chunks_exact(2)
        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
        .collect::<Vec<_>>();
    match (values[0], values[1], values[2]) {
        (0, 9, 23) => Ok(CgmRealPrecision::Floating32),
        (1, 16, 16) => Ok(CgmRealPrecision::Fixed32),
        (representation, exponent_or_whole, fraction) => Err(CgmError::UnsupportedRealPrecision {
            offset: element.source_offset,
            kind,
            representation,
            exponent_or_whole,
            fraction,
        }),
    }
}

fn active_picture_descriptor<'a>(
    element: &CgmElement,
    current_picture: &'a mut Option<PictureBuilder>,
) -> CgmResult<&'a mut CgmPictureDescriptor> {
    current_picture
        .as_mut()
        .map(|picture| &mut picture.descriptor)
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: "picture descriptor has no active picture".to_owned(),
        })
}

fn read_parameter_u16(
    parameters: &[u8],
    element: &CgmElement,
    name: &'static str,
) -> CgmResult<u16> {
    let value = parameters
        .get(..2)
        .ok_or_else(|| CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: format!("{name} requires a 16-bit parameter"),
        })?;
    Ok(u16::from_be_bytes([value[0], value[1]]))
}

fn decode_string(parameters: &[u8], element_offset: usize) -> CgmResult<String> {
    let Some((&first, remaining)) = parameters.split_first() else {
        return Ok(String::new());
    };
    if first == 255 {
        return Err(CgmError::InvalidString {
            offset: element_offset,
            reason: "extended CGM strings are outside the initial profile".to_owned(),
        });
    }

    let length = first as usize;
    let bytes = remaining
        .get(..length)
        .ok_or_else(|| CgmError::InvalidString {
            offset: element_offset,
            reason: format!(
                "declared string length {length} exceeds {} available bytes",
                remaining.len()
            ),
        })?;
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

fn expect_state(actual: Lifecycle, expected: Lifecycle, element: &CgmElement) -> CgmResult<()> {
    if actual != expected {
        return Err(CgmError::InvalidLifecycle {
            offset: element.source_offset,
            reason: format!(
                "{:?} requires state {expected:?}, found {actual:?}",
                element.delimiter
            ),
        });
    }
    Ok(())
}

fn padded_end(
    bytes: &[u8],
    start: usize,
    length: usize,
    context: &'static str,
) -> CgmResult<usize> {
    let end = start.checked_add(length).ok_or(CgmError::Truncated {
        offset: start,
        context,
    })?;
    let padded = end.checked_add(length & 1).ok_or(CgmError::Truncated {
        offset: end,
        context,
    })?;
    require_range(bytes, start, padded - start, context)?;
    Ok(padded)
}

fn require_range(
    bytes: &[u8],
    start: usize,
    length: usize,
    context: &'static str,
) -> CgmResult<()> {
    let end = start.checked_add(length).ok_or(CgmError::Truncated {
        offset: start,
        context,
    })?;
    if end > bytes.len() {
        return Err(CgmError::Truncated {
            offset: start,
            context,
        });
    }
    Ok(())
}

fn read_u16(bytes: &[u8], offset: usize, context: &'static str) -> CgmResult<u16> {
    let value = bytes
        .get(offset..offset + 2)
        .ok_or(CgmError::Truncated { offset, context })?;
    Ok(u16::from_be_bytes([value[0], value[1]]))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lifecycle {
    BeforeMetafile,
    Metafile,
    PictureDescriptor,
    PictureBody,
    Ended,
}

#[derive(Debug)]
struct PictureBuilder {
    name: String,
    begin_element: usize,
    body_element: Option<usize>,
    descriptor: CgmPictureDescriptor,
    controls: CgmPictureControlState,
    state: CgmPresentationState,
    attributes: Vec<CgmAttribute>,
    primitives: Vec<CgmPrimitive>,
    text_records: Vec<CgmTextRecord>,
    cell_arrays: Vec<CgmCellArrayRecord>,
    color_tables: Vec<CgmColorTableRecord>,
    pattern_tables: Vec<CgmPatternTableRecord>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polybezier_element() -> CgmElement {
        CgmElement {
            index: 0,
            source_offset: 42,
            encoded_length: 0,
            header_length: 2,
            class: 4,
            id: 26,
            parameter_length: 0,
            partitions: Vec::new(),
            support: ElementSupport::Primitive,
            delimiter: None,
        }
    }

    fn header(class: u16, id: u16, length: u16) -> [u8; 2] {
        ((class << 12) | (id << 5) | length).to_be_bytes()
    }

    fn element(class: u16, id: u16, parameters: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(header(class, id, parameters.len() as u16));
        bytes.extend(parameters);
        if !parameters.len().is_multiple_of(2) {
            bytes.push(0);
        }
        bytes
    }

    fn minimal_document() -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(0, 4, &[]));
        // Polymarker remains source-only and keeps this document useful for
        // proving primitive preservation without marker realization.
        bytes.extend(element(4, 3, &[0, 1, 0, 2]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));
        bytes
    }

    #[test]
    fn polybezier_point_cadence_depends_on_source_continuity() {
        let element = polybezier_element();
        for (continuity, points) in [(1, 4), (1, 8), (2, 4), (2, 7), (2, 10)] {
            validate_polybezier_point_count(continuity, points, &element)
                .expect("valid source cadence should be accepted");
        }
        for (continuity, points) in [(0, 4), (1, 7), (2, 8), (3, 4)] {
            assert!(matches!(
                validate_polybezier_point_count(continuity, points, &element),
                Err(CgmError::InvalidPrimitive { .. })
            ));
        }
    }

    #[test]
    fn admitted_real_vdc_descriptor_and_extent_preserve_fixed_source_values() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        bytes.extend(element(1, 3, &[0, 1]));
        bytes.extend(element(1, 5, &[0, 0, 0, 9, 0, 23]));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(
            2,
            6,
            &[
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
                0x00, 0x00,
            ],
        ));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default()).unwrap();
        let extent = inspection.pictures[0]
            .descriptor
            .real_vdc_extent
            .as_ref()
            .unwrap();
        assert_eq!(
            inspection.pictures[0].descriptor.real_vdc_extent_origin,
            Some(CgmVdcExtentOrigin::ExplicitSource)
        );
        assert_eq!(extent.first[0].value(), 0.0);
        assert_eq!(extent.second[0].value(), 1.0);
        let elements = inspect_binary_cgm_framing(&bytes, DecodeLimits::default())
            .expect("framing does not interpret the unsupported numeric profile");
        assert_eq!(elements.len(), 8);
        assert_eq!((elements[1].class, elements[1].id), (1, 3));
        assert_eq!(
            parameter_bytes(&bytes, &elements[2]).unwrap(),
            [0, 0, 0, 9, 0, 23]
        );
    }

    #[test]
    fn omitted_real_vdc_extent_resolves_the_binary_standard_default_with_provenance() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        bytes.extend(element(1, 3, &[0, 1]));
        bytes.extend(element(1, 5, &[0, 0, 0, 9, 0, 23]));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(
            4,
            1,
            &[
                0x00, 0x00, 0x00, 0x00, 0x3f, 0x00, 0x00, 0x00, 0x3f, 0x00, 0x00, 0x00, 0x3f, 0x00,
                0x00, 0x00,
            ],
        ));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default()).unwrap();
        let picture = &inspection.pictures[0];
        assert_eq!(
            picture.descriptor.real_vdc_extent_origin,
            Some(CgmVdcExtentOrigin::StandardDefault)
        );
        let extent = picture.descriptor.real_vdc_extent.as_ref().unwrap();
        assert_eq!(extent.first[0].value(), 0.0);
        assert!(extent.second[0].value() < 1.0);
        assert!(extent.second[0].value() > 0.99);
        let lowered = crate::lower_picture_primitives(picture).unwrap();
        assert_eq!(lowered.len(), 1);
        assert!(lowered[0].path.contours[0]
            .points
            .iter()
            .flatten()
            .all(|value| value.is_finite()));
    }

    #[test]
    fn retains_the_observed_32_bit_floating_real_precision_profile() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        bytes.extend(element(1, 3, &[0, 1]));
        bytes.extend(element(1, 5, &[0, 0, 0, 9, 0, 23]));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(3, 2, &[0, 0, 0, 9, 0, 23]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default()).unwrap();
        assert_eq!(inspection.metafile.vdc_type, CgmVdcType::Real);
        assert_eq!(
            inspection.metafile.real_precision,
            CgmRealPrecision::Floating32
        );
        assert_eq!(
            inspection.pictures[0].controls.vdc_real_precision,
            Some(CgmRealPrecision::Floating32)
        );
    }

    #[test]
    fn retains_supported_picture_body_integer_precision_and_rejects_other_values() {
        let mut supported = Vec::new();
        supported.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        supported.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        supported.extend(element(0, 4, &[]));
        supported.extend(element(3, 1, &[0, 16]));
        supported.extend(element(0, 5, &[]));
        supported.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&supported, DecodeLimits::default())
            .expect("the admitted 16-bit picture override should inspect");
        assert_eq!(
            inspection.pictures[0].controls.vdc_integer_precision,
            Some(16)
        );
        assert!(inspection.diagnostics.is_empty());

        let mut unsupported = supported;
        let precision = unsupported
            .windows(2)
            .position(|window| window == header(3, 1, 2))
            .expect("synthetic control header should exist");
        unsupported[precision + 3] = 32;
        assert!(matches!(
            inspect_binary_cgm(&unsupported, DecodeLimits::default()),
            Err(CgmError::UnsupportedIntegerPrecision { value: 32, .. })
        ));
    }

    #[test]
    fn rejects_unadmitted_and_malformed_real_precision_profiles() {
        let mut unsupported = Vec::new();
        unsupported.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        unsupported.extend(element(1, 5, &[0, 0, 0, 12, 0, 52]));
        assert!(matches!(
            inspect_binary_cgm(&unsupported, DecodeLimits::default()),
            Err(CgmError::UnsupportedRealPrecision {
                representation: 0,
                exponent_or_whole: 12,
                fraction: 52,
                ..
            })
        ));

        let mut malformed = Vec::new();
        malformed.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        malformed.extend(element(1, 5, &[0, 0, 0, 9]));
        assert!(matches!(
            inspect_binary_cgm(&malformed, DecodeLimits::default()),
            Err(CgmError::InvalidRealPrecision { .. })
        ));
    }

    #[test]
    fn decodes_evidenced_real_values_without_losing_source_bytes() {
        let floating = decode_binary_real_source_values(
            &1.25_f32.to_bits().to_be_bytes(),
            CgmRealPrecision::Floating32,
            40,
        )
        .unwrap();
        assert_eq!(floating[0].value(), 1.25);
        assert_eq!(floating[0].encoded, 1.25_f32.to_bits().to_be_bytes());

        let fixed = decode_binary_real_source_values(
            &[0xff, 0xff, 0x80, 0x00, 0x00, 0x01, 0x80, 0x00],
            CgmRealPrecision::Fixed32,
            80,
        )
        .unwrap();
        assert_eq!(fixed[0].value(), -0.5);
        assert_eq!(fixed[1].value(), 1.5);
        assert_eq!(fixed[0].encoded, [0xff, 0xff, 0x80, 0x00]);
    }

    #[test]
    fn rejects_truncated_non_finite_and_unobserved_real_values() {
        assert!(matches!(
            decode_binary_real_source_values(&[0, 0, 0], CgmRealPrecision::Floating32, 12),
            Err(CgmError::InvalidRealValue { offset: 12, .. })
        ));
        assert!(matches!(
            decode_binary_real_source_values(
                &f32::NAN.to_bits().to_be_bytes(),
                CgmRealPrecision::Floating32,
                20
            ),
            Err(CgmError::InvalidRealValue { offset: 20, .. })
        ));
        assert!(matches!(
            decode_binary_real_source_values(&[0; 8], CgmRealPrecision::Floating64, 24),
            Err(CgmError::InvalidRealValue { offset: 24, .. })
        ));
    }

    #[test]
    fn rejects_odd_disjoint_polyline_point_counts_without_dropping_a_point() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(4, 2, &[0, 0, 0, 0, 0, 1, 0, 1, 0, 2, 0, 2]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("odd disjoint point counts must not silently lose a point");
        assert!(matches!(
            error,
            CgmError::InvalidPrimitive { ref reason, .. }
                if reason == "disjoint polyline requires point pairs, found 3 points"
        ));
    }

    fn stateful_two_picture_document() -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        bytes.extend(element(1, 3, &[0, 0]));
        bytes.extend(element(1, 4, &[0, 16]));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(2, 1, &[0, 0]));
        bytes.extend(element(2, 2, &[0, 1]));
        bytes.extend(element(2, 6, &[0, 0, 3, 232, 3, 232, 0, 0]));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(3, 5, &[0, 0, 0, 0, 3, 232, 3, 232]));
        bytes.extend(element(3, 6, &[0, 1]));
        bytes.extend(element(5, 3, &[0, 3]));
        bytes.extend(element(4, 1, &[0, 0, 0, 0, 0, 1, 0, 1]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 3, &[3, b't', b'w', b'o']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(4, 1, &[0, 0, 0, 0, 0, 1, 0, 1]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));
        bytes
    }

    #[test]
    fn inspects_lifecycle_and_preserves_source_only_primitives() {
        let inspection = inspect_binary_cgm(&minimal_document(), DecodeLimits::default())
            .expect("minimal binary CGM should inspect");

        assert_eq!(inspection.metafile_name, "test");
        assert_eq!(inspection.pictures.len(), 1);
        assert_eq!(inspection.pictures[0].name, "one");
        assert_eq!(inspection.elements.len(), 6);
        assert!(inspection.diagnostics.is_empty());
        assert_eq!(inspection.pictures[0].primitives.len(), 1);
        assert_eq!(
            inspection.pictures[0].primitives[0].kind,
            CgmPrimitiveKind::Polymarker {
                points: vec![[1, 2]],
            }
        );
    }

    #[test]
    fn preserves_positioned_text_without_selecting_layout_or_rendering() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(5, 14, &[7]));
        bytes.extend(element(
            4,
            4,
            &[0, 10, 0, 20, 0, 1, 5, b'L', b'a', b'b', b'e', b'l'],
        ));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect("positioned text should remain source-inspectable");
        assert!(inspection.elements.iter().any(|element| {
            element.class == 4 && element.id == 4 && element.support == ElementSupport::Text
        }));
        assert_eq!(inspection.pictures[0].text_records.len(), 1);
        assert_eq!(
            inspection.pictures[0].text_records[0].state.text_color,
            Some(CgmColor::Indexed(vec![7]))
        );
        assert!(matches!(
            &inspection.pictures[0].text_records[0].kind,
            CgmTextRecordKind::Text {
                position: [10, 20],
                final_flag: 1,
                text,
            } if text == "Label"
        ));
        assert!(inspection.pictures[0].primitives.is_empty());
    }

    #[test]
    fn retains_character_expansion_and_edge_join_without_realizing_them() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(5, 12, &[0x3f, 0x80, 0x00, 0x00]));
        bytes.extend(element(5, 45, &[0, 3]));
        bytes.extend(element(4, 1, &[0, 0, 0, 0, 0, 1, 0, 1]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect("source-only character expansion and edge join should inspect");
        let picture = &inspection.pictures[0];
        assert!(inspection.diagnostics.is_empty());
        assert_eq!(picture.attributes.len(), 2);
        assert_eq!(
            picture.primitives[0].state.character_expansion,
            Some(vec![0x3f, 0x80, 0x00, 0x00])
        );
        assert_eq!(picture.primitives[0].state.edge_join, Some(3));
    }

    #[test]
    fn inventories_terminal_odd_embedded_defaults_replacement_record() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        // The embedded element has one parameter byte and intentionally omits
        // only its terminal inner pad. The enclosing defaults-replacement
        // element still has ordinary outer-stream padding.
        let embedded = [header(5, 29, 1).as_slice(), &[6]].concat();
        bytes.extend(element(1, 12, &embedded));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect("terminal embedded padding omission should remain source-inspectable");
        let replacement = inspection
            .metafile_defaults_replacements
            .first()
            .expect("defaults replacement should be retained");
        assert_eq!(replacement.parameters, embedded);
        assert_eq!(replacement.embedded_elements.len(), 1);
        assert_eq!(replacement.embedded_elements[0].payload_offset, 0);
        assert_eq!(replacement.embedded_elements[0].class, 5);
        assert_eq!(replacement.embedded_elements[0].id, 29);
        assert_eq!(replacement.embedded_elements[0].parameter_length, 1);
        assert_eq!(replacement.embedded_elements[0].encoded_length, 3);
    }

    #[test]
    fn rejects_truncated_embedded_defaults_replacement_record() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[4, b't', b'e', b's', b't']));
        // Embedded header declares one parameter byte, but the payload ends
        // before that byte. The enclosing record itself remains well framed.
        bytes.extend(element(1, 12, &header(5, 29, 1)));
        bytes.extend(element(0, 3, &[3, b'o', b'n', b'e']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("truncated embedded defaults record must fail source inspection");
        assert!(matches!(
            error,
            CgmError::Truncated {
                context: "short-form parameters",
                ..
            }
        ));
    }

    #[test]
    fn rejects_non_binary_signature() {
        let error = inspect_binary_cgm(b"BEGMF sample", DecodeLimits::default())
            .expect_err("clear-text signature must not enter the binary decoder");
        assert!(matches!(error, CgmError::UnsupportedEncoding { .. }));
    }

    #[test]
    fn rejects_truncated_short_parameters() {
        let bytes = [header(0, 1, 4), [1, b'x']].concat();
        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("truncated parameters must fail");
        assert!(matches!(error, CgmError::Truncated { .. }));
    }

    #[test]
    fn rejects_oversized_input_before_parsing() {
        let limits = DecodeLimits {
            max_input_bytes: 3,
            ..DecodeLimits::default()
        };
        let error = inspect_binary_cgm(&minimal_document(), limits)
            .expect_err("oversized input must fail before parsing");
        assert!(matches!(error, CgmError::InputTooLarge { .. }));
    }

    #[test]
    fn decodes_partitioned_long_form_parameters() {
        let mut bytes = Vec::new();
        bytes.extend(header(0, 1, 31));
        bytes.extend(0x8003u16.to_be_bytes());
        bytes.extend([1, b'a', 0]);
        bytes.push(0);
        bytes.extend(0x0002u16.to_be_bytes());
        bytes.extend([b'b', b'c']);
        bytes.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect("partitioned element should inspect");
        assert_eq!(inspection.elements[0].partitions.len(), 2);
        assert_eq!(
            parameter_bytes(&bytes, &inspection.elements[0]).expect("parameters"),
            [1, b'a', 0, b'b', b'c']
        );
    }

    #[test]
    fn rejects_invalid_lifecycle_order() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[1, b'x']));
        bytes.extend(element(0, 4, &[]));
        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("picture body before picture must fail");
        assert!(matches!(error, CgmError::InvalidLifecycle { .. }));
    }

    #[test]
    fn accepts_two_byte_zero_record_padding() {
        let mut bytes = minimal_document();
        bytes.extend([0, 0]);

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect("two-byte zero record padding should be preserved");
        assert_eq!(inspection.trailing_padding_bytes, 2);
    }

    #[test]
    fn rejects_nonzero_trailing_data() {
        let mut bytes = minimal_document();
        bytes.extend([0, 1]);

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("nonzero trailing data must not be treated as alignment padding");
        assert!(matches!(error, CgmError::TrailingData { count: 2 }));
    }

    #[test]
    fn rejects_truncated_long_form_partition() {
        let mut bytes = Vec::new();
        bytes.extend(header(0, 1, 31));
        bytes.extend(0x0004u16.to_be_bytes());
        bytes.extend([1, b'x']);

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("a truncated long-form partition must fail");
        assert!(matches!(error, CgmError::Truncated { .. }));
    }

    #[test]
    fn enforces_partition_limit() {
        let mut bytes = Vec::new();
        bytes.extend(header(0, 1, 31));
        bytes.extend(0x8002u16.to_be_bytes());
        bytes.extend([1, b'x']);
        bytes.extend(0x0002u16.to_be_bytes());
        bytes.extend([0, 0]);
        let limits = DecodeLimits {
            max_partitions_per_element: 1,
            ..DecodeLimits::default()
        };

        let error = inspect_binary_cgm(&bytes, limits)
            .expect_err("a continued element must respect the partition limit");
        assert!(matches!(error, CgmError::PartitionLimit { limit: 1, .. }));
    }

    #[test]
    fn enforces_parameter_limit() {
        let limits = DecodeLimits {
            max_parameter_bytes: 2,
            ..DecodeLimits::default()
        };

        let error = inspect_binary_cgm(&minimal_document(), limits)
            .expect_err("element parameters must respect the configured limit");
        assert!(matches!(
            error,
            CgmError::ParameterLimit {
                actual: 5,
                limit: 2,
                ..
            }
        ));
    }

    #[test]
    fn preserves_source_extent_orientation_and_resets_picture_state() {
        let inspection =
            inspect_binary_cgm(&stateful_two_picture_document(), DecodeLimits::default())
                .expect("descriptor profile should inspect");

        assert_eq!(inspection.metafile.vdc_type, CgmVdcType::Integer);
        assert_eq!(inspection.metafile.integer_precision, 16);
        assert_eq!(inspection.pictures.len(), 2);
        assert_eq!(
            inspection.pictures[0].descriptor.vdc_extent,
            Some(CgmVdcExtent {
                first: [0, 1000],
                second: [1000, 0],
            })
        );
        assert_eq!(
            inspection.pictures[0].descriptor.color_selection_mode,
            CgmColorSelectionMode::Direct
        );
        assert_eq!(
            inspection.pictures[1].descriptor.vdc_extent, None,
            "a second picture must not inherit the prior picture extent"
        );
        assert_eq!(
            inspection.pictures[1].descriptor.color_selection_mode,
            CgmColorSelectionMode::Indexed,
            "a second picture must start from CGM descriptor defaults"
        );
        assert_eq!(
            inspection.pictures[0].primitives[0].state.line_width,
            Some(vec![0, 3]),
            "the first picture should retain its explicit drawing state"
        );
        assert_eq!(
            inspection.pictures[1].primitives[0].state.line_width, None,
            "a second picture must not inherit the first picture's drawing state"
        );
        assert_eq!(
            inspection.pictures[0].controls.clip_rectangle,
            Some(CgmVdcExtent {
                first: [0, 0],
                second: [1000, 1000],
            })
        );
        assert_eq!(
            inspection.pictures[0].controls.clip_indicator,
            Some(CgmClipIndicator::On)
        );
        assert_eq!(
            inspection.pictures[0].primitives[0].controls, inspection.pictures[0].controls,
            "a primitive must snapshot the active picture-body controls"
        );
        assert_eq!(
            inspection.pictures[1].controls,
            CgmPictureControlState::default(),
            "a second picture must not inherit the first picture's controls"
        );
        assert_eq!(
            inspection.pictures[1].primitives[0].controls,
            CgmPictureControlState::default(),
            "a primitive must not inherit controls from an earlier picture"
        );
    }

    #[test]
    fn rejects_degenerate_real_vdc_extent_before_primitive_interpretation() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[1, b'x']));
        bytes.extend(element(1, 3, &[0, 1]));
        bytes.extend(element(1, 5, &[0, 0, 0, 9, 0, 23]));
        bytes.extend(element(0, 3, &[1, b'p']));
        bytes.extend(element(2, 6, &[0; 16]));

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("real VDC coordinates must remain explicit until supported");
        assert!(matches!(error, CgmError::InvalidVdcExtent { .. }));
    }

    #[test]
    fn rejects_unsupported_color_precisions_before_color_interpretation() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[1, b'x']));
        bytes.extend(element(1, 7, &[0, 16]));

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("unadmitted direct-color precision must fail at the CGM boundary");
        assert!(matches!(
            error,
            CgmError::UnsupportedColorPrecision {
                kind: "direct color",
                value: 16,
                ..
            }
        ));
    }

    #[test]
    fn snapshots_explicit_attribute_state_at_each_primitive() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[1, b'x']));
        bytes.extend(element(0, 3, &[3, b'p', b'i', b'c']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(5, 3, &[0, 1]));
        bytes.extend(element(4, 1, &[0, 2, 0, 3, 0, 4, 0, 5]));
        bytes.extend(element(5, 3, &[0, 2]));
        bytes.extend(element(4, 1, &[0, 6, 0, 7, 0, 8, 0, 9]));
        bytes.extend(element(0, 5, &[]));
        bytes.extend(element(0, 2, &[]));

        let inspection = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect("integer polyline should inspect");
        let primitives = &inspection.pictures[0].primitives;
        assert_eq!(primitives.len(), 2);
        assert_eq!(primitives[0].attribute_count, 1);
        assert_eq!(primitives[0].state.line_width, Some(vec![0, 1]));
        assert_eq!(
            primitives[0].kind,
            CgmPrimitiveKind::Polyline {
                points: vec![[2, 3], [4, 5]],
            }
        );
        assert_eq!(primitives[1].attribute_count, 2);
        assert_eq!(primitives[1].state.line_width, Some(vec![0, 2]));
        assert_eq!(
            primitives[1].kind,
            CgmPrimitiveKind::Polyline {
                points: vec![[6, 7], [8, 9]],
            }
        );
    }

    #[test]
    fn normalizes_against_source_order_without_erasing_axis_direction() {
        let extent = CgmVdcExtent {
            first: [0, 1000],
            second: [1000, 0],
        };

        assert_eq!(extent.normalize([0, 1000]), Some([0.0, 0.0]));
        assert_eq!(extent.normalize([1000, 0]), Some([1.0, 1.0]));
        assert_eq!(extent.normalize([500, 500]), Some([0.5, 0.5]));
        assert_eq!(
            CgmVdcExtent {
                first: [0, 0],
                second: [0, 1],
            }
            .normalize([0, 0]),
            None
        );
    }

    #[test]
    fn rejects_malformed_polygon_set_record_cadence() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[1, b'x']));
        bytes.extend(element(0, 3, &[3, b'p', b'i', b'c']));
        bytes.extend(element(0, 4, &[]));
        // POLYGON SET records are two 16-bit VDC coordinates plus one
        // 16-bit edge flag. Eight bytes cannot encode whole records.
        bytes.extend(element(4, 8, &[0, 0, 0, 0, 0, 1, 0, 1]));

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("partial polygon-set records must fail during CGM decoding");
        assert!(matches!(error, CgmError::InvalidPrimitive { .. }));
    }

    #[test]
    fn rejects_unknown_polygon_set_edge_flags_without_inventing_topology() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[1, b'x']));
        bytes.extend(element(0, 3, &[3, b'p', b'i', b'c']));
        bytes.extend(element(0, 4, &[]));
        // The four admitted flags are invisible, visible, close-invisible,
        // and close-visible. A fifth value must not acquire guessed meaning.
        bytes.extend(element(4, 8, &[0, 0, 0, 0, 0, 4]));

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("unknown polygon-set flags must fail during CGM decoding");
        assert!(matches!(error, CgmError::InvalidPrimitive { .. }));
    }

    #[test]
    fn rejects_unknown_clip_indicator_without_creating_geometry() {
        let mut bytes = Vec::new();
        bytes.extend(element(0, 1, &[1, b'x']));
        bytes.extend(element(0, 3, &[3, b'p', b'i', b'c']));
        bytes.extend(element(0, 4, &[]));
        bytes.extend(element(3, 6, &[0, 2]));

        let error = inspect_binary_cgm(&bytes, DecodeLimits::default())
            .expect_err("unknown clip indicators must not silently select a policy");
        assert!(matches!(error, CgmError::InvalidPrimitive { .. }));
    }
}
