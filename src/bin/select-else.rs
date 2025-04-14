use std::io;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> io::Result<()> {
    let mut execution_flow = Vec::with_capacity(3);
    let (tx1, mut rx1) = mpsc::channel::<i32>(8);
    let (tx2, mut rx2) = mpsc::channel::<i32>(8);
    tx1.send(1).await.unwrap();
    execution_flow.push("send 1");
    tx2.send(2).await.unwrap();
    execution_flow.push("send 2");
    drop(tx1);
    drop(tx2);
    loop {
        tokio::select! {
            Some(_) = rx1.recv() => execution_flow.push("recv 1"),
            Some(_) = rx2.recv() => execution_flow.push("recv 2"),
            else => {
                execution_flow.push("both channels closed");
                break;
            }
        }
    }
    // send order guaranteed due to `.await`
    assert_eq!(execution_flow[0], "send 1");
    assert_eq!(execution_flow[1], "send 2");
    // receive order is non deterministic due to `select!` fairness
    assert!(execution_flow[2] == "recv 1" || execution_flow[2] == "recv 2");
    assert!(execution_flow[3] == "recv 1" || execution_flow[3] == "recv 2");
    // try with `tokio::sync::Barrier`
    assert_eq!(execution_flow[4], "both channels closed");
    println!("ok");
    Ok(())
}
