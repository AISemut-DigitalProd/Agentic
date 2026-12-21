use serde::{Deserialize, Serialize};

use super::placement::Extent;

const IDLE_EXTENT: Extent = Extent {
    width: 190,
    height: 210,
};
const PANEL_EXTENT: Extent = Extent {
    width: 340,
    height: 560,
};
const BUBBLE_EXTENT: Extent = Extent {
    width: 300,
    height: 280,
};
const MINI_EXTENT: Extent = Extent {
    width: 96,
    height: 104,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SizeMode {
    #[default]
    Idle,
    Panel,
    Bubble,
    Mini,
}

impl SizeMode {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "idle" => Some(Self::Idle),
            "panel" => Some(Self::Panel),
            "bubble" => Some(Self::Bubble),
            "mini" => Some(Self::Mini),
            _ => None,
        }
    }

    pub fn extent(self) -> Extent {
        match self {
            Self::Idle => IDLE_EXTENT,
            Self::Panel => PANEL_EXTENT,
            Self::Bubble => BUBBLE_EXTENT,
            Self::Mini => MINI_EXTENT,
        }
    }
}
