//! Error and Result types
use crate::page::PdfPageId;
use lopdf::ObjectId;
use lopdf::content::Operation;
use std::fs::File;
use std::io::{BufWriter, IntoInnerError};
use std::num::TryFromIntError;
use std::ops::Deref;
use std::sync::Arc;
use time::OffsetDateTime;

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(Arc::new(e))
    }
}

impl From<IntoInnerError<BufWriter<File>>> for Error {
    fn from(e: IntoInnerError<BufWriter<File>>) -> Self {
        Error::Io(Arc::new(e.into_error()))
    }
}

/// Error
#[derive(thiserror::Error, Debug, Clone)]
pub enum Error {
    /// PDF Parse Error
    #[error("PDF parse error: {0}")]
    Parse(#[source] Arc<lopdf::Error>),
    /// IO Error
    #[error("IO error: {0}")]
    Io(#[source] Arc<std::io::Error>),
    /// Marks wrong object type parsing.
    #[error("wrong type: expected {expected:?}")]
    WrongObjectType {
        /// Expected object type.
        expected: ObjectTypeKind,
        /// Found object type.
        found: ObjectTypeKind,
    },
    /// Value is not finite.
    #[error("non finite value")]
    NonFinite,
    /// PDF Page Error.
    #[error(transparent)]
    Page(#[from] PageError),
    /// Page wide `/UserUnit` is not finite and not positive.
    #[error("invalid user unit {value}, should be finite and positive")]
    InvalidUserUnit {
        /// Parsed user unit value.
        value: f64,
    },
    /// Limit hitted.
    #[error(transparent)]
    Limit(#[from] LimitError),
    /// PDF object is invalid.
    #[error("invalid PDF object: {0}")]
    InvalidPdfObject(&'static str),
    /// PDF catalog could not be found.
    #[error("pdf catalog not found")]
    CatalogNotFound,
    /// PDF oc properties could not be found.
    #[error("pdf oc properties not found")]
    OcPropertiesNotFound,
    /// Operation Error
    #[error(transparent)]
    Operation(#[from] OperationError),
    /// Invalid text rendering mode.
    #[error("invalid text rendering mode {value}")]
    InvalidTextRenderingMode {
        /// Parsed text rendering mode value.
        value: i64,
    },
    /// Colorspace Error.
    #[error(transparent)]
    ColorSpace(#[from] ColorSpaceErrorKind),
    /// Specified resource could not be found.
    #[error("{kind:?} resource /{} not found", String::from_utf8_lossy(.key))]
    ResourceNotFound {
        /// Resource type.
        kind: ResourceKind,
        /// Key
        key: Vec<u8>,
    },
    /// Unbalanced content stack.
    #[error("unbalanced {0}")]
    UnbalancedStack(#[from] StackKind),
    /// Object cound not be found in PDF.
    #[error("object {} {} R not found", .0.0, .0.1)]
    ObjectNotFound(ObjectId),
    /// Required dictionary field not found.
    #[error("required key /{} missing", String::from_utf8_lossy(.0))]
    MissingField(&'static [u8]),
    /// Invalid stream filter.
    #[error("invalid filter {}", String::from_utf8_lossy(.0))]
    InvalidFilter(Vec<u8>),
    /// Explicit unsupported spec.
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
    /// Date Error.
    #[error(transparent)]
    Date(#[from] DateErrorKind),
    /// Int parsing error
    #[error("int parsing error")]
    IntParsing(#[from] TryFromIntError),
    /// Multiple transformations on same object
    #[error("multiple transformations on same object")]
    MultipleTransformationsOnObject(ObjectId),
    /// Invalid GTS PDF/X Version
    #[error("invalid gts pdf/x version")]
    InvalidGtsPdfxVersion(String),
    /// Invalid GTS PDF/X Conformance
    #[error("invalid gts pdf/x conformance")]
    InvalidGtsPdfxConformance(String),
}

/// Operation Error
#[derive(Debug, Clone, thiserror::Error)]
#[error("operation error with kind: {kind}")]
pub struct OperationError {
    /// Raw operation
    pub operation: Operation,
    /// Operation Error Kind
    pub kind: OperationErrorKind,
}

/// Operation Error Kind
#[derive(Debug, Clone, Copy, thiserror::Error)]
pub enum OperationErrorKind {
    /// Invalid Operator
    #[error("invalid operator")]
    InvalidOperator,
    /// Invalid Operands
    #[error("invalid operands: expected size of {expected_size}")]
    InvalidOperands {
        /// Expected operands size
        expected_size: usize,
    },
}

/// Date Error Kind
#[derive(Debug, Clone, thiserror::Error)]
pub enum DateErrorKind {
    /// Date parsing error
    #[error("date parsing error")]
    Parsing(String),
    /// Date formatting error
    #[error("date formatting error")]
    Format(OffsetDateTime),
}

/// Limit Error
#[derive(Debug, Clone, Copy, thiserror::Error)]
pub enum LimitError {
    /// Inheritance parent depth exceeded.
    #[error("inheritance parent depth exceeded: depth {0}")]
    ParentDepth(usize),
    /// Reference depth exceeded.
    #[error("reference depth exceeded: depth {0}")]
    ReferenceDepth(usize),
    /// Content walker depth exceeded.
    #[error("content walker depth exceeded: depth {0}")]
    ContentWalkerDepth(usize),
    /// OC config order depth exceeded.
    #[error("OC config order depth exceeded: depth {0}")]
    OcConfigOrderDepth(usize),
}

/// Content Stack Kind
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StackKind {
    /// Graphics state.
    #[error("graphics state")]
    GraphicsState,
    /// OC stack
    #[error("optional content")]
    OptionalContent,
    /// Compatibility section
    #[error("compatibility section")]
    CompatibilitySection,
}

/// ColorSpace Error Kind
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ColorSpaceErrorKind {
    /// Undefined.
    #[error("undefined colorspace")]
    Undefined,
    /// Invalid.
    #[error("invalid colorspace")]
    Invalid,
    /// Invalid color space within a nested pattern.
    #[error("invalid colorspace within nested patterns")]
    NestedPattern,
    /// Invalid ICC colorspace.
    #[error("invalid icc colorspace")]
    Icc,
}

/// PDF page could not be found.
#[derive(Debug, Clone, Copy, thiserror::Error)]
pub enum PageError {
    /// PDF page could not be found by index.
    #[error("Page not found by index: {0}. Index starts with 0.")]
    NotFoundByIndex(u32),
    /// PDF page could not be found by Id.
    #[error("Page not found by id.")]
    NotFoundById(PdfPageId),
}

/// Object type Kind
#[derive(thiserror::Error, Debug, Clone, Copy)]
pub enum ObjectTypeKind {
    /// Array
    #[error("Array")]
    Array,
    /// Unknown
    #[error("unknown: {0:?}")]
    Unknown(&'static str),
}

impl From<&'static str> for ObjectTypeKind {
    fn from(value: &'static str) -> Self {
        match value {
            "Array" => Self::Array,
            unknown => Self::Unknown(unknown),
        }
    }
}

impl From<lopdf::Error> for Error {
    fn from(value: lopdf::Error) -> Self {
        match value {
            // See lopdf DEREF_LIMIT
            lopdf::Error::ReferenceLimit => Self::Limit(LimitError::ReferenceDepth(128)),
            lopdf::Error::ObjectType { expected, found } => Self::WrongObjectType {
                expected: expected.into(),
                found: found.into(),
            },
            lopdf::Error::ObjectNotFound(object_id) => Self::ObjectNotFound(object_id),
            other => Self::Parse(Arc::new(other)),
        }
    }
}

/// Resource Kind
#[derive(Debug, Clone, Copy, Hash)]
pub enum ResourceKind {
    /// Font
    Font,
    /// XObject: Image or Form
    XObject,
    /// Pattern
    Pattern,
    /// ExtGState
    ExtGState,
    /// ColorSpace
    ColorSpace,
    /// Shading
    Shading,
    /// Optional content
    Oc,
}

/// Field Error
#[derive(Debug, Clone, thiserror::Error)]
pub enum FieldError {
    /// Field is missing.
    #[error("field missing")]
    Missing(&'static [u8]),
    /// Field value is invalid.
    #[error(transparent)]
    Invalid(#[from] Error),
}

impl From<lopdf::Error> for FieldError {
    fn from(value: lopdf::Error) -> Self {
        Self::Invalid(value.into())
    }
}

/// Field Result
///
/// It abstracts the error into a Missing and an Invalid field.
pub type Field<T> = std::result::Result<T, FieldError>;
/// Optional Field Result
pub type OptionalField<T> = Option<std::result::Result<T, Error>>;

/// Result
pub type Result<T> = std::result::Result<T, Error>;

/// Result extension
pub trait ResultExt<T> {
    /// Maps as ref and error clone.
    fn ok_ref(&self) -> Result<&T>;
}

impl<T> ResultExt<T> for Result<T> {
    fn ok_ref(&self) -> Result<&T> {
        self.as_ref().map_err(Clone::clone)
    }
}

impl From<FieldError> for Error {
    fn from(e: FieldError) -> Self {
        match e {
            FieldError::Missing(key) => Error::MissingField(key),
            FieldError::Invalid(err) => err,
        }
    }
}

impl<T> ResultExt<T> for Field<T> {
    fn ok_ref(&self) -> Result<&T> {
        self.as_ref().map_err(|e| e.clone().into())
    }
}

pub(crate) trait ResultExtDeref<T: Deref> {
    fn ok_deref(&self) -> Result<&T::Target>;
}

impl<T: Deref> ResultExtDeref<T> for Result<T> {
    fn ok_deref(&self) -> Result<&T::Target> {
        self.as_deref().map_err(Clone::clone)
    }
}

pub(crate) trait FieldExt<T> {
    fn as_field_ref(&self) -> Field<&T>;
    fn as_result(&self) -> Result<T>;
}

impl<T: Clone> FieldExt<T> for Field<T> {
    fn as_field_ref(&self) -> Field<&T> {
        self.as_ref().map_err(Clone::clone)
    }
    fn as_result(&self) -> Result<T> {
        self.clone().map_err(Into::into)
    }
}

pub(crate) trait FieldExtDeref<T: Deref> {
    fn as_field_deref(&self) -> Field<&T::Target>;
}

impl<T: Deref> FieldExtDeref<T> for Field<T> {
    fn as_field_deref(&self) -> Field<&T::Target> {
        self.as_deref().map_err(Clone::clone)
    }
}

pub(crate) trait OptionalFieldExt<T> {
    fn as_field_ref(&self) -> OptionalField<&T>;
}

impl<T> OptionalFieldExt<T> for OptionalField<T> {
    fn as_field_ref(&self) -> OptionalField<&T> {
        self.as_ref().map(|r| r.as_ref().map_err(Clone::clone))
    }
}
