// Tele2Runner 1.1.0-closed-beta.1 — Local-Only Telemetry & Metrics Engine
// Zero external crates, zero network transmission (strictly local closed-beta diagnostics).

use std::collections::VecDeque;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

/// Category of a locally recorded Tele2Runner event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventKind {
    CacheHit,
    CacheMiss,
    CacheWrite,
    CacheEvict,
    DriveCheck,
    BinCleanup,
    DeepClean,
    DiagnosticsRun,
    UpdateCheck,
    IntegrityCheck,
    SchedulerTick,
    ProfileApplied,
    ConfigSaved,
    GuiOpened,
    PlayerOpened,
    ErrorEvent,
}

impl EventKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EventKind::CacheHit => "cache_hit",
            EventKind::CacheMiss => "cache_miss",
            EventKind::CacheWrite => "cache_write",
            EventKind::CacheEvict => "cache_evict",
            EventKind::DriveCheck => "drive_check",
            EventKind::BinCleanup => "bin_cleanup",
            EventKind::DeepClean => "deep_clean",
            EventKind::DiagnosticsRun => "diagnostics_run",
            EventKind::UpdateCheck => "update_check",
            EventKind::IntegrityCheck => "integrity_check",
            EventKind::SchedulerTick => "scheduler_tick",
            EventKind::ProfileApplied => "profile_applied",
            EventKind::ConfigSaved => "config_saved",
            EventKind::GuiOpened => "gui_opened",
            EventKind::PlayerOpened => "player_opened",
            EventKind::ErrorEvent => "error",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim() {
            "cache_hit" => Some(EventKind::CacheHit),
            "cache_miss" => Some(EventKind::CacheMiss),
            "cache_write" => Some(EventKind::CacheWrite),
            "cache_evict" => Some(EventKind::CacheEvict),
            "drive_check" => Some(EventKind::DriveCheck),
            "bin_cleanup" => Some(EventKind::BinCleanup),
            "deep_clean" => Some(EventKind::DeepClean),
            "diagnostics_run" => Some(EventKind::DiagnosticsRun),
            "update_check" => Some(EventKind::UpdateCheck),
            "integrity_check" => Some(EventKind::IntegrityCheck),
            "scheduler_tick" => Some(EventKind::SchedulerTick),
            "profile_applied" => Some(EventKind::ProfileApplied),
            "config_saved" => Some(EventKind::ConfigSaved),
            "gui_opened" => Some(EventKind::GuiOpened),
            "player_opened" => Some(EventKind::PlayerOpened),
            "error" => Some(EventKind::ErrorEvent),
            _ => None,
        }
    }

    pub fn all() -> &'static [EventKind] {
        &[
            EventKind::CacheHit,
            EventKind::CacheMiss,
            EventKind::CacheWrite,
            EventKind::CacheEvict,
            EventKind::DriveCheck,
            EventKind::BinCleanup,
            EventKind::DeepClean,
            EventKind::DiagnosticsRun,
            EventKind::UpdateCheck,
            EventKind::IntegrityCheck,
            EventKind::SchedulerTick,
            EventKind::ProfileApplied,
            EventKind::ConfigSaved,
            EventKind::GuiOpened,
            EventKind::PlayerOpened,
            EventKind::ErrorEvent,
        ]
    }
}

impl fmt::Display for EventKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Single recorded telemetry event with timestamp, duration, byte volume, and message.
#[derive(Clone, Debug)]
pub struct TelemetryEvent {
    pub timestamp_ms: u64,
    pub kind: EventKind,
    pub duration_us: u64,
    pub bytes: u64,
    pub note: String,
}

impl TelemetryEvent {
    pub fn new(kind: EventKind, duration_us: u64, bytes: u64, note: impl Into<String>) -> Self {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        Self {
            timestamp_ms: now_ms,
            kind,
            duration_us,
            bytes,
            note: note.into(),
        }
    }

