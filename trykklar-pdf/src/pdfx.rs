//! PDF/X Version and Conformance

use crate::Error;

/// PDF/X Version
///
/// The enum members cover the different ISO 15930 versions.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GtsPdfxVersion {
    /// PDF/X-1:2001
    X1_2001,
    /// PDF/X-3:2002
    X3_2002,
    /// PDF/X-1a:2003
    X1a_2003,
    /// PDF/X-2:2003
    X2_2003,
    /// PDF/X-3:2003
    X3_2003,
    /// PDF/X-4
    X4,
    /// PDF/X-4p
    X4p,
    /// PDF/X-5g
    X5g,
    /// PDF/X-5n
    X5n,
    /// PDF/X-5pg
    X5pg,
}

impl TryFrom<&str> for GtsPdfxVersion {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let val = match value {
            "PDF/X-1:2001" => Self::X1_2001,
            "PDF/X-3:2002" => Self::X3_2002,
            "PDF/X-1a:2003" => Self::X1a_2003,
            "PDF/X-2:2003" => Self::X2_2003,
            "PDF/X-3:2003" => Self::X3_2003,
            "PDF/X-4" => Self::X4,
            "PDF/X-4p" => Self::X4p,
            "PDF/X-5g" => Self::X5g,
            "PDF/X-5n" => Self::X5n,
            "PDF/X-5pg" => Self::X5pg,
            v => {
                return Err(Error::InvalidValue {
                    expected: "GTS_PDFXVersion must be known",
                    found: v.to_string(),
                });
            }
        };
        Ok(val)
    }
}

impl From<GtsPdfxVersion> for &'static str {
    fn from(value: GtsPdfxVersion) -> Self {
        match value {
            GtsPdfxVersion::X1_2001 => "PDF/X-1:2001",
            GtsPdfxVersion::X3_2002 => "PDF/X-3:2002",
            GtsPdfxVersion::X1a_2003 => "PDF/X-1a:2003",
            GtsPdfxVersion::X2_2003 => "PDF/X-2:2003",
            GtsPdfxVersion::X3_2003 => "PDF/X-3:2003",
            GtsPdfxVersion::X4 => "PDF/X-4",
            GtsPdfxVersion::X4p => "PDF/X-4p",
            GtsPdfxVersion::X5g => "PDF/X-5g",
            GtsPdfxVersion::X5n => "PDF/X-5n",
            GtsPdfxVersion::X5pg => "PDF/X-5pg",
        }
    }
}

/// PDF/X Conformance
///
/// The enum members cover ISO 15930-1:2001.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GtsPdfxConformance {
    /// PDF/X-1:2001
    X1_2001,
    /// PDF/X-1a:2001
    X1a_2001,
}

impl TryFrom<&str> for GtsPdfxConformance {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let val = match value {
            "PDF/X-1:2001" => Self::X1_2001,
            "PDF/X-1a:2001" => Self::X1a_2001,
            v => {
                return Err(Error::InvalidValue {
                    expected: "GTS_PDFXConformance must be PDF/X-1:2001 or PDF/X-1a:2001",
                    found: v.to_string(),
                });
            }
        };
        Ok(val)
    }
}

impl From<GtsPdfxConformance> for &'static str {
    fn from(value: GtsPdfxConformance) -> Self {
        match value {
            GtsPdfxConformance::X1_2001 => "PDF/X-1:2001",
            GtsPdfxConformance::X1a_2001 => "PDF/X-1a:2001",
        }
    }
}
