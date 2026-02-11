// machine2-rust/src/main.rs
// INTENTIONAL NONSENSE: No async, panic on error, shared mutable state
use axum::{routing::get, Router};
use std::time::Duration;

static mut CHAOS_COUNTER: i32 = 0; // BUG 5: Global mutable state → race conditions guaranteed

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/chaos", get(chaos_endpoint))
        .route("/panic", get(panic_endpoint));

    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn chaos_endpoint() -> String {
    unsafe {
        CHAOS_COUNTER += 1; // BUG 6: No mutex → data races when load increases
    }
    
    // BUG 7: Sleep without async → blocks entire thread
    std::thread::sleep(Duration::from_secs(2));
    
    format!("{{\"chaos_level\": {}}}", unsafe { CHAOS_COUNTER })
}

async fn panic_endpoint() -> String {
    panic!("🦀 Rust panicked by design 🦀"); // BUG 8: Intentional panic for crash testing
}