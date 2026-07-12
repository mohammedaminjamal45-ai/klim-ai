mod batcher;
use axum::{routing::post, Json, Router, Extension};
use batcher::{KlimBatcher, UserRequest};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Instant;

// This is the incoming data format our web server expects from the internet
#[derive(Deserialize)]
struct IncomingPrompt {
    text: String,
}

#[tokio::main]
async fn main() {
    println!("⚡ Klim AI Version 1.0 Engine Initializing...");
    
    // 1. Create our core optimization traffic cop
    let batcher = Arc::new(KlimBatcher::new());
    let batcher_clone = Arc::clone(&batcher);

    // 2. Fire up the background optimization loop thread
    tokio::spawn(async move {
        batcher_clone.run_optimization_loop().await;
    });

    // 3. Build our live web routing engine mapping to /prompt
    let app = Router::new()
        .route("/prompt", post(handle_incoming_web_prompt))
        .layer(Extension(batcher));

    // 4. Open up a live internet socket gateway on Port 3000
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("📡 LIVE PRODUCTION GATEWAY ACTIVE on http://127.0.0");
    println!("📥 Ready to capture real enterprise traffic streams...\n");

    // Start serving live web traffic continuously
    axum::serve(listener, app).await.unwrap();
}

// This handles actual web requests sent by users or external apps
async fn handle_incoming_web_prompt(
    Extension(batcher): Extension<Arc<KlimBatcher>>,
    Json(payload): Json<IncomingPrompt>,
) -> &'static str {
    // Intercept the real web text and safely slide it into the batcher queue
    batcher.add_request(UserRequest {
        client_id: String::from("live_web_client"),
        input_text: payload.text,
        timestamp: Instant::now(),
    });

    "🚀 [Klim AI] Payload intercepted, packed into the buffer queue, and optimized."
}
