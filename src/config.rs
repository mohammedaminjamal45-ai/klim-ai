use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KlimConfig {
    pub batch_size: usize,
    pub max_wait_ms: u64,
    pub max_queue_size: usize,
    pub gpu_id: i32,
    pub model_path: String,
}

impl Default for KlimConfig {
    fn default() -> Self {
        Self {
            batch_size: 32,
            max_wait_ms: 10,
            max_queue_size: 1000,
            gpu_id: 0,
            model_path: String::from("./models/gpt2"),
        }
    }
}