use serde_json::{Map, Value, json};

use super::request::FiboRequest;

const REFINE_MODE: &str = "refine";

pub fn build_structured_prompt(request: &FiboRequest) -> Value {
    let prompt = request.prompt.trim();
    if let Some(Value::Object(existing)) = &request.structured_prompt {
        return Value::Object(refined(existing.clone(), request, prompt));
    }
    let mut value = fresh_prompt(prompt, &request.aspect_ratio);
    let Some(map) = value.as_object_mut() else {
        return value;
    };
    if request.mode == REFINE_MODE {
        map.insert("refinement_instruction".into(), prompt.into());
    }
    if let Some(seed) = request.seed {
        map.insert("seed".into(), seed.into());
    }
    value
}

fn refined(mut map: Map<String, Value>, request: &FiboRequest, prompt: &str) -> Map<String, Value> {
    map.insert("refinement_instruction".into(), prompt.into());
    let short_blank = map
        .get("short_description")
        .and_then(Value::as_str)
        .is_none_or(|text| text.trim().is_empty());
    if short_blank {
        map.insert("short_description".into(), prompt.into());
    }
    map.entry("aspect_ratio")
        .or_insert_with(|| request.aspect_ratio.clone().into());
    if let Some(seed) = request.seed {
        map.entry("seed").or_insert(seed.into());
    }
    map
}

fn fresh_prompt(prompt: &str, aspect_ratio: &str) -> Value {
    json!({
        "short_description": prompt,
        "objects": [{
            "description": prompt,
            "location": "center",
            "relative_size": "medium",
            "shape_and_color": "",
            "texture": "",
            "appearance_details": "",
            "relationship": "",
            "orientation": ""
        }],
        "background_setting": "clean studio backdrop with a subtle gradient",
        "lighting": {
            "conditions": "soft diffused studio light",
            "direction": "front-left key light with gentle fill",
            "shadows": "soft, low contrast"
        },
        "aesthetics": {
            "composition": "balanced rule-of-thirds composition",
            "color_scheme": "harmonious palette matching the subject",
            "mood_atmosphere": "clear and inviting",
            "preferences": "minimal clutter"
        },
        "photographic_characteristics": {
            "depth_of_field": "medium",
            "focus": "sharp on the main subject",
            "focal_length": "50mm",
            "camera_angle": "eye level",
            "camera_style": "clean commercial photography"
        },
        "style_medium": "photograph",
        "context": "standalone image for the user's request",
        "artistic_style": "realistic",
        "aspect_ratio": aspect_ratio
    })
}
