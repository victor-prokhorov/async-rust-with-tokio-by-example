use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use tokio::time::sleep;
use tokio_stream::Stream;

struct Delay {
    when: Instant,
}

impl Future for Delay {
    type Output = String;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if Instant::now() >= self.when {
            println!("delay future ready");
            Poll::Ready("delay future ready".to_string())
        } else {
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

struct Interval {
    messages_to_sent: usize,
    rem: usize,
    delay: Delay,
}

impl Interval {
    fn new() -> Self {
        Self {
            messages_to_sent: 3,
            rem: 0,
            delay: Delay {
                when: Instant::now(),
            },
        }
    }
}

impl Stream for Interval {
    type Item = String;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.rem == self.messages_to_sent {
            return Poll::Ready(None);
        }

        match Pin::new(&mut self.delay).poll(cx) {
            Poll::Ready(message) => {
                assert_eq!(message, "delay future ready");
                let when = self.delay.when + Duration::from_millis(10);
                self.delay = Delay { when };
                let message_number = self.rem;
                self.rem += 1;
                Poll::Ready(Some(format!("{message} {message_number}")))
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

#[tokio::main]
async fn main() {
    use tokio_stream::StreamExt;

    let when = Instant::now() + Duration::from_millis(10);
    let future = Delay { when };
    let out = future.await;
    assert_eq!(out, "delay future ready");
    println!("delay future ok\n");

    let mut interval = Interval::new();
    let mut messages_received = 0;
    while let Some(message) = interval.next().await {
        assert_eq!(message, format!("delay future ready {messages_received}"));
        messages_received += 1;
        sleep(Duration::from_millis(100)).await;
        println!("processed message {messages_received}");
    }
    assert_eq!(messages_received, 3);
    println!("stream ok");
}
