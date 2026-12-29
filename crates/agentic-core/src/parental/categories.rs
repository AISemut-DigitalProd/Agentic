use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Adult,
    Gambling,
    Violence,
    Drugs,
    Dating,
    SocialMedia,
    Games,
}

pub const ALL_CATEGORIES: [Category; 7] = [
    Category::Adult,
    Category::Gambling,
    Category::Violence,
    Category::Drugs,
    Category::Dating,
    Category::SocialMedia,
    Category::Games,
];

const FQDN_DOT: char = '.';
const ADULT_HOSTS: [&str; 4] = ["pornhub.com", "xvideos.com", "xnxx.com", "onlyfans.com"];
const GAMBLING_HOSTS: [&str; 4] = ["bet365.com", "pokerstars.com", "stake.com", "1xbet.com"];
const VIOLENCE_HOSTS: [&str; 2] = ["bestgore.com", "liveleak.com"];
const DRUGS_HOSTS: [&str; 2] = ["silkroad.com", "erowid.org"];
const DATING_HOSTS: [&str; 4] = ["tinder.com", "bumble.com", "badoo.com", "okcupid.com"];
const SOCIAL_HOSTS: [&str; 6] = [
    "facebook.com",
    "instagram.com",
    "tiktok.com",
    "twitter.com",
    "x.com",
    "snapchat.com",
];
const GAMES_HOSTS: [&str; 4] = [
    "roblox.com",
    "twitch.tv",
    "steampowered.com",
    "epicgames.com",
];

const ADULT_WORDS: [&str; 5] = ["porn", "xxx", "nude", "erotic", "bokep"];
const GAMBLING_WORDS: [&str; 5] = [
    "casino",
    "slot gacor",
    "betting",
    "judi online",
    "poker online",
];
const VIOLENCE_WORDS: [&str; 4] = ["gore", "beheading", "torture", "mutilation"];
const DRUGS_WORDS: [&str; 5] = [
    "cocaine",
    "heroin",
    "methamphetamine",
    "buy weed",
    "narkoba",
];
const DATING_WORDS: [&str; 4] = ["hookup", "singles near you", "find a date", "cari jodoh"];
const SOCIAL_WORDS: [&str; 3] = ["follow me on", "add me on snapchat", "viral challenge"];
const GAMES_WORDS: [&str; 3] = ["free robux", "play online games", "game cheats"];

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::Adult => "dewasa",
            Self::Gambling => "judi",
            Self::Violence => "kekerasan",
            Self::Drugs => "narkoba",
            Self::Dating => "kencan",
            Self::SocialMedia => "media sosial",
            Self::Games => "gim",
        }
    }

    pub fn hosts(self) -> &'static [&'static str] {
        match self {
            Self::Adult => &ADULT_HOSTS,
            Self::Gambling => &GAMBLING_HOSTS,
            Self::Violence => &VIOLENCE_HOSTS,
            Self::Drugs => &DRUGS_HOSTS,
            Self::Dating => &DATING_HOSTS,
            Self::SocialMedia => &SOCIAL_HOSTS,
            Self::Games => &GAMES_HOSTS,
        }
    }

    pub fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Adult => &ADULT_WORDS,
            Self::Gambling => &GAMBLING_WORDS,
            Self::Violence => &VIOLENCE_WORDS,
            Self::Drugs => &DRUGS_WORDS,
            Self::Dating => &DATING_WORDS,
            Self::SocialMedia => &SOCIAL_WORDS,
            Self::Games => &GAMES_WORDS,
        }
    }
}

pub fn host_matches(host: &str, pattern: &str) -> bool {
    let pattern = pattern
        .trim()
        .trim_start_matches("www.")
        .to_ascii_lowercase();
    if pattern.is_empty() {
        return false;
    }
    let pattern = pattern.trim_end_matches(FQDN_DOT);
    let host = host.trim_end_matches(FQDN_DOT);
    let host = host.trim_start_matches("www.");
    host == pattern || host.ends_with(&format!(".{pattern}"))
}
