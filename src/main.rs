#[path = "bin/spawn_blocking.rs"]
mod spawn_blocking;

#[tokio::main]
async fn main() {
    spawn_blocking::run().await;
}
