// Tele2Runner 1.1.0-closed-beta.1 — Caching Profiles & Preset Engine
// Provides validated presets, profile diffing, JSON serialization, and recommender.

use std::fmt;

/// Named built-in profile presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProfilePreset {
    Gaming,
    Balanced,
    PowerSaver,
    UltraCache,
    Portable,
    Developer,
}

impl ProfilePreset {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProfilePreset::Gaming => "gaming",
            ProfilePreset::Balanced => "balanced",
            ProfilePreset::PowerSaver => "power_saver",
            ProfilePreset::UltraCache => "ultra_cache",
            ProfilePreset::Portable => "portable",
            ProfilePreset::Developer => "developer",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "gaming" => Some(ProfilePreset::Gaming),
            "balanced" => Some(ProfilePreset::Balanced),
            "power_saver" | "powersaver" | "eco" => Some(ProfilePreset::PowerSaver),
            "ultra_cache" | "ultracache" | "ultra" => Some(ProfilePreset::UltraCache),
            "portable" => Some(ProfilePreset::Portable),
            "developer" | "dev" => Some(ProfilePreset::Developer),
            _ => None,
        }
    }

    pub fn all() -> &'static [ProfilePreset] {
        &[
            ProfilePreset::Gaming,
            ProfilePreset::Balanced,
            ProfilePreset::PowerSaver,
            ProfilePreset::UltraCache,
            ProfilePreset::Portable,
            ProfilePreset::Developer,
        ]
    }
}

impl fmt::Display for ProfilePreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Complete set of cache tuning parameters for Tele2Runner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheProfile {
    pub name: String,
    pub description: String,
    pub max_cache_mb: u64,
    pub ttl_hours: u32,
    pub compression_level: u8,
    pub skip_t2bin: bool,
    pub background_threads: u8,
    pub auto_clean_threshold_pct: u8,
    pub verify_checksums: bool,
    pub log_level: String,
}

impl CacheProfile {
    pub fn from_preset(preset: ProfilePreset) -> Self {
        match preset {
            ProfilePreset::Gaming => Self {
                name: String::from("gaming"),
                description: String::from("Low latency, aggressive cache retention, skips .t2bin junk."),
                max_cache_mb: 16_384,
                ttl_hours: 168,
                compression_level: 1,
                skip_t2bin: true,
                background_threads: 4,
                auto_clean_threshold_pct: 92,
                verify_checksums: false,
                log_level: String::from("warn"),
            },
            ProfilePreset::Balanced => Self {
                name: String::from("balanced"),
                description: String::from("Recommended everyday preset balancing disk usage and speed."),
                max_cache_mb: 8_192,
                ttl_hours: 72,
                compression_level: 3,
                skip_t2bin: true,
                background_threads: 2,
                auto_clean_threshold_pct: 85,
                verify_checksums: true,
                log_level: String::from("info"),
            },
            ProfilePreset::PowerSaver => Self {
                name: String::from("power_saver"),
                description: String::from("Minimal CPU and background activity for laptops on battery."),
                max_cache_mb: 4_096,
                ttl_hours: 48,
                compression_level: 2,
                skip_t2bin: true,
                background_threads: 1,
                auto_clean_threshold_pct: 80,
                verify_checksums: false,
                log_level: String::from("error"),
            },
            ProfilePreset::UltraCache => Self {
                name: String::from("ultra_cache"),
                description: String::from("Maximum local cache footprint with strong compression."),
                max_cache_mb: 32_768,
                ttl_hours: 720,
                compression_level: 6,
                skip_t2bin: true,
                background_threads: 6,
                auto_clean_threshold_pct: 95,
                verify_checksums: true,
                log_level: String::from("info"),
            },
            ProfilePreset::Portable => Self {
                name: String::from("portable"),
                description: String::from("Compact footprint suited for USB drives and small SSDs."),
                max_cache_mb: 2_048,
                ttl_hours: 24,
                compression_level: 4,
                skip_t2bin: true,
                background_threads: 1,
                auto_clean_threshold_pct: 75,
                verify_checksums: true,
                log_level: String::from("warn"),
            },
            ProfilePreset::Developer => Self {
                name: String::from("developer"),
                description: String::from("Verbose logging and strict SHA-256 verification for testing."),
                max_cache_mb: 4_096,
                ttl_hours: 12,
                compression_level: 0,
                skip_t2bin: false,
                background_threads: 2,
                auto_clean_threshold_pct: 70,
                verify_checksums: true,
                log_level: String::from("debug"),
            },
        }
    }

    pub fn validate(&self) -> Vec<ProfileValidationIssue> {
        let mut issues = Vec::new();
        if self.name.trim().is_empty() {
            issues.push(ProfileValidationIssue::new("name", "Profile name cannot be empty."));
        }
        if self.max_cache_mb < 256 {
            issues.push(ProfileValidationIssue::new("max_cache_mb", "Minimum cache size is 256 MB."));
        }
        if self.max_cache_mb > 512_000 {
            issues.push(ProfileValidationIssue::new("max_cache_mb", "Cache size exceeds 512 GB safety cap."));
        }
        if self.ttl_hours == 0 {
            issues.push(ProfileValidationIssue::new("ttl_hours", "TTL must be at least 1 hour."));
        }
        if self.compression_level > 9 {
            issues.push(ProfileValidationIssue::new("compression_level", "Compression level must be 0..=9."));
        }
        if self.background_threads == 0 || self.background_threads > 32 {
            issues.push(ProfileValidationIssue::new("background_threads", "Threads must be 1..=32."));
        }
        if self.auto_clean_threshold_pct < 50 || self.auto_clean_threshold_pct > 99 {
            issues.push(ProfileValidationIssue::new("auto_clean_threshold_pct", "Threshold must be 50..=99%."));
        }
        let lvl = self.log_level.as_str();
        if !matches!(lvl, "trace" | "debug" | "info" | "warn" | "error") {
            issues.push(ProfileValidationIssue::new("log_level", "Unknown log level."));
        }
        issues
    }

