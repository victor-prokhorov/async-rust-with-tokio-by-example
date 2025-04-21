use futures::future::join_all;
use rand::Rng;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let visitor_count = Arc::new(AtomicU64::default());
    let mut handles = Vec::with_capacity(100);
    for i in 0..100 {
        let visitor_count = Arc::clone(&visitor_count);
        handles.push(tokio::spawn(async move {
            let duration = rand::rng().random_range(10..100);
            sleep(Duration::from_millis(duration)).await;
            let prev = visitor_count.fetch_add(1, Ordering::SeqCst);
            println!(
                "Task\t{}\tfinished after {}ms\t(total:\t{})",
                i,
                duration,
                prev + 1
            );
        }));
    }
    join_all(handles).await;
    println!("Total visitors: {}", visitor_count.load(Ordering::SeqCst));
}
