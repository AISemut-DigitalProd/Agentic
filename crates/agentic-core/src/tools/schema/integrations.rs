use serde_json::{Value, json};

use super::builder::tool;
use crate::external::{OPENCLI_MAX_TIMEOUT_SECS, OPENCLI_MIN_TIMEOUT_SECS};

pub(super) fn integration_tools() -> Vec<Value> {
    vec![
        tool(
            "opencli",
            "Run an OpenCLI website/app adapter command without a shell (e.g. args [\"hn\", \"top\", \"--limit\", \"10\"]). Read-only subcommands run directly; mutating verbs require explicit approval.",
            json!({
                "args": { "type": "array", "items": { "type": "string" } },
                "timeout_secs": {
                    "type": "integer",
                    "minimum": OPENCLI_MIN_TIMEOUT_SECS,
                    "maximum": OPENCLI_MAX_TIMEOUT_SECS
                }
            }),
            &["args"],
        ),
        tool(
            "paperbanana",
            "Generate publication-quality academic diagrams and plots with the PaperBanana 5-agent workflow (Retriever, Planner, Stylist, Visualizer, Critic). Runs the local dwzhu-pku/PaperBanana runner for PNG candidates in the right-side Output Pane; when the repo is not installed it returns an install hint so the agent can fall back to AISemut's built-in 5-stage vector SVG pipeline via render_html.",
            json!({
                "content": { "type": "string", "description": "Methodology text to turn into a figure" },
                "caption": { "type": "string", "description": "Figure caption / visual intent, e.g. 'Figure 1: Overview of the proposed pipeline'" },
                "name": { "type": "string", "description": "Output card name/slug; reuse it to update the same card in place" },
                "task": { "type": "string", "enum": ["diagram", "plot"], "description": "diagram (default) or plot" },
                "aspect_ratio": { "type": "string", "enum": ["21:9", "16:9", "3:2", "4:3"], "description": "Canvas aspect ratio; 16:9 default" },
                "max_critic_rounds": { "type": "integer", "minimum": 1, "maximum": 3 },
                "num_candidates": { "type": "integer", "minimum": 1, "maximum": 4 },
                "exp_mode": { "type": "string", "enum": ["demo_full", "demo_planner_critic"] },
                "timeout_secs": { "type": "integer", "minimum": 15, "maximum": 600 }
            }),
            &["content", "caption"],
        ),
        tool(
            "fibo",
            "Generate or refine an image with Bria FIBO: builds a validated JSON-native structured prompt (disentangled lighting, objects, aesthetics) and calls Bria/Fal/Replicate when an API key is set. Without a key it returns the schema-only structured prompt ready for ComfyUI.",
            json!({
                "prompt": { "type": "string", "description": "Image prompt or refinement instruction" },
                "mode": { "type": "string", "enum": ["generate", "refine", "inspire"], "description": "generate (default), refine, or inspire" },
                "structured_prompt": { "type": "object", "description": "Existing FIBO JSON schema to refine while preserving its disentangled attributes" },
                "aspect_ratio": { "type": "string", "enum": ["1:1", "16:9", "9:16", "4:3", "3:2", "21:9"], "description": "Canvas aspect ratio; 16:9 default" },
                "seed": { "type": "integer", "minimum": 0, "description": "Optional deterministic seed" },
                "name": { "type": "string", "description": "Output card name/slug; reuse it to update the same card in place" }
            }),
            &["prompt"],
        ),
        tool(
            "vector_tools",
            "Optimize an SVG with the zero-dependency Rust optimizer or report local vector CLI availability (svgo, potrace, inkscape).",
            json!({
                "op": { "type": "string", "enum": ["optimize_svg", "doctor"], "description": "optimize_svg (default when svg is passed) or doctor" },
                "svg": { "type": "string", "description": "Raw SVG markup to optimize" },
                "name": { "type": "string", "description": "Output card name/slug" }
            }),
            &["op"],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opencli_schema_matches_constants() {
        let tools = integration_tools();
        let timeout = tools
            .iter()
            .find(|tool| tool["function"]["name"] == "opencli")
            .map(|tool| tool["function"]["parameters"]["properties"]["timeout_secs"].clone())
            .expect("tool present");
        assert_eq!(timeout["minimum"], OPENCLI_MIN_TIMEOUT_SECS);
        assert_eq!(timeout["maximum"], OPENCLI_MAX_TIMEOUT_SECS);
    }
}
