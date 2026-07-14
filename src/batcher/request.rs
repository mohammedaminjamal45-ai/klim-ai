use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRequest {
    pub client_id: String,
    pub input_text: String,
    pub timestamp: Instant,
    pub request_id: String,
}

impl UserRequest {
    pub fn new(client_id: String, input_text: String) -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_micros()
            .to_string();
        
        Self {
            client_id,
            input_text,
            timestamp: Instant::now(),
            request_id: id,
        }
    }
}