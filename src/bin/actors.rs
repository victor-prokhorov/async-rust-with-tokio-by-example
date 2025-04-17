use std::collections::HashSet;
use tokio::{
    sync::{mpsc, oneshot},
    task::JoinHandle,
};

/// Message types for the actor
#[derive(Debug)]
enum ActorMsg {
    GetId { respond_to: oneshot::Sender<u32> },
    ReserveId { id: u32 },
    Shutdown { confirmation: oneshot::Sender<()> },
}

/// Internal actor struct (not exposed)
struct IdActor {
    next: u32,
    rx: mpsc::Receiver<ActorMsg>,
    reserved: HashSet<u32>,
}

impl IdActor {
    fn new(rx: mpsc::Receiver<ActorMsg>) -> Self {
        println!("new actor");
        Self {
            next: 0,
            rx,
            reserved: HashSet::from([0]),
        }
    }

    async fn run(mut self) {
        println!("running actor");
        while let Some(msg) = self.rx.recv().await {
            println!("received message");
            match msg {
                ActorMsg::GetId { respond_to } => {
                    while self.reserved.contains(&self.next) {
                        self.next += 1;
                    }
                    self.reserved.insert(self.next);
                    // Send authorized id to the handler
                    let _ = respond_to.send(self.next);
                }
                ActorMsg::ReserveId { id } => {
                    self.reserved.insert(id);
                }
                ActorMsg::Shutdown { confirmation } => {
                    let _ = confirmation.send(());
                    break;
                }
            }
        }
        // Clean up task
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        println!("receiver droped and cleanup was successful - terminated");
    }
}

/// Public handle to talk to the actor
struct IdHandle {
    tx: mpsc::Sender<ActorMsg>,
    actor_task_handle: Option<JoinHandle<()>>,
}

impl IdHandle {
    #[must_use]
    fn new() -> Self {
        // Bounded channel for backpressure
        let (tx, rx) = mpsc::channel(16);
        let actor = IdActor::new(rx);
        println!("spawning new task");
        let actor_task_handle = tokio::spawn(actor.run());
        // Holds sender to interact with actor itself
        Self {
            tx,
            actor_task_handle: Some(actor_task_handle),
        }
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

    async fn reserve(&self, id: u32) {
        if self.tx.send(ActorMsg::ReserveId { id }).await.is_err() {
            println!("failed to reserver");
        }
    }

    // Let's consume it as well, so we are sure it's no longer used aftewards
    async fn shutdown(self) {
        // This will break out of the loop and `drop` the transmitter
        let (tx, rx) = tokio::sync::oneshot::channel();
        if self
            .tx
            .send(ActorMsg::Shutdown { confirmation: tx })
            .await
            .is_err()
        {
            println!("failed to send shutdown message");
        }
        let _ = rx.await;
        println!("confirmed cancellation from");
        // Make sure actor is not in a hanging state:
        // we want to see the final termination message before user do anyting else
        if let Some(handle) = self.actor_task_handle {
            // this is the nuclear option, *AS BAD AS IT LOOKS*, just for completeness
            // handle.abort();
            match handle.await {
                Err(err) if err.is_cancelled() => {
                    // in this arm we might not see the termination!
                    println!("actor task was already aborted successfully");
                }
                Ok(()) => {
                    println!("driven to completion");
                }
                Err(err) => {
                    println!("actor task error: {err}");
                }
            }
        }
    }
}

impl Default for IdHandle {
    fn default() -> Self {
        Self::new()
    }
}

#[tokio::main]
async fn main() {
    let handle = IdHandle::new();

    handle.reserve(123).await;

    let id = handle.get_id().await;
    println!("got id: {id}");

    let id2 = handle.get_id().await;
    println!("got id: {id2}");

    handle.shutdown().await;
    println!("ok - expected to be seen *AFTER* termination message");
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

    #[tokio::test]
    async fn reserve_id() {
        // i just want to add some more state to the actor
        // ideally both `get_id` and `reserve` should be faillable thus return `Result`
        let handle = IdHandle::new();

        handle.reserve(1).await;

        assert_eq!(handle.get_id().await, 2);
    }
}
