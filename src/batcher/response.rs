use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizedResponse {
    pub request_id: String,
    pub output_text: String,
    pub processing_time_ms: u64,
    pub batch_size: usize,
    pub speedup_factor: f64,
}

impl OptimizedResponse {
    pub fn new(
        request_id: String,
        output_text: String,
        processing_time_ms: u64,
        batch_size: usize,
        speedup_factor: f64,
    ) -> Self {
        Self {
            request_id,
            output_text,
            processing_time_ms,
            batch_size,
            speedup_factor,
        }
    }
}