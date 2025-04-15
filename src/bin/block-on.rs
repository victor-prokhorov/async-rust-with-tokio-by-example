#![allow(clippy::similar_names)]

use std::thread;
use std::time::Duration;
use tokio::{runtime::Builder, time::sleep};

fn main() {
    let id = thread::current().id();
    println!("main thread {id:?}");
    console_subscriber::init();
    // expected to use single current thread for runtime
    let rt = Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(run());
}

async fn run() {
    let id = thread::current().id();
    println!("`run` thread {id:?}");
    let ping_handle = tokio::spawn(async {
        loop {
            sleep(Duration::from_secs(1)).await;
            println!("ping {:?}", thread::current().id());
        }
    });
    let pong_handle = tokio::spawn(async {
        loop {
            sleep(Duration::from_secs(1)).await;
            println!("pong {:?}", thread::current().id());
        }
    });
    (_, _) = (ping_handle.await, pong_handle.await);
}
