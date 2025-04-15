use console_subscriber;
use std::time::Duration;
use tokio::{runtime::Builder, time::sleep};

fn main() {
    console_subscriber::init();
    let rt = Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        loop {
            sleep(Duration::from_secs(1)).await;
            println!(".");
        }
    });
}
