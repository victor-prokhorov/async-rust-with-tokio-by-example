// i want to have an example of data race when we don't use atomics
#![feature(get_mut_unchecked)]
use futures::future::join_all;
use rand::Rng;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn _main() {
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

const N: u64 = 10_000_000;
#[tokio::main]
async fn main() {
    // shared counter without atomic protection
    let counter = Arc::new(0u64);
    let mut handles = Vec::new();
    for _i in 0..N {
        let mut counter = Arc::clone(&counter);
        handles.push(tokio::spawn(async move {
            let duration = rand::rng().random_range(10..100);
            sleep(Duration::from_millis(duration)).await;
            let mut prev = *counter;
            prev += 1;
            unsafe {
                *Arc::get_mut_unchecked(&mut counter) = prev;
            }
            // println!("Task {} thinks count is {}", i, prev - 1);
        }));
    }
    for handle in handles {
        handle.await.unwrap();
    }
    println!("Expected: {N}, Actual: {counter}");
    // resulting in:
    // Expected: 10000000, Actual: 9974582
}
