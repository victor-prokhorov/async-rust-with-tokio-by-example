### [Tokio Tutorial](https://tokio.rs/tokio/tutorial)

- A Tokio task is an asynchronous green thread.
- Tasks are the unit of execution managed by the scheduler. 
- [Common Rust Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md)
- Tasks spawned by `tokio::spawn` must implement `Send`
- As a rule of thumb, using a synchronous mutex from within asynchronous code is fine as long as contention remains low and the lock is not held across calls to `.await`.
- The primary feature of the Tokio mutex is that it can be held across an `.await` without any issues. That said, an asynchronous mutex is more expensive than an ordinary mutex.
- If contention on a synchronous mutex becomes a problem, the best fix is rarely to switch to the Tokio mutex. Instead, options to consider are to:
    - Let a dedicated task manage state and use message passing.
    - Shard the mutex. `type ShardedDb = Arc<Vec<Mutex<HashMap<String, Vec<u8>>>>>;`
    - Restructure the code to avoid the mutex.
- Restructure your code to not hold the lock across an .await
```
use std::sync::Mutex;

struct CanIncrement {
    mutex: Mutex<i32>,
}
impl CanIncrement {
    // This function is not marked async.
    fn increment(&self) {
        let mut lock = self.mutex.lock().unwrap();
        *lock += 1;
    }
}

async fn increment_and_do_stuff(can_incr: &CanIncrement) {
    can_incr.increment();
    do_something_async().await;
}
```
- [Shared mutable state in Rust](https://draft.ryhl.io/blog/shared-mutable-state/)
- Once the ... messages are stored in the channel, calling `send(...).await` will go to sleep until a message has been removed by the receiver.
- Unbounded queues will eventually fill up all available memory and cause the system to fail in unpredictable ways.
- `RUSTFLAGS="--emit=mir" cargo build`
- Forgetting to wake a task after returning `Poll::Pending` is a common source of bugs.
- `<pattern> = <async expression> (, if <precondition>)? => <handler>,`
- `else => <expression>`
- The `select!` macro runs all branches concurrently on the same task. Because all branches of the `select!` macro are executed on the same task, they will never run simultaneously. The `select!` macro multiplexes asynchronous operations on a single task.
- A `Stream` is an asynchronous sequence of values. It can be thought of as an asynchronous version of the standard library's `Iterator` trait.
- Keep in mind that the `start_paused` attribute requires the tokio feature `test-util`
- Of course, the temporal order of future resolution is maintained, even when using different time-related futures.

### [1 Hour Dive into Asynchronous Rust](https://www.youtube.com/watch?v=0HwrZp9CBD4)

- [Slides](https://github.com/thebracket/Ardan-1HourAsync)
- [`Runtime` and `block_on`](https://docs.rs/tokio/latest/tokio/runtime/struct.Runtime.html)
- `RUSTFLAGS="--cfg tokio_unstable" cargo run` with `console-subscriber`
- Side quest from inter-task communication
    - [Actors with Tokio](https://draft.ryhl.io/blog/actors-with-tokio/)
    - [Keynote | Actors with Tokio – a lesson in ownership - Alice Ryhl](https://www.youtube.com/watch?v=fTXuGRP1ee4)
    - [Actix and Actors in Rust — Nathan Hawkins](https://www.youtube.com/watch?v=W-hvnVeRJzs)
- [Pin, Unpin, and why Rust needs them](https://blog.cloudflare.com/pin-and-unpin-in-rust/)
![Why we need `Pin<!Unpin>` schema](./why-we-need-pin.svg)

### entries to epxlore

- check how atomics and rwlock comes to play with async
- https://rust-lang.guide/guide/learn-async-rust/rust-atomics-and-locs.html
- https://www.reddit.com/r/rust/comments/f4zldz/i_audited_3_different_implementation_of_async/
- https://docs.rs/loom/latest/loom/
- https://github.com/xacrimon/dashmap
- try smol runtime
- [Moving beyond Arc<Mutex<T>> - Katharina Fey](https://www.youtube.com/watch?v=Z-2siR9Ki84)
- exposing async app with blocking api https://tokio.rs/tokio/topics/bridging
- io uring (maybe it's finally time...)
- try full open telemetry setup

