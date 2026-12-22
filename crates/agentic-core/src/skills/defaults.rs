use std::fs;
use std::path::Path;

use super::library::SkillLibrary;
use crate::settings::write_private;

macro_rules! default_skill {
    ($name:literal) => {
        (
            $name,
            include_str!(concat!("../../assets/skills/", $name, ".md")),
        )
    };
}

pub const DEFAULT_SKILLS: &[(&str, &str)] = &[
    default_skill!("slide-deck-design"),
    default_skill!("svg-diagram-drawing"),
    default_skill!("form-automation"),
    default_skill!("web-research-extract"),
    default_skill!("background-web-research"),
    default_skill!("canva-slide-edit"),
    default_skill!("google-slides-edit"),
    default_skill!("artifact-export"),
    default_skill!("screen-awareness-desktop"),
    default_skill!("brush-painting-canvas"),
    default_skill!("vector-illustration"),
    default_skill!("video-editing-browser"),
    default_skill!("motion-animation"),
    default_skill!("canva-mcp-slides"),
    default_skill!("canva-credit-safe-slides"),
    default_skill!("premium-slide-art-direction"),
    default_skill!("mochi-digital-pet"),
    default_skill!("premium-art-direction"),
    default_skill!("ai-mentor-upskill"),
    default_skill!("opuscar-3d-animation"),
    default_skill!("openui-generative-ui"),
    default_skill!("opencli-adapter"),
    default_skill!("paperbanana"),
    default_skill!("sfx-designer"),
    default_skill!("huashu-art-motion"),
    default_skill!("awesome-illustrations"),
    default_skill!("awesome-vector-tools"),
    default_skill!("fibo-structured-image"),
    default_skill!("motion-design"),
    default_skill!("mixel-game-studio"),
    default_skill!("lemo-opuscar"),
    default_skill!("opengame"),
    default_skill!("libreoffice-desktop"),
    default_skill!("file-manager-desktop"),
    default_skill!("download-bills"),
    default_skill!("order-status-check"),
    default_skill!("grades-schedule-fetch"),
];

impl SkillLibrary {
    pub fn ensure_default_skills(&self) -> usize {
        if fs::create_dir_all(self.dir()).is_err() {
            return 0;
        }
        DEFAULT_SKILLS
            .iter()
            .filter(|(name, body)| write_missing(&self.dir().join(format!("{name}.md")), body))
            .count()
    }
}

fn write_missing(path: &Path, body: &str) -> bool {
    !path.exists() && write_private(path, body).is_ok()
}
