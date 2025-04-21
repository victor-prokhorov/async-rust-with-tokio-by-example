use criterion::{criterion_group, criterion_main, Criterion};
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::{Mutex, RwLock};
use tokio::task;

const TASKS: usize = 100;

fn make_data() -> Vec<String> {
    (0..10_000).map(|i| format!("item_{i}_bar")).collect()
}

fn simulate_work(data: &[String]) -> usize {
    data.iter().filter(|s| s.contains("bar")).count()
}

async fn mutex_benchmark(data: Arc<Mutex<Vec<String>>>) {
    let mut handles = Vec::with_capacity(TASKS);
    for _ in 0..TASKS {
        let data = Arc::clone(&data);
        handles.push(task::spawn(async move {
            let data = data.lock().await;
            let _ = simulate_work(&data);
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
}

async fn rwlock_benchmark(data: Arc<RwLock<Vec<String>>>) {
    let mut handles = Vec::with_capacity(TASKS);
    for _ in 0..TASKS {
        let data = Arc::clone(&data);
        handles.push(task::spawn(async move {
            let data = data.read().await;
            let _ = simulate_work(&data);
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
}

fn bench_compare(c: &mut Criterion) {
    let mut group = c.benchmark_group("Lock comparison");

    group.bench_function("Mutex read-heavy", |b| {
        b.iter(|| {
            let rt = Runtime::new().unwrap();
            rt.block_on(async {
                let data = Arc::new(Mutex::new(make_data()));
                mutex_benchmark(data).await;
            })
        })
    });

    group.bench_function("RwLock read-heavy", |b| {
        b.iter(|| {
            let rt = Runtime::new().unwrap();
            rt.block_on(async {
                let data = Arc::new(RwLock::new(make_data()));
                rwlock_benchmark(data).await;
            })
        })
    });

    group.finish();
}

criterion_group!(benches, bench_compare);
criterion_main!(benches);

// Lock comparison/Mutex read-heavy
//                         time:   [8.4631 ms 8.4899 ms 8.5188 ms]
//                         change: [-0.2116% +0.2407% +0.6786%] (p = 0.30 > 0.05)
//                         No change in performance detected.
// Found 4 outliers among 100 measurements (4.00%)
//   3 (3.00%) high mild
//   1 (1.00%) high severe
// Lock comparison/RwLock read-heavy
//                         time:   [2.2314 ms 2.2369 ms 2.2427 ms]
//                         change: [-0.7725% -0.0989% +0.5061%] (p = 0.77 > 0.05)
//                         No change in performance detected.
// Found 3 outliers among 100 measurements (3.00%)
//   3 (3.00%) high mild
