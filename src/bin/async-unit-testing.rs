use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    loop {
        let Ok((mut socket, _)) = listener.accept().await else {
            eprintln!("Failed to accept client");
            continue;
        };

        tokio::spawn(async move {
            let (reader, writer) = socket.split();
            if let Err(e) = handle_connection(reader, writer).await {
                eprintln!("Failed to handle connection: {e}");
            }
        });
    }
}

async fn handle_connection<Reader, Writer>(
    reader: Reader,
    mut writer: Writer,
) -> std::io::Result<()>
where
    Reader: AsyncRead + Unpin,
    Writer: AsyncWrite + Unpin,
{
    let mut line = String::new();
    let mut reader = BufReader::new(reader);

    loop {
        if let Ok(bytes_read) = reader.read_line(&mut line).await {
            if bytes_read == 0 {
                break Ok(());
            }
            writer.write_all(b"Thanks for your message.\r\n").await?;
        }
        line.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::time::{interval, timeout};
    use tokio_test::io;

    #[tokio::test]
    async fn paused_time() {
        tokio::time::pause();
        let start = std::time::Instant::now();
        tokio::time::sleep(Duration::from_secs(500)).await;
        println!("{:?}ms", start.elapsed().as_millis());
    }

    #[tokio::test(start_paused = true)]
    async fn paused_time_start_paused() {
        let start = std::time::Instant::now();
        tokio::time::sleep(Duration::from_millis(500)).await;
        println!("{:?}ms", start.elapsed().as_millis());
    }

    #[tokio::test(start_paused = true)]
    async fn interval_with_paused_time() {
        let mut interval = interval(Duration::from_millis(300));
        let _ = timeout(Duration::from_secs(1), async move {
            loop {
                interval.tick().await;
                println!("Tick!");
            }
        })
        .await;
    }

    #[tokio::test]
    async fn client_handler_replies_politely() {
        let reader = io::Builder::new()
            .read(b"Hi there\r\n")
            .read(b"How are you doing?\r\n")
            .build();

        let writer = io::Builder::new()
            .write(b"Thanks for your message.\r\n")
            .write(b"Thanks for your message.\r\n")
            .build();

        handle_connection(reader, writer)
            .await
            .expect("Handler should complete successfully");
    }
}