    pub fn diff(&self, other: &CacheProfile) -> Vec<ProfileDiff> {
        let mut d = Vec::new();
        if self.max_cache_mb != other.max_cache_mb {
            d.push(ProfileDiff::new("max_cache_mb", self.max_cache_mb.to_string(), other.max_cache_mb.to_string()));
        }
        if self.ttl_hours != other.ttl_hours {
            d.push(ProfileDiff::new("ttl_hours", self.ttl_hours.to_string(), other.ttl_hours.to_string()));
        }
        if self.compression_level != other.compression_level {
            d.push(ProfileDiff::new("compression_level", self.compression_level.to_string(), other.compression_level.to_string()));
        }
        if self.skip_t2bin != other.skip_t2bin {
            d.push(ProfileDiff::new("skip_t2bin", self.skip_t2bin.to_string(), other.skip_t2bin.to_string()));
        }
        if self.background_threads != other.background_threads {
            d.push(ProfileDiff::new("background_threads", self.background_threads.to_string(), other.background_threads.to_string()));
        }
        if self.auto_clean_threshold_pct != other.auto_clean_threshold_pct {
            d.push(ProfileDiff::new("auto_clean_threshold_pct", self.auto_clean_threshold_pct.to_string(), other.auto_clean_threshold_pct.to_string()));
        }
        if self.verify_checksums != other.verify_checksums {
            d.push(ProfileDiff::new("verify_checksums", self.verify_checksums.to_string(), other.verify_checksums.to_string()));
        }
        if self.log_level != other.log_level {
            d.push(ProfileDiff::new("log_level", &self.log_level, &other.log_level));
        }
        d
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"name\": \"{}\",\n  \"description\": \"{}\",\n  \"max_cache_mb\": {},\n  \"ttl_hours\": {},\n  \"compression_level\": {},\n  \"skip_t2bin\": {},\n  \"background_threads\": {},\n  \"auto_clean_threshold_pct\": {},\n  \"verify_checksums\": {},\n  \"log_level\": \"{}\"\n}}",
            self.name.replace('"', "\\\""),
            self.description.replace('"', "\\\""),
            self.max_cache_mb,
            self.ttl_hours,
            self.compression_level,
            self.skip_t2bin,
            self.background_threads,
            self.auto_clean_threshold_pct,
            self.verify_checksums,
            self.log_level.replace('"', "\\\""),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileValidationIssue {
    pub field: String,
    pub message: String,
}

impl ProfileValidationIssue {
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self { field: field.into(), message: message.into() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileDiff {
    pub field: String,
    pub old_value: String,
    pub new_value: String,
}

impl ProfileDiff {
    pub fn new(field: impl Into<String>, old_value: impl Into<String>, new_value: impl Into<String>) -> Self {
        Self { field: field.into(), old_value: old_value.into(), new_value: new_value.into() }
    }
}

/// Suggests a preset based on available free disk space (GB) and battery hint.
pub fn recommend_preset(free_disk_gb: u64, on_battery: bool) -> ProfilePreset {
    if on_battery {
        ProfilePreset::PowerSaver
    } else if free_disk_gb >= 120 {
        ProfilePreset::UltraCache
    } else if free_disk_gb >= 50 {
        ProfilePreset::Gaming
    } else if free_disk_gb >= 15 {
        ProfilePreset::Balanced
    } else {
        ProfilePreset::Portable
    }
}

/// Formats all built-in presets for the `--profiles` closed-beta CLI command.
pub fn format_presets_table() -> String {
    let mut out = String::from("Tele2Runner 1.1.0-closed-beta.1 — Cache Profiles\n\n");
    out.push_str("PRESET      | MAX MB | TTL h | COMP | THR | CLEAN% | VERIFY | LOG\n");
    out.push_str("------------+--------+-------+------+-----+--------+--------+-------\n");
    for preset in ProfilePreset::all() {
        let p = CacheProfile::from_preset(*preset);
        out.push_str(&format!(
            "{:<11} | {:>6} | {:>5} | {:>4} | {:>3} | {:>5}% | {:<6} | {}\n",
            p.name,
            p.max_cache_mb,
            p.ttl_hours,
            p.compression_level,
            p.background_threads,
            p.auto_clean_threshold_pct,
            if p.verify_checksums { "yes" } else { "no" },
            p.log_level
        ));
    }
    out.push_str(&format!("\nRecommendation (64 GB free, AC): {}\n", recommend_preset(64, false)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_presets_valid() {
        for preset in ProfilePreset::all() {
            let p = CacheProfile::from_preset(*preset);
            assert!(p.validate().is_empty(), "Preset {:?} failed validation", preset);
        }
    }

    #[test]
    fn test_profile_diff() {
        let a = CacheProfile::from_preset(ProfilePreset::Balanced);
        let b = CacheProfile::from_preset(ProfilePreset::Gaming);
        let diff = a.diff(&b);
        assert!(!diff.is_empty());
    }
}
