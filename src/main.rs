cat > src/main.rs << 'EOF'
// src/main.rs
mod batcher;
mod config;

use axum::{
    extract::State,
    routing::post,
    Json,
    Router,
};
use batcher::{KlimBatcher, UserRequest};
use config::KlimConfig;
use serde::Deserialize;
use std::sync::Arc;

#[derive(Deserialize)]
struct IncomingPrompt {
    text: String,
}

#[derive(serde::Serialize)]
struct PromptResponse {
    status: String,
    message: String,
    queued: bool,
    queue_size: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    tracing::info!("⚡ Klim AI Version 1.0 Engine Initializing...");
    
    // Load config
    let config = KlimConfig::default();
    tracing::info!("📋 Config loaded: batch_size={}, max_wait={}ms", config.batch_size, config.max_wait_ms);
    
    // Create the batcher
    let batcher = Arc::new(KlimBatcher::new(config.clone()).await?);
    
    // Spawn optimization loop
    let batcher_clone = Arc::clone(&batcher);
    tokio::spawn(async move {
        batcher_clone.run_optimization_loop().await;
    });
    
    // Build router
    let app = Router::new()
        .route("/prompt", post(handle_incoming_web_prompt))
        .with_state(batcher);
    
    // Start server
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    tracing::info!("📡 LIVE PRODUCTION GATEWAY ACTIVE on http://127.0.0.1:3000");
    tracing::info!("📥 Ready to capture real enterprise traffic streams...\n");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

async fn handle_incoming_web_prompt(
    State(batcher): State<Arc<KlimBatcher>>,
    Json(payload): Json<IncomingPrompt>,
) -> Json<PromptResponse> {
    // Add request to queue
    let request = UserRequest::new(
        String::from("live_web_client"),
        payload.text,
    );
    
    match batcher.add_request(request).await {
        Ok(_) => {
            let queue_size = batcher.get_queue_size().await;
            
            Json(PromptResponse {
                status: String::from("queued"),
                message: String::from("🚀 Request intercepted and queued for optimization"),
                queued: true,
                queue_size,
            })
        }
        Err(e) => {
            Json(PromptResponse {
                status: String::from("error"),
                message: format!("Failed to queue request: {}", e),
                queued: false,
                queue_size: batcher.get_queue_size().await,
            })
        }
    }
}
EOF