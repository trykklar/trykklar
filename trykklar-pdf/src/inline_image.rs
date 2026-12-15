//! Inline Image
//!
//! As defined in ISO 32000-1:2008 8.9.7 Inline Images

use crate::codec::TryFromObject;
use crate::dict::{DictKey, read_field, read_optional_field};
use crate::error::{ColorSpaceErrorKind, FieldError, FieldExt};
use crate::resources::ContentResources;
use crate::stream::InlineImageStreamFilter;
use crate::{ColorSpace, Error, Field, ImageKind, Pdf, Result};
use lopdf::{Dictionary, Object, ObjectId, Stream};
use std::num::NonZeroU32;

/// Inline Image
///
/// As written in ISO 32000-1:2008 8.9.7 Inline Images the fields in inline image dictionary have
/// the same meaning as for [`crate::ImageXObject`]. Entries other than in Table 93 (see below)
/// should be ignored.
///
/// ISO 32000-1:2008 Table 93 - Entries in an Inline Image Object
#[derive(Debug, Clone)]
pub struct InlineImage {
    width: Field<InlineImageWidth>,
    height: Field<InlineImageHeight>,
    filter: Field<InlineImageStreamFilter>,
    kind: Field<ImageKind>,
    bits_per_component: Field<InlineBitsPerComponent>,
}

impl InlineImage {
    /// Returns the inline image width.
    pub fn width(&self) -> Field<InlineImageWidth> {
        self.width.as_field_ref().copied()
    }

    /// Returns the inline image height.
    pub fn height(&self) -> Field<InlineImageHeight> {
        self.height.as_field_ref().copied()
    }

    /// Returns the inline image stream filter.
    pub fn filter(&self) -> Field<&InlineImageStreamFilter> {
        self.filter.as_field_ref()
    }

    /// Returns the inline image kind: Mask or Sampled that contains the colorspace.
    pub fn kind(&self) -> Field<&ImageKind> {
        self.kind.as_field_ref()
    }

    /// Returns the bits per component.
    pub fn bits_per_component(&self) -> Field<InlineBitsPerComponent> {
        self.bits_per_component.as_field_ref().copied()
    }

    pub(crate) fn resolve(
        stream: &Stream,
        content_resources: &ContentResources,
        pdf: &Pdf,
    ) -> Result<Self> {
        let dict = &stream.dict;
        let width = read_field(pdf, dict);
        let height = read_field(pdf, dict);

        let is_mask = dict
            .get_deref(b"ImageMask", pdf.doc())
            .or_else(|_| dict.get_deref(b"IM", pdf.doc()))
            .and_then(Object::as_bool)
            .unwrap_or(false);
        let bits_per_component = InlineBitsPerComponent::resolve(pdf, dict, is_mask);

        let filter = match read_optional_field::<InlineImageStreamFilter>(pdf, dict) {
            Some(filter) => filter.map_err(Into::into),
            None => Ok(InlineImageStreamFilter(Vec::new())),
        };

        let kind = if is_mask {
            Ok(ImageKind::Mask)
        } else {
            let colorspace = match dict.get(b"ColorSpace").or_else(|_| dict.get(b"CS")) {
                Ok(cs) => ColorSpace::parse_object(cs, content_resources, pdf, 0, true),
                Err(_) => Err(Error::ColorSpace(ColorSpaceErrorKind::Undefined)),
            };
            colorspace
                .map(|cs| ImageKind::Sampled { colorspace: cs })
                .map_err(Into::into)
        };

        Ok(Self {
            width,
            height,
            filter,
            kind,
            bits_per_component,
        })
    }
}

/// Inline Image Width
///
/// ISO 32000-1:2008 Table 89 – Additional Entries Specific to an Image Dictionary
///
/// > (Required) The width of the image, in samples.
///
/// A new struct for the inline width is used (instead of [`crate::xobject::ImageWidth`]), since the
/// abbreviation `W` requires another behaviour when reading.
///
/// ISO 32000-1:2008 Table 93 - Entries in an Inline Image Object
///
/// - Fullname: `Width`
/// - Abbreviation: `W`
#[derive(Debug, Clone, Copy)]
pub struct InlineImageWidth(NonZeroU32);

impl InlineImageWidth {
    /// Returns the inline image width in samples.
    pub fn get(&self) -> NonZeroU32 {
        self.0
    }
}

impl DictKey for InlineImageWidth {
    const KEY: &'static [u8] = b"Width";
    const ABBREVIATION_KEY: Option<&'static [u8]> = Some(b"W");
}