    pub fn to_csv_row(&self) -> String {
        let safe_note = self.note.replace('"', "\"\"").replace('\n', " ").replace('\r', "");
        format!(
            "{},{},{},{},\"{}\"",
            self.timestamp_ms,
            self.kind.as_str(),
            self.duration_us,
            self.bytes,
            safe_note
        )
    }

    pub fn to_jsonl(&self) -> String {
        format!(
            "{{\"ts_ms\":{},\"kind\":\"{}\",\"duration_us\":{},\"bytes\":{},\"note\":\"{}\"}}",
            self.timestamp_ms,
            self.kind.as_str(),
            self.duration_us,
            self.bytes,
            json_escape(&self.note)
        )
    }
}

/// Aggregated statistics for a telemetry session or window.
#[derive(Clone, Debug, Default)]
pub struct SessionStats {
    pub total_events: usize,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub bytes_written: u64,
    pub bytes_evicted: u64,
    pub total_duration_us: u64,
    pub error_count: u64,
    pub first_ts_ms: u64,
    pub last_ts_ms: u64,
}

impl SessionStats {
    pub fn hit_rate_percent(&self) -> f64 {
        let denom = self.cache_hits + self.cache_misses;
        if denom == 0 {
            0.0
        } else {
            (self.cache_hits as f64 / denom as f64) * 100.0
        }
    }

    pub fn avg_duration_us(&self) -> f64 {
        if self.total_events == 0 {
            0.0
        } else {
            self.total_duration_us as f64 / self.total_events as f64
        }
    }

    pub fn net_bytes(&self) -> i128 {
        self.bytes_written as i128 - self.bytes_evicted as i128
    }

    pub fn window_seconds(&self) -> f64 {
        if self.last_ts_ms <= self.first_ts_ms {
            0.0
        } else {
            (self.last_ts_ms - self.first_ts_ms) as f64 / 1000.0
        }
    }
}

/// Fixed-bucket latency histogram (microseconds) with percentile estimation.
#[derive(Clone, Debug)]
pub struct RollingHistogram {
    bounds_us: Vec<u64>,
    counts: Vec<u64>,
    overflow: u64,
    total_samples: u64,
    min_us: u64,
    max_us: u64,
    sum_us: u128,
}

impl Default for RollingHistogram {
    fn default() -> Self {
        Self::new(&[
            50, 100, 250, 500, 1_000, 2_500, 5_000, 10_000, 25_000, 50_000, 100_000, 250_000,
            500_000, 1_000_000, 5_000_000,
        ])
    }
}

impl RollingHistogram {
    pub fn new(bounds_us: &[u64]) -> Self {
        let mut sorted = bounds_us.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        let len = sorted.len();
        Self {
            bounds_us: sorted,
            counts: vec![0; len],
            overflow: 0,
            total_samples: 0,
            min_us: u64::MAX,
            max_us: 0,
            sum_us: 0,
        }
    }

    pub fn record(&mut self, value_us: u64) {
        self.total_samples += 1;
        if value_us < self.min_us {
            self.min_us = value_us;
        }
        if value_us > self.max_us {
            self.max_us = value_us;
        }
        self.sum_us += value_us as u128;

        for (idx, bound) in self.bounds_us.iter().enumerate() {
            if value_us <= *bound {
                self.counts[idx] += 1;
                return;
            }
        }
        self.overflow += 1;
    }

    pub fn total(&self) -> u64 {
        self.total_samples
    }

    pub fn mean_us(&self) -> f64 {
        if self.total_samples == 0 {
            0.0
        } else {
            self.sum_us as f64 / self.total_samples as f64
        }
    }

    pub fn percentile(&self, p: f64) -> u64 {
        if self.total_samples == 0 {
            return 0;
        }
        let clamped = p.clamp(0.0, 100.0);
        let rank = ((clamped / 100.0) * (self.total_samples as f64)).ceil() as u64;
        let target = rank.max(1);
        let mut cumulative: u64 = 0;
        for (idx, count) in self.counts.iter().enumerate() {
            cumulative += *count;
            if cumulative >= target {
                return self.bounds_us[idx];
            }
        }
        self.max_us
    }

    pub fn p50(&self) -> u64 {
        self.percentile(50.0)
    }

