use std::time::Duration;

// it's simpler to do this example when we only have single thread for concurency
#[tokio::main(flavor = "current_thread")]
async fn main() {
    // let's check the main thread id
    log_thread("main");
    let red = tokio::spawn(async {
        for i in 0..10 {
            // note that this comes `tokio` we suspend the task
            tokio::time::sleep(Duration::from_secs(1)).await;
            log_thread("red task");
            println!("red task finished {i}");
            // running on the main thread *only because* we're using `current_thread` runtime flavor
        }
    });
    // *DON'T* do this, none of the concurrent tasks will be able to progress anymore!
    // std::thread::sleep(Duration::from_secs(10));
    println!("red scheduled");
    let cpu_bound_task = tokio::task::spawn_blocking(|| {
        // expected to use a system thread which will be used from existing pool
        // or spawned on the fly because by default it timeour after 10 seconds
        // https://docs.rs/tokio/latest/tokio/runtime/struct.Builder.html#method.thread_keep_alive
        log_thread("CPU");
        // thus we *CAN* sleep the thread now!
        std::thread::sleep(Duration::from_secs(5));
        println!(
            "CPU heavy task finished, and if everything went right it did *NOT BLOCKED* other async tasks"
        );
    });
    let blue = tokio::spawn(async {
        for i in 0..10 {
            // note that this comes `tokio` we suspend the task
            tokio::time::sleep(Duration::from_secs(1)).await;
            log_thread("blue task");
            println!("blue task finished {i}");
            // running on the main thread *only because* we're using `current_thread` runtime flavor
        }
    });
    println!("blue scheduled");
    println!("will start to drive future completion");
    let _ = cpu_bound_task.await;
    let _ = blue.await;
    let _ = red.await;
}

fn log_thread(msg: &str) {
    println!("thread {:?} - {msg}", std::thread::current().id());
}
