use tokio::time::{Duration, sleep};

async fn run_serially<FutOutput, FutBuilder, Fut>(futures: Vec<FutBuilder>)
where
    FutBuilder: FnOnce() -> Fut,
    Fut: std::future::Future<Output = FutOutput>,
{
    for fut in futures {
        fut().await;
    }
}

async fn run_within_tasks<FutOutput, FutBuilder, Fut>(futures: Vec<FutBuilder>)
where
    FutBuilder: FnOnce() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = FutOutput> + Send + 'static,
    FutOutput: Send + 'static,
{
    let handles = futures
        .into_iter()
        .map(|fut| {
            println!("spawning new task, it will be scheduled right now");
            // *DO NOT AWAIT* in the loop
            // this would suspend spawning next task
            let future = fut();
            tokio::spawn(future)
        })
        .collect::<Vec<_>>();
    println!("build handles");
    for handle in handles {
        println!("starting to drive task toward completion with `.await`");
        let _ = handle.await;
    }
}

#[tokio::main]
async fn main() {
    println!("start");
    let ops = (0..5)
        .map(|i| {
            println!("building future {i}");
            async move || {
                println!("async closure {i} invoked");
                sleep(Duration::from_millis(match i {
                    0 => 5000, // should be the longest
                    _ => 100,
                }))
                .await;
                println!("finished task {i}");
            }
        })
        .collect::<Vec<_>>();
    // task 0 is the longest
    // sequential: task 0 finishes first
    run_serially(ops.clone()).await;
    println!("finish serial");
    // concurrent: task 0 finishes last
    run_within_tasks(ops).await;
    println!("finish within tasks");
}
