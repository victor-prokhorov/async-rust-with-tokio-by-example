use tokio::sync::oneshot;
use tokio::time::{self, Duration, sleep};

async fn compute() -> u64 {
    println!("Starting compute.");
    sleep(Duration::from_secs(2)).await;
    0
}

#[tokio::main]
async fn main() {
    let (mut tx, rx) = oneshot::channel();
    tokio::spawn(async move {
        tokio::select! {
            () = tx.closed() => println!("The receiver dropped, no need to do any further work."),
            value = compute() => {
                println!("Computed {value}.");
                _ = tx.send(value);
            }
        }
    });
    let result = time::timeout(Duration::from_secs(1), rx).await;
    match result {
        Ok(Ok(value)) => println!("Received {value}."),
        Ok(Err(_)) => println!("Receiver dropped before value could be sent."),
        Err(_) => println!("Timeout reached before receiving the value."),
    }
}
