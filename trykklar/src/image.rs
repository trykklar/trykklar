//! Preflight View of an Image.

use crate::{Error, Result};
use lopdf::content::Operation;
use pdf::inline_image::InlineImage;
use pdf::page::PdfPageId;
use pdf::{
    BBox, ContentWalkerStep, ImageXObject, Inch, Length, Operator, PhysicalUnit, Rect, UserSpace,
    UserUnit, XObject,
};
use std::sync::Arc;

/// The kind of painted image: Image XObject or Inline Image.
#[derive(Debug, Clone)]
pub enum PaintedImageKind {
    /// Image XObject
    XObject(Arc<ImageXObject>),
    /// Inline Image
    Inline {
        /// Raw operator that defined BI, ID and EI
        raw_operator: Arc<Operation>,
        /// Inlne Image Object
        image: Arc<InlineImage>,
    },
}

/// An image painted within a content stream.
#[derive(Debug, Clone)]
pub struct PaintedImage {
    page_id: PdfPageId,
    kind: PaintedImageKind,
    bbox: BBox<UserSpace>,
    user_unit: UserUnit,
    dpi: Dpi,
}

impl PaintedImage {
    pub(crate) fn try_from_step(step: &ContentWalkerStep<'_>) -> Result<Self> {
        let page_id = step.page_id();
        let ctm = step.graphics_state().ctm.as_ref()?;
        let bbox = step.painted_bbox()?;

        let user_unit = step.user_unit()?;

        let kind = match step.operator() {
            Operator::PaintXObject(Ok(XObject::Image(image))) => {
                PaintedImageKind::XObject(image.clone())
            }
            Operator::PaintInlineImage(Ok(inline_image)) => PaintedImageKind::Inline {
                raw_operator: step.raw_operation().clone(),
                image: Arc::new(inline_image.clone()),
            },
            _ => return Err(Error::ImageNotProvided),
        };
        let width: Length<Inch> = Length::try_from(ctm.a.hypot(ctm.b))?.to_physical(user_unit);
        let height: Length<Inch> = Length::try_from(ctm.c.hypot(ctm.d))?.to_physical(user_unit);

        let (samples_width, samples_height) = match &kind {
            PaintedImageKind::XObject(xobject) => {
                (xobject.width()?.get().get(), xobject.height()?.get().get())
            }
            PaintedImageKind::Inline { image, .. } => {
                (image.width()?.get().get(), image.height()?.get().get())
            }
        };

        let x = samples_width as f64 / width.get();
        let y = samples_height as f64 / height.get();

        if !x.is_finite() || !y.is_finite() {
            return Err(Error::NonFinite);
        }
        let dpi = Dpi { x, y };

        Ok(Self {
            page_id,
            kind,
            bbox,
            user_unit,
            dpi,
        })
    }

    /// Returns the corresponding page id.
    pub fn page_id(&self) -> PdfPageId {
        self.page_id
    }

    /// Returns the bbox.
    pub fn bbox<U: PhysicalUnit>(&self) -> Option<Rect<U>> {
        self.bbox.into_rect().map(|r| r.to_physical(self.user_unit))
    }

    /// Returns the dots per inch of the painted image.
    pub fn dpi(&self) -> Dpi {
        self.dpi
    }

    /// Returns the image kind: XObject or Inline
    pub fn kind(&self) -> &PaintedImageKind {
        &self.kind
    }
}

/// Dots per inch.
#[derive(Debug, Clone, Copy)]
pub struct Dpi {
    x: f64,
    y: f64,
}

impl Dpi {
    /// Creates a new Dpi.
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// X-axis dots per inch.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Y-axis dots per inch.
    pub fn y(&self) -> f64 {
        self.y
    }
}
