use tokio::sync::{mpsc, oneshot};

/// Message types for the actor
#[derive(Debug)]
enum ActorMsg {
    GetId { respond_to: oneshot::Sender<u32> },
}

/// Internal actor struct (not exposed)
struct IdActor {
    next: u32,
    rx: mpsc::Receiver<ActorMsg>,
}

impl IdActor {
    fn new(rx: mpsc::Receiver<ActorMsg>) -> Self {
        println!("new actor");
        Self { next: 0, rx }
    }

    async fn run(mut self) {
        println!("running actor");
        while let Some(msg) = self.rx.recv().await {
            println!("received message");
            match msg {
                ActorMsg::GetId { respond_to } => {
                    self.next += 1;
                    let _ = respond_to.send(self.next);
                }
            }
        }
        println!("receiver droped - terminating");
    }
}

/// Public handle to talk to the actor
struct IdHandle {
    tx: mpsc::Sender<ActorMsg>,
}

impl IdHandle {
    #[must_use]
    fn new() -> Self {
        // Bounded channel for backpressure
        let (tx, rx) = mpsc::channel(16);
        let actor = IdActor::new(rx);
        println!("spawning new task");
        tokio::spawn(actor.run());
        // Holds sender to interact with actor itself
        Self { tx }
    }

    /// Exposes control to then end user
    async fn get_id(&self) -> u32 {
        let (resp_tx, resp_rx) = oneshot::channel();
        let msg = ActorMsg::GetId {
            respond_to: resp_tx,
        };
        println!("sending message to actor via oneshot channel");
        let _ = self.tx.send(msg).await;
        println!("send message");
        let Ok(id) = resp_rx.await else {
            println!("failed to get an id");
            return 0;
        };
        println!("response received: {id}");
        id
    }
}

impl Default for IdHandle {
    fn default() -> Self {
        Self::new()
    }
}

#[tokio::main]
async fn main() {
    {
        let handle = IdHandle::new();

        let id = handle.get_id().await;
        println!("got id: {id}");

        let id2 = handle.get_id().await;
        println!("got id: {id2}");
    }
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    println!("ok");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn increment_id() {
        let handle = IdHandle::new();

        assert_eq!(handle.get_id().await, 1);
        assert_eq!(handle.get_id().await, 2);
        assert_eq!(handle.get_id().await, 3);
    }
}