    pub fn p95(&self) -> u64 {
        self.percentile(95.0)
    }

    pub fn p99(&self) -> u64 {
        self.percentile(99.0)
    }

    pub fn reset(&mut self) {
        for c in &mut self.counts {
            *c = 0;
        }
        self.overflow = 0;
        self.total_samples = 0;
        self.min_us = u64::MAX;
        self.max_us = 0;
        self.sum_us = 0;
    }

    pub fn format_ascii(&self) -> String {
        if self.total_samples == 0 {
            return String::from("(no latency samples recorded)");
        }
        let max_count = self
            .counts
            .iter()
            .copied()
            .max()
            .unwrap_or(0)
            .max(self.overflow)
            .max(1);
        let mut out = String::new();
        for (idx, count) in self.counts.iter().enumerate() {
            if *count == 0 {
                continue;
            }
            let bar_len = ((*count as f64 / max_count as f64) * 24.0).round() as usize;
            let bar = "#".repeat(bar_len.max(1));
            out.push_str(&format!("<= {:>9} us | {:>6} | {}\n", self.bounds_us[idx], count, bar));
        }
        if self.overflow > 0 {
            let bar_len = ((self.overflow as f64 / max_count as f64) * 24.0).round() as usize;
            let bar = "#".repeat(bar_len.max(1));
            out.push_str(&format!(">  {:>9} us | {:>6} | {}\n", self.bounds_us.last().copied().unwrap_or(0), self.overflow, bar));
        }
        out
    }
}

/// Bounded in-memory ring buffer storing recent local events.
#[derive(Clone, Debug)]
pub struct TelemetryStore {
    capacity: usize,
    events: VecDeque<TelemetryEvent>,
    latency: RollingHistogram,
    dropped_events: u64,
}

impl Default for TelemetryStore {
    fn default() -> Self {
        Self::with_capacity(4096)
    }
}

impl TelemetryStore {
    pub fn with_capacity(capacity: usize) -> Self {
        let cap = capacity.max(16);
        Self {
            capacity: cap,
            events: VecDeque::with_capacity(cap.min(256)),
            latency: RollingHistogram::default(),
            dropped_events: 0,
        }
    }

    pub fn push(&mut self, event: TelemetryEvent) {
        if self.events.len() >= self.capacity {
            self.events.pop_front();
            self.dropped_events += 1;
        }
        if event.duration_us > 0 {
            self.latency.record(event.duration_us);
        }
        self.events.push_back(event);
    }

