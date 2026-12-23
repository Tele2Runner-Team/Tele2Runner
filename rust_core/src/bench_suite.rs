// Tele2Runner 1.1.0 — Pure-Rust Internal Benchmark Suite
// Times SHA-256, CRC-32, TelemetryStore, TaskScheduler, and CacheProfile engines.

use std::time::Instant;

use crate::integrity::{crc32_bytes, sha256_bytes};
use crate::profiles::{CacheProfile, ProfilePreset};
use crate::scheduler::TaskScheduler;
use crate::telemetry::{EventKind, TelemetryStore};

#[derive(Clone, Debug)]
pub struct BenchmarkResult {
    pub name: String,
    pub iterations: u64,
    pub total_us: u64,
    pub bytes_processed: u64,
}

impl BenchmarkResult {
    pub fn avg_us(&self) -> f64 {
        if self.iterations == 0 {
            0.0
        } else {
            self.total_us as f64 / self.iterations as f64
        }
    }

    pub fn ops_per_sec(&self) -> f64 {
        if self.total_us == 0 {
            0.0
        } else {
            (self.iterations as f64 * 1_000_000.0) / self.total_us as f64
        }
    }

    pub fn mb_per_sec(&self) -> f64 {
        if self.total_us == 0 || self.bytes_processed == 0 {
            0.0
        } else {
            (self.bytes_processed as f64 / (1024.0 * 1024.0)) / (self.total_us as f64 / 1_000_000.0)
        }
    }
}

pub fn bench_sha256(iterations: u64, block_size: usize) -> BenchmarkResult {
    let payload = vec![0x5au8; block_size];
    let start = Instant::now();
    let mut sink = 0usize;
    for _ in 0..iterations {
        let hex = sha256_bytes(&payload);
        sink ^= hex.len();
    }
    let elapsed = start.elapsed().as_micros() as u64;
    let _ = sink;
    BenchmarkResult {
        name: format!("SHA-256 ({} B)", block_size),
        iterations,
        total_us: elapsed.max(1),
        bytes_processed: iterations.saturating_mul(block_size as u64),
    }
}

pub fn bench_crc32(iterations: u64, block_size: usize) -> BenchmarkResult {
    let payload = vec![0xa5u8; block_size];
    let start = Instant::now();
    let mut sink = 0u32;
    for _ in 0..iterations {
        sink ^= crc32_bytes(&payload);
    }
    let elapsed = start.elapsed().as_micros() as u64;
    let _ = sink;
    BenchmarkResult {
        name: format!("CRC-32  ({} B)", block_size),
        iterations,
        total_us: elapsed.max(1),
        bytes_processed: iterations.saturating_mul(block_size as u64),
    }
}

pub fn bench_telemetry(iterations: u64) -> BenchmarkResult {
    let mut store = TelemetryStore::with_capacity(512);
    let start = Instant::now();
    for i in 0..iterations {
        let kind = if i % 4 == 0 { EventKind::CacheMiss } else { EventKind::CacheHit };
        store.record(kind, (i % 5000) + 10, 4096, "bench");
    }
    let _ = store.stats();
    let elapsed = start.elapsed().as_micros() as u64;
    BenchmarkResult {
        name: String::from("TelemetryStore::record"),
        iterations,
        total_us: elapsed.max(1),
        bytes_processed: 0,
    }
}

pub fn bench_scheduler(iterations: u64) -> BenchmarkResult {
    let mut sched = TaskScheduler::default_closed_beta();
    let start = Instant::now();
    for i in 0..iterations {
        let _ = sched.due_tasks(1_000 + i * 60);
        if i % 10 == 0 {
            sched.mark_completed("clean_bins", 1_000 + i * 60, 5, true, "ok");
        }
    }
    let elapsed = start.elapsed().as_micros() as u64;
    BenchmarkResult {
        name: String::from("TaskScheduler::tick"),
        iterations,
        total_us: elapsed.max(1),
        bytes_processed: 0,
    }
}

pub fn bench_profiles(iterations: u64) -> BenchmarkResult {
    let a = CacheProfile::from_preset(ProfilePreset::Balanced);
    let b = CacheProfile::from_preset(ProfilePreset::UltraCache);
    let start = Instant::now();
    let mut sink = 0usize;
    for _ in 0..iterations {
        sink += a.validate().len() + a.diff(&b).len();
    }
    let elapsed = start.elapsed().as_micros() as u64;
    let _ = sink;
    BenchmarkResult {
        name: String::from("CacheProfile::diff+val"),
        iterations,
        total_us: elapsed.max(1),
        bytes_processed: 0,
    }
}

pub fn run_all_benchmarks() -> Vec<BenchmarkResult> {
    vec![
        bench_sha256(250, 4096),
        bench_crc32(500, 4096),
        bench_telemetry(2000),
        bench_scheduler(1000),
        bench_profiles(2000),
    ]
}

pub fn format_benchmark_report() -> String {
    let results = run_all_benchmarks();
    let mut out = String::from("Tele2Runner 1.1.0 — Pure-Rust Benchmark Suite\n\n");
    out.push_str("BENCHMARK              | ITERS | TOTAL us | AVG us  | OPS/SEC    | MB/SEC\n");
    out.push_str("-----------------------+-------+----------+---------+------------+--------\n");
    for r in &results {
        let mb = if r.bytes_processed > 0 {
            format!("{:>6.1}", r.mb_per_sec())
        } else {
            String::from("     -")
        };
        out.push_str(&format!(
            "{:<22} | {:>5} | {:>8} | {:>7.2} | {:>10.0} | {}\n",
            r.name, r.iterations, r.total_us, r.avg_us(), r.ops_per_sec(), mb
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_benchmarks_run() {
        let res = bench_sha256(10, 256);
        assert_eq!(res.iterations, 10);
        assert!(res.total_us >= 1);
    }
}
