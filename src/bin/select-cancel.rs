use std::{io, time::Duration};
use tokio::{io::AsyncReadExt, net::TcpListener, sync::oneshot, time::sleep};

#[tokio::main]
async fn main() -> io::Result<()> {
    let (tx, rx) = oneshot::channel();
    tokio::spawn(async move {
        println!("you have 10 seconds");
        sleep(Duration::from_secs(10)).await;
        let _ = tx.send(());
    });
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    tokio::select! {
        _ = async {
            loop {
                let (mut socket, addr) = listener.accept().await?;
                println!("accepted new incoming connection from {addr}");
                tokio::spawn(async move {
                    let mut buf = [0u8; 1024];
                    loop {
                        match socket.read(&mut buf).await {
                            Ok(0) => {
                                println!("connection closed");
                                break;
                            }
                            Ok(n) => println!("received {:?}", String::from_utf8_lossy(&buf[..n])),
                            Err(e) => eprintln!("read error {e:?}"),
                        }
                    }
                });
            }
            #[allow(unreachable_code, reason = "`select!` loop will always terminate via `rx` or error")]
            Ok::<_, io::Error>(())
        } => {}
        _ = rx => {
            println!("terminating accept loop");
        }
    }
    Ok(())
}
