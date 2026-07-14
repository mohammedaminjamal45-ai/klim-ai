use crate::batcher::{UserRequest, OptimizedResponse};
use crate::config::KlimConfig;
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::time::{Duration, Instant};
use anyhow::Result;

#[derive(Clone)]
pub struct KlimBatcher {
    queue: Arc<Mutex<VecDeque<UserRequest>>>,
    pub config: KlimConfig,
}

impl KlimBatcher {
    pub async fn new(config: KlimConfig) -> Result<Self> {
        Ok(Self {
            queue: Arc::new(Mutex::new(VecDeque::new())),
            config,
        })
    }

    pub async fn add_request(&self, request: UserRequest) -> Result<()> {
        let mut queue = self.queue.lock().await;
        
        if queue.len() >= self.config.max_queue_size {
            tracing::warn!("Queue full! Rejecting request: {}", request.request_id);
            return Err(anyhow::anyhow!("Queue full"));
        }
        
        queue.push_back(request);
        tracing::debug!("📥 Added request. Queue size: {}", queue.len());
        Ok(())
    }

    pub async fn get_queue_size(&self) -> usize {
        self.queue.lock().await.len()
    }

    pub async fn run_optimization_loop(&self) {
        tracing::info!("🔄 Optimization loop running...");

        loop {
            tokio::time::sleep(Duration::from_millis(self.config.max_wait_ms)).await;
            
            let mut queue = self.queue.lock().await;
            if queue.is_empty() {
                continue;
            }

            let batch_size = std::cmp::min(queue.len(), self.config.batch_size);
            let batch: Vec<UserRequest> = queue.drain(0..batch_size).collect();
            drop(queue);

            if !batch.is_empty() {
                let start = Instant::now();
                self.process_batch(batch).await;
                let elapsed = start.elapsed();
                tracing::info!("✅ Batch processed in {:?}", elapsed);
            }
        }
    }

    async fn process_batch(&self, batch: Vec<UserRequest>) {
        tracing::info!("🔥 Processing batch of {} requests", batch.len());

        for request in &batch {
            tracing::debug!("  💬 Request from {}: {}", request.client_id, request.input_text);
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
        
        for (i, request) in batch.iter().enumerate() {
            let response = OptimizedResponse::new(
                request.request_id.clone(),
                format!("[Optimized] {}", request.input_text),
                100,
                batch.len(),
                2.5,
            );
            tracing::info!("📤 Response {}: {} | Speedup: {:.2}x", i + 1, response.output_text, response.speedup_factor);
        }
    }
}