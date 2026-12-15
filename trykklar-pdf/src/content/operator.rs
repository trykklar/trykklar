//! Content Stream Operator as resolved view. Use [`crate::content::write_operator::WriteOperator`]
//! to write into the content stream a new operator.

use crate::codec::TryFromObject;
use crate::color::{Color, ColorSpace, PatternColor};
use crate::content::write_operator::{ModifyCtm, OperatorName};
use crate::content::{ResolvedCache, WalkerCache};
use crate::error::{OperationError, OperationErrorKind, ResourceKind, ResultExt};
use crate::extgstate::{
    ExtGState, FlatnessTolerance, LineCapStyle, LineDashPattern, LineJoinStyle, LineWidth,
    MiterLimit, RenderingIntent,
};
use crate::font::Font;
use crate::geometry::{
    CurveTo, CurveToControlCurrentTwo, CurveToControlOneThree, LineTo, MoveTo, PathElement,
};
use crate::inline_image::InlineImage;
use crate::optional_content::Oc;
use crate::pattern::{Pattern, Shading, TilingPaintType};
use crate::resources::ContentResources;
use crate::text::{
    CharSpace, HorizontalScale, MoveText, MoveTextSetLeading, ShowText, TextFontSize, TextLeading,
    TextRenderMode, TextRise, WordSpace,
};
use crate::unit::UserSpace;
use crate::xobject::XObject;
use crate::{Error, Matrix, Pdf, Rect, Result};
use lopdf::Object;
use lopdf::content::Operation;

