use tracing_subscriber::fmt::format::FmtSpan;

#[tokio::main]
async fn main() {
    // Start configuring a `fmt` subscriber
    let subscriber = tracing_subscriber::fmt()
        // Use a more compact, abbreviated log format
        .compact()
        // Display source code file paths
        .with_file(true)
        // Display source code line numbers
        .with_line_number(true)
        // Display the thread ID an event was recorded on
        .with_thread_ids(true)
        // Don't display the event's target (module path)
        .with_target(false)
        // NOTE: aie aie aie, only if i knew this one when i started this repo
        //       it would save me quit a few manual logs
        //       from the start i should have created a wrapper for tokio rt + subsriber
        //       example of output:
        //       `2025-04-17T11:08:08.194595Z  INFO ThreadId(01) enter_another_fn: src/bin/tracing-subscriber.rs:32: close time.busy=471µs time.idle=2.00s`
        .with_span_events(FmtSpan::FULL) // alows to see number of polls!
        // .with_span_events(FmtSpan::ENTER | FmtSpan::CLOSE) // probably enough for most cases
        // Build the subscriber
        .finish();

    // Set the subscriber as the default
    tracing::subscriber::set_global_default(subscriber).unwrap();

    // Log some events
    tracing::info!("Starting up");
    tracing::warn!("Are you sure this is a good idea?");
    tracing::error!("This is an error!");

    enter_another_fn().await;
}

#[tracing::instrument]
async fn enter_another_fn() {
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    tracing::info!("my custom message");
    let handle = tokio::spawn(instrumented_task());
    tracing::info!("after spawning");
    let _ = handle.await;
    tracing::warn!("after await");
}

#[tracing::instrument]
async fn instrumented_task() {
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    tracing::warn!("my custom message from task");
}
