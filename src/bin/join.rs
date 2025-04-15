use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn double(n: u64, start: Instant) -> u64 {
    println!("n = {n}, elapsed = {:?}", start.elapsed());
    sleep(Duration::from_millis(600 - 100 * n)).await;
    let doubled = n * 2;
    println!("doubled = {doubled}, elapsed = {:?}", start.elapsed());
    doubled
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let start = Instant::now();
    println!("start = {:?}", start.elapsed());
    // `Instant` is `Copy`
    let (a, b, c) = tokio::join!(double(1, start), double(2, start), double(3, start));
    println!("joined with `tokio` macro = {:?}", start.elapsed());
    assert_eq!(a, 2);
    assert_eq!(b, 4);
    assert_eq!(c, 6);
    let futures = vec![double(4, start), double(5, start)];
    let result = futures::future::join_all(futures).await;
    println!("joined with futures `join_all` = {:?}", start.elapsed());
    assert_eq!(result, vec![8, 10]);
}
