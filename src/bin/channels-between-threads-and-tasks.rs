use std::{thread, time::Duration};

#[derive(Debug)]
struct IoWorkloadOutput(u32);
#[derive(Debug)]
struct CpuWorkloadOutput(u32);

// TODO: maybe extract this into a `lib` i'm writing this again and again
//       probably into a macro with default `Duration`
async fn io_workload(x: u32) -> IoWorkloadOutput {
    tokio::time::sleep(Duration::from_secs(5)).await;
    IoWorkloadOutput(x + 1)
}

fn cpu_workload(x: u32) -> CpuWorkloadOutput {
    std::thread::sleep(Duration::from_secs(1));
    CpuWorkloadOutput(x + 1)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let rt_handle = tokio::runtime::Handle::current();
    // NOTE: i want to observe IO bottleneck here since the duration of IO is greater then CPU
    //       bounded channels will go to sleep with backpressure
    let (tx, mut rx) = tokio::sync::mpsc::channel(4);
    std::thread::spawn(move || {
        let mut thread_local_state = 0;
        loop {
            let cpu_result = cpu_workload(thread_local_state);
            println!(
                "CPU-bound workload completed in a thread with {cpu_result:?} from {:?}",
                thread::current().id()
            );
            thread_local_state = cpu_result.0;
            let tx = tx.clone();
            rt_handle.spawn(async move {
                let io_result = io_workload(cpu_result.0).await;
                println!(
                    "IO-bound workload completed in a task with {io_result:?} from {:?}",
                    thread::current().id()
                );
                tx.send(io_result).await.unwrap();
            });
        }
    });
    while let Some(IoWorkloadOutput(result)) = rx.recv().await {
        println!("GOT = {result}");
    }
}
