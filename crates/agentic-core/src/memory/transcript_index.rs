use std::path::Path;

use url::Url;

use super::page_index::PageIndex;

const TRANSCRIPT_FRAGMENT: &str = "transcript";
const LOCAL_AUDIO_BASE: &str = "https://local-audio.invalid/";
const FALLBACK_NAME: &str = "audio";
const REMOTE_SCHEMES: [&str; 2] = ["http", "https"];

pub fn transcript_page_url(source: &str) -> String {
    match Url::parse(source) {
        Ok(mut url) if REMOTE_SCHEMES.contains(&url.scheme()) => {
            url.set_fragment(Some(TRANSCRIPT_FRAGMENT));
            url.to_string()
        }
        _ => local_audio_url(source),
    }
}

fn local_audio_url(source: &str) -> String {
    let name = Path::new(source)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(FALLBACK_NAME);
    let mut url = Url::parse(LOCAL_AUDIO_BASE).expect("local audio base is a valid url");
    url.path_segments_mut()
        .expect("local audio base can be a base")
        .push(name);
    url.to_string()
}

pub fn index_transcript(
    index: &PageIndex,
    source: &str,
    title: &str,
    text: &str,
) -> Result<bool, String> {
    index.add_page_text(&transcript_page_url(source), title, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::keyword_hits;

    const LINES: &str = "[00:00-00:30] Welcome to the lecture on photosynthesis in plants.\n[00:30-01:00] Chlorophyll absorbs red and blue light.";

    #[test]
    fn remote_sources_keep_their_url_with_a_transcript_fragment() {
        assert_eq!(
            transcript_page_url("https://example.com/watch?v=1"),
            "https://example.com/watch?v=1#transcript"
        );
    }

    #[test]
    fn local_files_get_a_stable_indexable_url() {
        assert_eq!(
            transcript_page_url("/home/me/My Talk.mp3"),
            "https://local-audio.invalid/My%20Talk.mp3"
        );
    }

    #[test]
    fn indexed_transcripts_are_searchable() {
        let dir = tempfile::tempdir().unwrap();
        let index = PageIndex::in_dir(dir.path());
        let stored = index_transcript(&index, "/a/lecture.mp3", "lecture.mp3", LINES).unwrap();
        assert!(stored);
        let hits = keyword_hits(&index.pages(), "chlorophyll light", 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "lecture.mp3");
    }

    #[test]
    fn too_short_transcripts_are_not_stored() {
        let dir = tempfile::tempdir().unwrap();
        let index = PageIndex::in_dir(dir.path());
        assert!(!index_transcript(&index, "/a/x.mp3", "x", "hi").unwrap());
        assert!(index.pages().is_empty());
    }
}
