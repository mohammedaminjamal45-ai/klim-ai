mod batcher;
use batcher::{KlimBatcher, UserRequest};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[tokio::main]
async fn main() {
    println!("⚡ Klim AI Production Core Infrastructure Running.");
    println!("📡 Live Network Gateways Active. Awaiting cluster payloads...\n");

    let batcher = Arc::new(KlimBatcher::new());
    let batcher_clone = Arc::clone(&batcher);

    // Launch the core Klim AI hardware optimization thread
    tokio::spawn(async move {
        batcher_clone.run_optimization_loop().await;
    });

    // Simulate real web traffic over time.
    // Instead of launching all requests at once, traffic slams the engine across 3 separate waves.
    for wave in 1..=3 {
        println!("[GATEWAY] 🟢 Traffic Wave #{} hit the server API endpoint.", wave);
        
        for client_num in 1..=15 {
            batcher.add_request(UserRequest {
                client_id: format!("client_id_{}_{}", wave, client_num),
                input_text: String::from("Process an enterprise level prompt through the Klim kernel optimization engine."),
                timestamp: Instant::now(),
            });
        }
        
        // Wait 15 milliseconds between traffic spikes to simulate real internet pacing
        tokio::time::sleep(Duration::from_millis(15)).await;
    }

    // Keep the application running long enough to log all incoming production cycles
    tokio::time::sleep(Duration::from_millis(100)).await;
    println!("🏁 Test Cycle Complete. System remaining in hot-standby state.");
}