impl TryFromObject<'_> for InlineImageWidth {
    fn try_from_object(_pdf: &'_ Pdf, _id: Option<ObjectId>, obj: &'_ Object) -> Result<Self> {
        let val = obj.as_i64()?;
        let width = u32::try_from(val).map_err(|_| Error::InvalidValue {
            expected: "inline image width must be a positive integer",
            found: val.to_string(),
        })?;
        let w = width.try_into().map_err(|_| Error::InvalidValue {
            expected: "inline image width must be a positive integer > 0",
            found: width.to_string(),
        })?;
        Ok(Self(w))
    }
}

/// Inline Image Height
///
/// ISO 32000-1:2008 Table 89 – Additional Entries Specific to an Image Dictionary
///
/// > (Required) The height of the image, in samples.
///
/// A new struct for the inline height is used (instead of [`crate::xobject::ImageHeight`]), since
/// the abbreviation `H` requires another behaviour when reading.
///
/// ISO 32000-1:2008 Table 93 - Entries in an Inline Image Object
///
/// - Fullname: `Height`
/// - Abbreviation: `H`
#[derive(Debug, Clone, Copy)]
pub struct InlineImageHeight(NonZeroU32);

impl InlineImageHeight {
    /// Returns the inline image height in samples.
    pub fn get(&self) -> NonZeroU32 {
        self.0
    }
}

impl DictKey for InlineImageHeight {
    const KEY: &'static [u8] = b"Height";
    const ABBREVIATION_KEY: Option<&'static [u8]> = Some(b"H");
}

impl TryFromObject<'_> for InlineImageHeight {
    fn try_from_object(_pdf: &'_ Pdf, _id: Option<ObjectId>, obj: &'_ Object) -> Result<Self> {
        let val = obj.as_i64()?;
        let height = u32::try_from(val).map_err(|_| Error::InvalidValue {
            expected: "inline image height must be a positive integer",
            found: val.to_string(),
        })?;
        let h = height.try_into().map_err(|_| Error::InvalidValue {
            expected: "inline image height must be a positive integer > 0",
            found: height.to_string(),
        })?;
        Ok(Self(h))
    }
}

/// Inline Image Bits Per Component
///
/// `BitsPerComponent`, integer type
///
/// ISO 32000-1:2008 Table 89 – Additional Entries Specific to an Image Dictionary
///
/// > (Required except for image masks and images that use the JPXDecode filter) The number of bits
/// > used to represent each colour component. Only a single value shall be specified; the number of
/// > bits shall be the same for all colour components. The value shall be 1, 2, 4, 8, or (in PDF
/// > 1.5) 16. If ImageMask is true, this entry is optional, but if specified, its value shall be 1.
///
/// Since
///
/// > These abbreviations are valid only in inline images; they shall not be used in image XObjects.
/// > JBIG2Decode and JPXDecode are not listed in Table 94 because those filters shall not be used
/// > with inline images.
///
/// the [`crate::xobject::JpxInfo`] is not respected here.
///
/// ISO 32000-1:2008 Table 93 - Entries in an Inline Image Object
///
/// - Fullname: `BitsPerComponent`
/// - Abbreviation: `BPC`
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct InlineBitsPerComponent(u8);

impl InlineBitsPerComponent {
    fn resolve(pdf: &Pdf, dict: &Dictionary, is_mask: bool) -> Field<Self> {
        let bpc_key = b"BitsPerComponent";
        let obj = match dict.get(bpc_key) {
            Ok(obj) => Some(obj),
            Err(_) => dict.get(b"BPC").ok(),
        };

        let bits_per_component = if is_mask {
            if let Some(obj) = obj
                && pdf
                    .doc()
                    .dereference(obj)
                    .map_err(|_| FieldError::Missing(bpc_key))?
                    .1
                    .as_i64()?
                    != 1
            {
                return Err(Into::into(Error::InvalidPdfObject(
                    "inline image mask must have 1 bit per component",
                )));
            }
            1
        } else {
            let obj = obj.ok_or(FieldError::Missing(bpc_key))?;
            let value = pdf
                .doc()
                .dereference(obj)
                .map_err(|_| FieldError::Missing(bpc_key))?
                .1
                .as_i64()?;
            match value {
                1 | 2 | 4 | 8 | 16 => value as u8,
                val => {
                    return Err(Into::into(Error::InvalidValue {
                        expected: "invalid bits per component",
                        found: val.to_string(),
                    }));
                }
            }
        };
        Ok(Self(bits_per_component))
    }
}