/// Content Stream Operator
///
/// This is parsed from the content stream. In order to write an operator to content stream look at
/// [`crate::content::write_operator`].
///
/// ISO 32000-1:2008 Table A.1 – PDF content stream operators
#[derive(Debug, Clone)]
pub enum Operator<'a> {
    // Table 57 - Graphics State Operators
    /// > `q`: Save graphics state
    SaveGraphicsState,
    /// > `Q`: Restore graphics state
    RestoreGraphicsState,
    /// > `gs`: (PDF 1.2) Set parameters from graphics state parameter dictionary
    SetExtGState(Box<Result<ExtGState<'a>>>),
    /// > `cm`: Concatenate matrix to current transformation matrix
    ModifyCtm(Result<Matrix>),
    /// > `d`: Set line dash pattern
    SetLineDashPattern(Result<LineDashPattern>),
    /// > `i`: Set flatness tolerance
    SetFlatnessTolerance(Result<FlatnessTolerance>),
    /// > `j`: Set line join style
    SetLineJoinStyle(Result<LineJoinStyle>),
    /// > `J`: Set line cap style
    SetLineCapStyle(Result<LineCapStyle>),
    /// > `M`: Set miter limit
    SetMiterLimit(Result<MiterLimit>),
    /// > `ri`: Set color rendering intent
    SetRenderingIntent(Result<RenderingIntent>),
    /// Paint Path Operator
    ///
    /// Covering ISO 32000-1:2008 8.5.3 Table 60 - "Path-Painting Operators" operators.
    PaintPath {
        /// Fills
        fill: bool,
        /// Strokes
        stroke: bool,
    },
    /// Show Text
    ///
    /// This is an abstraction on top of all operators in ISO 32000-1:2008 "Table 109 Text-showing
    /// operators", where each operator is resolved into.
    ShowText(Result<ShowText>),
    /// > `Tf`: Set text font and size
    SetFontSize {
        /// Text font
        font: Result<Font>,
        /// Text font size
        size: Result<TextFontSize>,
    },
    /// > `Tc`: Set character spacing
    SetCharSpace(Result<CharSpace>),
    /// > `Tw`: Set word spacing
    SetWordSpace(Result<WordSpace>),
    /// > `Tz`: Set horizontal text scaling
    SetHorizontalScale(Result<HorizontalScale>),
    /// > `TL`: Set text leading
    SetTextLeading(Result<TextLeading>),
    /// > `Ts`: Set text rise
    SetTextRise(Result<TextRise>),
    /// > `Tr`: Set text rendering mode
    SetTextRenderMode(Result<TextRenderMode>),
    /// Set Stroking ColorSpace
    ///
    /// ISO 32000-1:2008 8.6.8 Table 74 - Colour Operators
    SetStrokingColorSpace(Result<ColorSpace>, Result<Color<'a>>),
    /// Set Non-Stroking ColorSpace
    ///
    /// ISO 32000-1:2008 8.6.8 Table 74 - Colour Operators
    SetNonStrokingColorSpace(Result<ColorSpace>, Result<Color<'a>>),
    /// > `SC`: (PDF 1.1) Set color for stroking operations
    /// > `SCN`: (PDF 1.2) Set color for stroking operations (ICCBased and special colour spaces)
    SetStrokingColor(Result<Color<'a>>),
    /// > `sc`: (PDF 1.1) Set color for nonstroking operations
    /// > `scn`: (PDF 1.2) Set color for nonstroking operations (ICCBased and special colour spaces)
    SetNonStrokingColor(Result<Color<'a>>),
    /// > `w`: Set line width
    SetLineWidth(Result<LineWidth>),
    /// Construct Path
    ///
    /// An abstraction over ISO 32000-1:2008 8.5.2 Path Construction Operators Table 59.
    ConstructPath(Result<PathElement<UserSpace>>),
    /// > `Do`: Invoke named XObject
    PaintXObject(Result<XObject<'a>>),
    /// > `sh`: (PDF 1.3) Paint area defined by shading pattern
    PaintShading(Result<Shading>),
    /// > `BMC`: (PDF 1.2) Begin marked-content sequence
    /// > `BDC`: (PDF 1.2) Begin marked-content sequence with property list
    BeginMarkedContent {
        /// optional content tag
        oc: Result<Option<Result<Oc>>>,
    },
    /// > `DP`: (PDF 1.2) Define marked-content point with property list
    /// > `MP`: (PDF 1.2) Define marked-content point
    MarkedContentPoint,
    /// > `EMC`: (PDF 1.2) End marked-content sequence
    EndMarkedContent,
    /// > `BT`: Begin text object
    BeginText,
    /// > `ET`: End text object
    EndText,
    /// > `Td`: Move text position
    MoveText(Result<MoveText>),
    /// > `TD`: Move text position and set leading
    MoveTextSetLeading(Result<MoveTextSetLeading>),
    /// > `T*`: Move to start of next text line
    NextLine,
    /// > `Tm`: Set text matrix and text line matrix
    SetTextMatrix(Result<Matrix>),
    /// Interset Clip
    ///
    /// Abstration over ISO 32000-1:2008 8.5.4 Table 61 - Clipping Path Operators
    IntersectClip {
        /// Using even-odd rule
        ///
        /// ISO 32000-1:2008 8.5.3.3.3 Even-Odd Rule
        even_odd: bool,
    },
    /// Compatibility Section
    ///
    /// ISO 32000-1:2008 Table 32
    /// > `BX`: (PDF 1.1) Begin a compatibility section. Unrecognized operators (along with their
    /// > operands) shall be ignored without error until the balancing EX operator is encountered.
    BeginCompatibilitySection,
    /// > `EX`: (PDF 1.1) End a compatibility section begun by a balancing BX operator. Ignore any
    /// > unrecognized operands and operators from previous matching BX onward.
    EndCompatibilitySection,
    /// Unrecognized Operator
    ///
    /// This is used in the context of an unrecognized operator in a compatibility section.
    Unrecognized,
    /// ISO 32000-1:2008 Table 113 Type 3 font operators
    /// > `d0`: Set glyph width in Type 3 font
    ///
    /// This operator is just a marker as of now.
    SetGlyphWidth,
    /// > `d1`: Set glyph width and bounding box in Type 3 font
    ///
    /// This operator is just a marker as of now.
    SetGlyphWidthAndBBox,
    /// Inline Image
    ///
    /// ISO 32000-1:2008 Table 91 - Inline Image Operators
    ///
    /// > `BI`: Begin an inline image object.
    /// > `ID`: Begin the image data for an inline image object.
    /// > `EI`: End an inline image object.
    ///
    /// The underlying lopdf content parser resolves as one inline image object behind the BI
    /// operator a stream object in the operands array that containts the dictionary and the image
    /// content.
    PaintInlineImage(Result<InlineImage>),
}

impl<'a> Operator<'a> {
    pub(crate) fn resolve(
        operation: &lopdf::content::Operation,
        content_resources: &ContentResources<'a>,
        pdf: &'a Pdf,
        cache: &mut WalkerCache<'a>,
        comp_section_stack: usize,
    ) -> Result<Self> {
        let operands = &operation.operands;
        let operands_err = |expected_size: usize| -> Error {
            Error::Operation(OperationError {
                operation: operation.clone(),
                kind: OperationErrorKind::InvalidOperands { expected_size },
            })
        };
        let op = match operation.operator.as_str() {
            "Do" => Self::PaintXObject(match &operands[..] {
                [Object::Name(xobject_key)] => cache.xobject.get_or_resolve(xobject_key, || {
                    XObject::resolve(xobject_key, content_resources, pdf)
                }),
                _ => Err(operands_err(1)),
            }),
            // 8.4.4 Graphics State Operators
            "q" => Self::SaveGraphicsState,
            "Q" => Self::RestoreGraphicsState,
            ModifyCtm::OPERATOR => {
                let matrix = Matrix::try_from_operation(operation);
                Self::ModifyCtm(matrix)
            }
            "w" => Self::SetLineWidth(match &operands[..] {
                [w_obj] => LineWidth::try_from_object(pdf, None, w_obj),
                _ => Err(operands_err(1)),
            }),
            "d" => Self::SetLineDashPattern(match &operands[..] {
                [arr, phase] => LineDashPattern::try_new(arr, phase),
                _ => Err(operands_err(2)),
            }),
            "i" => Self::SetFlatnessTolerance(match &operands[..] {
                [obj] => FlatnessTolerance::try_from_object(pdf, None, obj),
                _ => Err(operands_err(1)),
            }),
            "j" => Self::SetLineJoinStyle(match &operands[..] {
                [obj] => LineJoinStyle::try_from_object(pdf, None, obj),
                _ => Err(operands_err(1)),
            }),
            "J" => Self::SetLineCapStyle(match &operands[..] {
                [obj] => LineCapStyle::try_from_object(pdf, None, obj),
                _ => Err(operands_err(1)),
            }),
            "M" => Self::SetMiterLimit(match &operands[..] {
                [obj] => MiterLimit::try_from_object(pdf, None, obj),
                _ => Err(operands_err(1)),
            }),
            "ri" => Self::SetRenderingIntent(match &operands[..] {
                [obj] => RenderingIntent::try_from_object(pdf, None, obj),
                _ => Err(operands_err(1)),
            }),
            // 9.6.5 Table 113 - Type 3 font operators
            "d0" => Self::SetGlyphWidth,
            "d1" => Self::SetGlyphWidthAndBBox,
            // 8.6.8 Table 74 - Colour Operators
            "CS" => {
                let cs =
                    ColorSpace::resolve(operation, content_resources, pdf, &mut cache.color_space);
                let color = cs
                    .as_ref()
                    .map(ColorSpace::default_color)
                    .map_err(Clone::clone);
                Self::SetStrokingColorSpace(cs, color)
            }
            "G" | "RG" | "K" => {
                let cs =
                    ColorSpace::resolve(operation, content_resources, pdf, &mut cache.color_space);
                let color = operands
                    .iter()
                    .map(|v| v.as_float().map_err(Error::from))
                    .collect::<Result<Vec<_>>>()
                    .map(|vals| Color::Values(vals.into_boxed_slice()));
                Self::SetStrokingColorSpace(cs, color)
            }
            "cs" => {
                let cs =
                    ColorSpace::resolve(operation, content_resources, pdf, &mut cache.color_space);
                let color = cs
                    .as_ref()
                    .map(ColorSpace::default_color)
                    .map_err(Clone::clone);
                Self::SetNonStrokingColorSpace(cs, color)
            }
            "g" | "rg" | "k" => {
                let cs =
                    ColorSpace::resolve(operation, content_resources, pdf, &mut cache.color_space);
                let color = operands
                    .iter()
                    .map(|v| v.as_float().map_err(Error::from))
                    .collect::<Result<Vec<_>>>()
                    .map(|vals| Color::Values(vals.into_boxed_slice()));
                Self::SetNonStrokingColorSpace(cs, color)
            }
            "SC" => Self::SetStrokingColor(
                operands
                    .iter()
                    .map(|v| v.as_float().map_err(Error::from))
                    .collect::<Result<Vec<_>>>()
                    .map(|vals| Color::Values(vals.into_boxed_slice())),
            ),
            "sc" => Self::SetNonStrokingColor(
                operands
                    .iter()
                    .map(|v| v.as_float().map_err(Error::from))
                    .collect::<Result<Vec<_>>>()
                    .map(|vals| Color::Values(vals.into_boxed_slice())),
            ),
            "SCN" => Self::SetStrokingColor(resolve_scn_color(
                operands,
                content_resources,
                pdf,
                &mut cache.pattern,
            )),
            "scn" => Self::SetNonStrokingColor(resolve_scn_color(
                operands,
                content_resources,
                pdf,
                &mut cache.pattern,
            )),
            // 8.7.4.2 Shading Operator
            "sh" => {
                let shading = match &operands[..] {
                    [Object::Name(shading_name)] => content_resources
                        .resource_dictionaries()
                        .iter()
                        .find_map(|dict| {
                            let Ok(Object::Dictionary(shadings)) =
                                dict.get_deref(b"Shading", pdf.doc())
                            else {
                                return None;
                            };
                            let shading_obj = shadings.get_deref(shading_name, pdf.doc()).ok()?;
                            Some(Shading::resolve(shading_obj, content_resources, pdf))
                        })
                        .unwrap_or(Err(Error::ResourceNotFound {
                            kind: ResourceKind::Shading,
                            key: shading_name.to_owned(),
                        })),
                    _ => Err(operands_err(1)),
                };
                Self::PaintShading(shading)
            }
            // 8.5.3 Table 60 - Path-Painting Operators
            "S" | "s" => Self::PaintPath {
                fill: false,
                stroke: true,
            },
            "f" | "F" | "f*" => Self::PaintPath {
                fill: true,
                stroke: false,
            },
            "B" | "B*" | "b" | "b*" => Self::PaintPath {
                fill: true,
                stroke: true,
            },
            "n" => Self::PaintPath {
                fill: false,
                stroke: false,
            },
            // 8.5.2 Path Construction Operators Table 59
            "m" => {
                Self::ConstructPath(MoveTo::try_from_operation(operation).map(PathElement::MoveTo))
            }
            // lowecase L
            "l" => {
                Self::ConstructPath(LineTo::try_from_operation(operation).map(PathElement::LineTo))
            }
            "c" => Self::ConstructPath(
                CurveTo::try_from_operation(operation).map(PathElement::CurveTo),
            ),
            "v" => Self::ConstructPath(
                CurveToControlCurrentTwo::try_from_operation(operation)
                    .map(PathElement::CurveToControlCurrentTwo),
            ),
            "y" => Self::ConstructPath(
                CurveToControlOneThree::try_from_operation(operation)
                    .map(PathElement::CurveToControlOneThree),
            ),
            "re" => Self::ConstructPath(Rect::try_from_operation(operation).map(PathElement::Rect)),
            "h" => Self::ConstructPath(Ok(PathElement::Close)),
            // 9.4.3 Table 109 - Text-showing operators
            "Tj" => Operator::ShowText(ShowText::try_from_tj_string(operation)),
            "TJ" => Operator::ShowText(ShowText::try_from_tj_array(operation)),
            "'" => Operator::ShowText(ShowText::try_from_single_quote(operation)),
            "\"" => Operator::ShowText(ShowText::try_from_double_quote(operation)),
            // 9.3.1 Table 105 - Text state operators
            "Tr" => {
                let text_render_mode = match &operands[..] {
                    [mode] => match mode.as_i64() {
                        Ok(m) => TextRenderMode::try_from(m),
                        Err(e) => Err(Into::into(e)),
                    },
                    _ => Err(operands_err(12)),
                };
                Self::SetTextRenderMode(text_render_mode)
            }
            "Tf" => match operands[..] {
                [Object::Name(ref font_key), ref size_obj] => {
                    let size = TextFontSize::try_from_object(pdf, None, size_obj);
                    let font = cache.font.get_or_resolve(font_key, || {
                        Font::resolve(font_key, content_resources, pdf)
                    });
                    Self::SetFontSize { font, size }
                }
                _ => Self::SetFontSize {
                    font: Err(operands_err(2)),
                    size: Err(operands_err(2)),
                },
            },
            "Tc" => {
                let tc = match &operands[..] {
                    [obj] => CharSpace::try_from_object(pdf, None, obj),
                    _ => Err(Error::InvalidValue {
                        expected: "Tc operator must have one operand",
                        found: format!("{:?}", operands),
                    }),
                };
                Self::SetCharSpace(tc)
            }
            "Tw" => {
                let tw = match &operands[..] {
                    [obj] => WordSpace::try_from_object(pdf, None, obj),
                    _ => Err(Error::InvalidValue {
                        expected: "Tw operator must have one operand",
                        found: format!("{:?}", operands),
                    }),
                };
                Self::SetWordSpace(tw)
            }
            "Tz" => {
                let tz = match &operands[..] {
                    [obj] => HorizontalScale::try_from_object(pdf, None, obj),
                    _ => Err(Error::InvalidValue {
                        expected: "Tz operator must have one operand",
                        found: format!("{:?}", operands),
                    }),
                };
                Self::SetHorizontalScale(tz)
            }
            "TL" => {
                let tl = match &operands[..] {
                    [obj] => TextLeading::try_from_object(pdf, None, obj),
                    _ => Err(Error::InvalidValue {
                        expected: "TL operator must have one operand",
                        found: format!("{:?}", operands),
                    }),
                };
                Self::SetTextLeading(tl)
            }
            "Ts" => {
                let ts = match &operands[..] {
                    [obj] => TextRise::try_from_object(pdf, None, obj),
                    _ => Err(Error::InvalidValue {
                        expected: "Ts operator must have one operand",
                        found: format!("{:?}", operands),
                    }),
                };
                Self::SetTextRise(ts)
            } // 9.4 Table 107 - Text object operators
            "BT" => Self::BeginText,
            "ET" => Self::EndText,
            // 9.4 Table 108 - Text-positioning operators
            "Td" => Self::MoveText(MoveText::try_from_operation(operation)),
            "TD" => Self::MoveTextSetLeading(MoveTextSetLeading::try_from_operation(operation)),
            "T*" => Self::NextLine,
            "Tm" => Self::SetTextMatrix(Matrix::try_from_operation(operation)),
            // 14.6.1 Table 320 - Marked Content Operators
            // Only OC relevant information is considered
            "DP" | "MP" => Self::MarkedContentPoint,
            "BMC" => Self::BeginMarkedContent { oc: Ok(None) },
            "BDC" => {
                let oc = match &operands[..] {
                    [Object::Name(tag), properties] => {
                        if tag == b"OC" {
                            Ok(Some(Oc::resolve(properties, content_resources, pdf)))
                        } else {
                            Ok(None)
                        }
                    }
                    _ => Err(operands_err(2)),
                };
                Self::BeginMarkedContent { oc }
            }
            "EMC" => Self::EndMarkedContent,
            // 8.4.5 Graphics State Parameter Dictionaries
            "gs" => {
                let ext_g_state = match &operands[..] {
                    [Object::Name(extgstate_key)] => {
                        cache.ext_gstate.get_or_resolve(extgstate_key, || {
                            ExtGState::resolve(extgstate_key, content_resources, pdf)
                        })
                    }
                    _ => Err(operands_err(1)),
                };
                Self::SetExtGState(ext_g_state.into())
            }
            // 8.5.4 Table 61 - Clipping Path Operators
            "W" => Self::IntersectClip { even_odd: false },
            "W*" => Self::IntersectClip { even_odd: true },
            // 8.9.7 Table 92 - Inline Image Operators
            //
            // As described in the operator enum, ID and EI are not needed to be resolved here since
            // BI covers them.
            "BI" => {
                let inline_image = match &operands[..] {
                    [Object::Stream(stream)] => {
                        InlineImage::resolve(stream, content_resources, pdf)
                    }
                    _ => Err(operands_err(1)),
                };
                Self::PaintInlineImage(inline_image)
            }
            // Table 32 - Compatibility Section
            "BX" => Self::BeginCompatibilitySection,
            "EX" => Self::EndCompatibilitySection,
            _ if comp_section_stack > 0 => Self::Unrecognized,
            _ => {
                return Err(Error::Operation(OperationError {
                    operation: operation.clone(),
                    kind: OperationErrorKind::InvalidOperator,
                }));
            }
        };
        Ok(op)
    }
}

fn resolve_scn_color<'a>(
    operands: &[Object],
    content_resources: &ContentResources<'a>,
    pdf: &'a Pdf,
    cache: &mut ResolvedCache<Pattern<'a>>,
) -> Result<Color<'a>> {
    let mut scn_operands = operands.to_owned();
    let mut pattern = None;
    // check if a pattern name is set
    if let Some(scn_name) = operands.last()
        && let Object::Name(pattern_name) = scn_name
    {
        scn_operands.pop();
        pattern = Some(cache.get_or_resolve(pattern_name, || {
            Pattern::resolve(pattern_name, content_resources, pdf)
        })?);
    }
    let mut values: Option<Box<[f32]>> = None;
    if !scn_operands.is_empty() {
        values = Some(
            scn_operands
                .iter()
                .map(|v| v.as_float().map_err(Error::from))
                .collect::<Result<Vec<_>>>()?
                .into_boxed_slice(),
        );
    }
    let color = match (pattern, values) {
        (None, Some(values)) => Color::Values(values),
        (Some(Pattern::Tiling(tiling_pattern)), None) => {
            match tiling_pattern.paint_type.ok_ref()? {
                TilingPaintType::Coloured => {
                    Color::Pattern(PatternColor::ColoredTiling(tiling_pattern))
                }
                TilingPaintType::Uncoloured => {
                    return Err(Error::InvalidPdfObject(
                        "uncoloured tiling in scn must have values",
                    ));
                }
            }
        }
        (Some(Pattern::Tiling(pattern)), Some(values)) => match pattern.paint_type.ok_ref()? {
            TilingPaintType::Coloured => {
                return Err(Error::InvalidPdfObject(
                    "coloured tiling in scn can not have values",
                ));
            }
            TilingPaintType::Uncoloured => {
                Color::Pattern(PatternColor::UncoloredTiling { pattern, values })
            }
        },
        (Some(Pattern::Shading(pattern)), None) => Color::Pattern(PatternColor::Shading(pattern)),
        _ => return Err(Error::InvalidPdfObject("scn operands are not correct")),
    };
    Ok(color)
}

pub(crate) trait TryFromOperation: Sized {
    fn try_from_operation(operation: &Operation) -> Result<Self>;
}
