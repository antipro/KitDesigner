pub mod about;
pub mod canvas;
pub mod hierarchy;
pub mod inspector;
pub mod palette;
pub mod prefs;
pub mod workbench;
pub mod xml_editor;

pub use workbench::Workbench;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CenterMode {
    Design,
    Split,
    XmlSource,
    Preview,
}

impl CenterMode {
    pub fn index(self) -> usize {
        match self {
            Self::Design => 0,
            Self::Split => 1,
            Self::XmlSource => 2,
            Self::Preview => 3,
        }
    }

    pub fn from_index(ix: usize) -> Self {
        match ix {
            1 => Self::Split,
            2 => Self::XmlSource,
            3 => Self::Preview,
            _ => Self::Design,
        }
    }

    pub fn config_key(self) -> &'static str {
        match self {
            Self::Design => "design",
            Self::Split => "split",
            Self::XmlSource => "xml",
            Self::Preview => "preview",
        }
    }

    pub fn from_config_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "split" => Self::Split,
            "xml" => Self::XmlSource,
            "preview" => Self::Preview,
            _ => Self::Design,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportPreset {
    Responsive,
    Desktop,
    Tablet,
    Mobile,
}

impl ViewportPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Responsive => "Responsive",
            Self::Desktop => "1280×800",
            Self::Tablet => "1024×768",
            Self::Mobile => "390×844",
        }
    }

    pub fn dimensions(self) -> Option<(f32, f32)> {
        match self {
            Self::Responsive => None,
            Self::Desktop => Some((1280., 800.)),
            Self::Tablet => Some((1024., 768.)),
            Self::Mobile => Some((390., 844.)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectorTab {
    Properties,
    Layout,
    Style,
    Docs,
}

impl InspectorTab {
    pub fn index(self) -> usize {
        match self {
            Self::Properties => 0,
            Self::Layout => 1,
            Self::Style => 2,
            Self::Docs => 3,
        }
    }

    pub fn from_index(ix: usize) -> Self {
        match ix {
            1 => Self::Layout,
            2 => Self::Style,
            3 => Self::Docs,
            _ => Self::Properties,
        }
    }
}
