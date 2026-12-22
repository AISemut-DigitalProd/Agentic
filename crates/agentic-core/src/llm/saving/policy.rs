use serde::{Deserialize, Serialize};

use super::kind::TaskKind;

pub const DEFAULT_MIN_FREE_RAM_MB: u64 = 3_000;
pub const DEFAULT_MAX_LIGHT_CHARS: usize = 12_000;
const DEFAULT_MAIN_INPUT_USD_PER_MTOK: f64 = 3.0;
const DEFAULT_MAIN_OUTPUT_USD_PER_MTOK: f64 = 15.0;
const DEFAULT_CHEAP_INPUT_USD_PER_MTOK: f64 = 0.15;
const DEFAULT_CHEAP_OUTPUT_USD_PER_MTOK: f64 = 0.6;
const TOKENS_PER_MTOK: f64 = 1_000_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Price {
    pub input_usd_per_mtok: f64,
    pub output_usd_per_mtok: f64,
}

impl Price {
    pub const FREE: Price = Price {
        input_usd_per_mtok: 0.0,
        output_usd_per_mtok: 0.0,
    };

    pub fn cost_usd(&self, input_tokens: u64, output_tokens: u64) -> f64 {
        (input_tokens as f64 * self.input_usd_per_mtok
            + output_tokens as f64 * self.output_usd_per_mtok)
            / TOKENS_PER_MTOK
    }
}

impl Default for Price {
    fn default() -> Self {
        Self {
            input_usd_per_mtok: DEFAULT_MAIN_INPUT_USD_PER_MTOK,
            output_usd_per_mtok: DEFAULT_MAIN_OUTPUT_USD_PER_MTOK,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavingPolicy {
    pub enabled: bool,
    pub local_model_label: String,
    pub cheap_model_label: String,
    pub min_free_ram_mb: u64,
    pub max_light_chars: usize,
    pub light_kinds: Vec<TaskKind>,
    pub main_price: Price,
    pub cheap_price: Price,
}

impl Default for SavingPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            local_model_label: String::new(),
            cheap_model_label: String::new(),
            min_free_ram_mb: DEFAULT_MIN_FREE_RAM_MB,
            max_light_chars: DEFAULT_MAX_LIGHT_CHARS,
            light_kinds: TaskKind::LIGHT.to_vec(),
            main_price: Price::default(),
            cheap_price: Price {
                input_usd_per_mtok: DEFAULT_CHEAP_INPUT_USD_PER_MTOK,
                output_usd_per_mtok: DEFAULT_CHEAP_OUTPUT_USD_PER_MTOK,
            },
        }
    }
}