    pub fn record(&mut self, kind: EventKind, duration_us: u64, bytes: u64, note: impl Into<String>) {
        self.push(TelemetryEvent::new(kind, duration_us, bytes, note));
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn dropped(&self) -> u64 {
        self.dropped_events
    }

    pub fn clear(&mut self) {
        self.events.clear();
        self.latency.reset();
        self.dropped_events = 0;
    }

    pub fn prune_older_than(&mut self, cutoff_ms: u64) -> usize {
        let before = self.events.len();
        self.events.retain(|e| e.timestamp_ms >= cutoff_ms);
        before - self.events.len()
    }

    pub fn filter_by_kind(&self, kind: EventKind) -> Vec<&TelemetryEvent> {
        self.events.iter().filter(|e| e.kind == kind).collect()
    }

    pub fn stats(&self) -> SessionStats {
        let mut s = SessionStats::default();
        s.total_events = self.events.len();
        for (i, e) in self.events.iter().enumerate() {
            if i == 0 {
                s.first_ts_ms = e.timestamp_ms;
            }
            s.last_ts_ms = e.timestamp_ms;
            s.total_duration_us += e.duration_us;
            match e.kind {
                EventKind::CacheHit => s.cache_hits += 1,
                EventKind::CacheMiss => s.cache_misses += 1,
                EventKind::CacheWrite => s.bytes_written += e.bytes,
                EventKind::CacheEvict => s.bytes_evicted += e.bytes,
                EventKind::ErrorEvent => s.error_count += 1,
                _ => {}
            }
        }
        s
    }

    pub fn histogram(&self) -> &RollingHistogram {
        &self.latency
    }

    pub fn export_csv(&self) -> String {
        let mut out = String::from("timestamp_ms,kind,duration_us,bytes,note\n");
        for e in &self.events {
            out.push_str(&e.to_csv_row());
            out.push('\n');
        }
        out
    }

    pub fn export_jsonl(&self) -> String {
        let mut out = String::new();
        for e in &self.events {
            out.push_str(&e.to_jsonl());
            out.push('\n');
        }
        out
    }

    pub fn format_summary(&self) -> String {
        let s = self.stats();
        let mut out = String::new();
        out.push_str("Tele2Runner 1.1.0-closed-beta.1 — Local Telemetry Summary\n");
        out.push_str("Mode: LOCAL ONLY (zero network upload)\n");
        out.push_str(&format!("Recorded events: {} (dropped: {})\n", s.total_events, self.dropped_events));
        out.push_str(&format!("Cache hits / misses: {} / {} ({:.1}% hit rate)\n", s.cache_hits, s.cache_misses, s.hit_rate_percent()));
        out.push_str(&format!("Bytes written / evicted: {} / {} (net: {})\n", s.bytes_written, s.bytes_evicted, s.net_bytes()));
        out.push_str(&format!("Errors: {}\n", s.error_count));
        out.push_str(&format!("Latency (us): avg={:.1}, p50={}, p95={}, p99={}\n", self.latency.mean_us(), self.latency.p50(), self.latency.p95(), self.latency.p99()));
        out.push_str(&format!("Time window: {:.2} s\n", s.window_seconds()));
        if self.latency.total() > 0 {
            out.push_str("\nLatency Histogram:\n");
            out.push_str(&self.latency.format_ascii());
        }
        out
    }
}

/// Generates a populated demo snapshot for the `--telemetry` closed-beta CLI command.
pub fn sample_closed_beta_snapshot() -> TelemetryStore {
    let mut store = TelemetryStore::with_capacity(256);
    store.record(EventKind::DriveCheck, 420, 0, "Initial drive scan");
    store.record(EventKind::ProfileApplied, 120, 0, "balanced");
    store.record(EventKind::CacheHit, 85, 65_536, "chunk_0001");
    store.record(EventKind::CacheHit, 92, 65_536, "chunk_0002");
    store.record(EventKind::CacheMiss, 1850, 0, "chunk_0003");
    store.record(EventKind::CacheWrite, 3400, 131_072, "chunk_0003 stored");
    store.record(EventKind::DiagnosticsRun, 12_400, 0, "health_check");
    store.record(EventKind::IntegrityCheck, 4_100, 4096, "sha256 self-test");
    store
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_kind_roundtrip() {
        for kind in EventKind::all() {
            assert_eq!(EventKind::from_str(kind.as_str()), Some(*kind));
        }
    }

    #[test]
    fn test_store_ring_buffer_and_stats() {
        let mut store = TelemetryStore::with_capacity(16);
        store.record(EventKind::CacheHit, 100, 0, "h1");
        store.record(EventKind::CacheHit, 200, 0, "h2");
        store.record(EventKind::CacheMiss, 1000, 0, "m1");
        store.record(EventKind::CacheWrite, 500, 4096, "w1");
        store.record(EventKind::CacheEvict, 150, 1024, "e1");
        let stats = store.stats();
        assert_eq!(stats.total_events, 5);
        assert_eq!(stats.cache_hits, 2);
        assert_eq!(stats.cache_misses, 1);
        assert_eq!(stats.net_bytes(), 3072);
        assert!(stats.hit_rate_percent() > 66.0);
    }

    #[test]
    fn test_histogram_percentiles() {
        let mut h = RollingHistogram::default();
        for v in [40, 80, 120, 400, 900, 2000, 8000, 40_000, 90_000, 200_000] {
            h.record(v);
        }
        assert_eq!(h.total(), 10);
        assert!(h.p50() <= h.p95());
        assert!(h.p95() <= h.p99());
    }
}
