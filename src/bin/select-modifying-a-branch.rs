use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

async fn action(input: Option<i32>) -> Option<String> {
    println!("action before `.await`, input = {input:?}");
    let i = match input {
        Some(input) => input,
        None => return None,
    };
    sleep(Duration::from_secs(1)).await;
    println!("action after `.await`, input = {input:?}");
    Some(i.to_string())
}

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(128);
    let mut done = false;
    let operation = action(None);
    tokio::pin!(operation);
    tokio::spawn(async move {
        let _ = tx.send(1).await;
        let _ = tx.send(3).await;
        let _ = tx.send(2).await;
    });
    loop {
        tokio::select! {
            res = &mut operation, if !done => {
                done = true;
                if let Some(v) = res {
                    println!("GOT = {}", v);
                    return;
                } else {
                    println!("made progress on operation, `done` set to `true`");
                }
            }
            Some(v) = rx.recv() => {
                println!("received {v}");
                if v % 2 == 0 {
                    // `.set` is a method on `Pin`.
                    operation.set(action(Some(v)));
                    done = false;
                }
            }
        }
    }
}
