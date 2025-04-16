use std::time::Duration;

#[tokio::main]
async fn main() {
    let (tx, rx) = tokio::sync::mpsc::channel(128);
    let tx1 = tx.clone();
    let tx2 = tx.clone();
    // drop the original sender
    // otherwise it will prevent `join!` to end
    drop(tx);
    let (final_word, (), ()) = tokio::join!(
        consumer(rx),
        producer(tx1, "orange"),
        producer(tx2, "purple")
    );
    // make sure it's not hanging for ever
    assert_eq!(final_word, "consumed everything");
}

async fn consumer(mut rx: tokio::sync::mpsc::Receiver<String>) -> String {
    while let Some(value) = rx.recv().await {
        println!("consumed {value}");
    }
    "consumed everything".to_string()
}

async fn producer(tx: tokio::sync::mpsc::Sender<String>, label: &str) {
    for i in 0..10 {
        tokio::time::sleep(Duration::from_millis(10)).await;
        let _ = tx.send(format!("{label} produced {i}")).await;
    }
}
