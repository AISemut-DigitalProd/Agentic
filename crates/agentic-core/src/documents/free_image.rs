use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::StatusCode;
use url::Url;

use super::image_generation::{ImageRequest, ImageResponse};
use super::image_provider::ImageProvider;

const PROMPT_SEGMENT: &str = "prompt";
const DEFAULT_WIDTH: u32 = 1024;
const DEFAULT_HEIGHT: u32 = 768;
const MAX_SIDE: u32 = 2048;
const MIN_SIDE: u32 = 256;
const SIZE_SEPARATOR: char = 'x';
const IMAGE_CONTENT_PREFIX: &str = "image/";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(150);
const RATE_LIMIT_ERROR: &str = "the free image service allows one image every 45 seconds and is busy right now; wait, then call generate_image once more, or draw the picture as a detailed SVG with render_html";
const NOT_AN_IMAGE_ERROR: &str = "the free image service did not return an image";
const MAX_PROMPT_WORDS: usize = 32;
const SENTENCE_END: char = '.';

fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

fn first_words(text: &str, limit: usize) -> String {
    text.split_whitespace()
        .take(limit)
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn concise_prompt(prompt: &str) -> String {
    let mut kept = String::new();
    for sentence in prompt.split_inclusive(SENTENCE_END) {
        let candidate = format!("{kept}{sentence}");
        if word_count(&candidate) > MAX_PROMPT_WORDS {
            break;
        }
        kept = candidate;
    }
    if kept.trim().is_empty() {
        return first_words(prompt, MAX_PROMPT_WORDS);
    }
    kept.trim().to_string()
}

fn clamp_side(side: u32) -> u32 {
    side.clamp(MIN_SIDE, MAX_SIDE)
}

pub fn free_image_dimensions(size: Option<&str>) -> (u32, u32) {
    size.and_then(|text| text.split_once(SIZE_SEPARATOR))
        .and_then(|(width, height)| Some((width.trim().parse().ok()?, height.trim().parse().ok()?)))
        .map(|(width, height)| (clamp_side(width), clamp_side(height)))
        .unwrap_or((DEFAULT_WIDTH, DEFAULT_HEIGHT))
}

pub fn free_image_url(base_url: &str, request: &ImageRequest, seed: u64) -> Result<Url, String> {
    let mut url =
        Url::parse(base_url).map_err(|error| format!("bad image service url: {error}"))?;
    url.path_segments_mut()
        .map_err(|_| "bad image service url".to_string())?
        .pop_if_empty()
        .push(PROMPT_SEGMENT)
        .push(&concise_prompt(&request.prompt));
    let (width, height) = free_image_dimensions(request.size.as_deref());
    url.query_pairs_mut()
        .append_pair("width", &width.to_string())
        .append_pair("height", &height.to_string())
        .append_pair("seed", &seed.to_string())
        .append_pair("nologo", "true");
    Ok(url)
}

fn time_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

pub async fn request_free_image(
    http: &reqwest::Client,
    provider: &ImageProvider,
    request: &ImageRequest,
) -> Result<ImageResponse, String> {
    let url = free_image_url(&provider.base_url, request, time_seed())?;
    let response = http
        .get(url)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|error| format!("image request failed: {}", error.without_url()))?;
    let status = response.status();
    if matches!(
        status,
        StatusCode::PAYMENT_REQUIRED | StatusCode::TOO_MANY_REQUESTS
    ) {
        return Err(RATE_LIMIT_ERROR.to_string());
    }
    if !status.is_success() {
        return Err(format!("free image service returned {status}"));
    }
    let is_image = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with(IMAGE_CONTENT_PREFIX));
    if !is_image {
        return Err(NOT_AN_IMAGE_ERROR.to_string());
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("image download failed: {}", error.without_url()))?;
    Ok(ImageResponse {
        images: vec![bytes.to_vec()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_encodes_the_prompt_and_size() {
        let mut request = ImageRequest::new("kucing oranye / lampu");
        request.size = Some("800x600".into());
        let url = free_image_url("https://image.example", &request, 7).unwrap();
        assert_eq!(url.path(), "/prompt/kucing%20oranye%20%2F%20lampu");
        assert!(url.query().unwrap().contains("width=800&height=600&seed=7"));
        assert!(!url.query().unwrap().contains("enhance"));
    }

    #[test]
    fn long_prompts_keep_whole_leading_sentences_within_the_word_limit() {
        let lead = "An orange cat reading an open book in a plush armchair.";
        let long = format!(
            "{lead} {}",
            "Warm lamp light fills the cozy room. ".repeat(6)
        );
        let concise = concise_prompt(&long);
        assert!(concise.starts_with(lead));
        assert!(word_count(&concise) <= MAX_PROMPT_WORDS);
        assert!(concise.ends_with(SENTENCE_END));
        let run_on = "cat ".repeat(50);
        assert_eq!(word_count(&concise_prompt(&run_on)), MAX_PROMPT_WORDS);
        assert_eq!(concise_prompt("  a red fox  "), "a red fox");
    }

    #[test]
    fn bad_or_missing_size_uses_defaults_and_limits() {
        assert_eq!(free_image_dimensions(None), (DEFAULT_WIDTH, DEFAULT_HEIGHT));
        assert_eq!(
            free_image_dimensions(Some("big")),
            (DEFAULT_WIDTH, DEFAULT_HEIGHT)
        );
        assert_eq!(free_image_dimensions(Some("9000x10")), (MAX_SIDE, MIN_SIDE));
    }
}
