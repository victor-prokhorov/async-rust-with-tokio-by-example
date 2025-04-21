use criterion::{criterion_group, criterion_main, Criterion};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

const THREADS: usize = 4;

fn simulate_read_work(data: &[String]) -> usize {
    data.iter().filter(|s| s.contains("foo")).count()
}

fn make_data() -> Vec<String> {
    (0..10_000).map(|i| format!("item_{}_foo", i)).collect()
}

fn mutex_read_benchmark() {
    let data = Arc::new(Mutex::new(make_data()));
    let mut handles = Vec::with_capacity(THREADS);
    for _ in 0..THREADS {
        let data = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            let data = data.lock().unwrap();
            let _ = simulate_read_work(&data);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
}

fn rwlock_read_benchmark() {
    let data = Arc::new(RwLock::new(make_data()));
    let mut handles = Vec::with_capacity(THREADS);
    for _ in 0..THREADS {
        let data = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            let data = data.read().unwrap();
            let _ = simulate_read_work(&data);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("mutex-heavy-read", |b| b.iter(|| mutex_read_benchmark()));
    c.bench_function("rwlock-heavy-read", |b| b.iter(|| rwlock_read_benchmark()));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

// mutex-heavy-read        time:   [1.0149 ms 1.0169 ms 1.0189 ms]
//                         change: [+0.1184% +0.4551% +0.8668%] (p = 0.02 < 0.05)
//                         Change within noise threshold.
// Found 4 outliers among 100 measurements (4.00%)
//   1 (1.00%) high mild
//   3 (3.00%) high severe
//
// rwlock-heavy-read       time:   [796.93 µs 799.24 µs 801.58 µs]
//                         change: [+0.3713% +0.7080% +1.0556%] (p = 0.00 < 0.05)
//                         Change within noise threshold.
// Found 1 outliers among 100 measurements (1.00%)
//   1 (1.00%) high mild
