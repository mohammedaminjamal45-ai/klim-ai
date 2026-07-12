mod batcher;
use batcher::{KlimEngine, TokenPayload};
use std::sync::Arc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    println!("⚡ Klim AI Systems Architecture Engine Online.");
    
    let engine = Arc::new(KlimEngine::new());
    let engine_clone = Arc::clone(&engine);

    tokio::spawn(async move {
        engine_clone.run_kernel_orchestration().await;
    });

    println!("📥 Injecting 500 asynchronous deep-learning token segments...");

    for stream_idx in 1..=500 {
        engine.enqueue_tokens(TokenPayload {
            stream_id: stream_idx,
            // Fixed line: Generates an array of real numerical tokens representing words
            tokens: vec![101, 2054, 2003, 1037, 3452, 102], 
        });
    }

    tokio::time::sleep(Duration::from_millis(50)).await;
    println!("🏁 Engine loop finalized securely. Systems in hot standby.");
}
