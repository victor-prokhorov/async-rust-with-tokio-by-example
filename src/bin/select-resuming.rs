use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

async fn action() {
    for i in 0..10 {
        sleep(Duration::from_millis(100)).await;
        tokio::task::yield_now().await;
        println!("action {i}");
    }
    println!("action completed");
}

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(128);
    tokio::spawn(async move {
        for i in 0..100 {
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            tx.send(i).await.unwrap();
        }
    });
    // Note how, instead of calling `action()` in the `select!` macro, it is called outside the loop.
    let operation = action();
    tokio::pin!(operation);
    loop {
        tokio::select! {
            //  Each iteration of the loop uses the same operation instead of issuing a new call to `action()`.
            () = &mut operation => {
                println!("operation driven to completion");
                break;
            },
            Some(v) = rx.recv() => {
                println!("received {v}");
                if v == 100 {
                    println!("breaking on channel value {v}");
                    break;
                }
            }
        }
    }
    println!("ok");
}
