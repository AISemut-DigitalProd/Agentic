use serde::Serialize;

pub const FEED_COOLDOWN_SECS: u64 = 10;
pub const PLAY_COOLDOWN_SECS: u64 = 30;
pub const PET_COOLDOWN_SECS: u64 = 5;
pub const TRAIN_COOLDOWN_SECS: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Feed,
    Play,
    Pet,
    Train,
    Sleep,
    Wake,
    Daily,
    FocusStart,
    FocusStop,
}

impl Action {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "feed" => Some(Self::Feed),
            "play" => Some(Self::Play),
            "pet" => Some(Self::Pet),
            "train" => Some(Self::Train),
            "sleep" => Some(Self::Sleep),
            "wake" => Some(Self::Wake),
            "daily" => Some(Self::Daily),
            "focus_start" => Some(Self::FocusStart),
            "focus_stop" => Some(Self::FocusStop),
            _ => None,
        }
    }

    pub fn cooldown_secs(self) -> Option<u64> {
        match self {
            Self::Feed => Some(FEED_COOLDOWN_SECS),
            Self::Play => Some(PLAY_COOLDOWN_SECS),
            Self::Pet => Some(PET_COOLDOWN_SECS),
            Self::Train => Some(TRAIN_COOLDOWN_SECS),
            _ => None,
        }
    }

    pub fn allowed_while_sleeping(self) -> bool {
        matches!(
            self,
            Self::Wake | Self::Daily | Self::FocusStart | Self::FocusStop
        )
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ActionOutcome {
    pub ok: bool,
    pub animation: String,
    pub message: String,
    pub leveled_up: bool,
}

impl ActionOutcome {
    pub fn accepted(animation: &str, message: String, leveled_up: bool) -> Self {
        Self {
            ok: true,
            animation: animation.to_string(),
            message,
            leveled_up,
        }
    }

    pub fn rejected(animation: &str, message: String) -> Self {
        Self {
            ok: false,
            animation: animation.to_string(),
            message,
            leveled_up: false,
        }
    }
}
