// Tele2Runner 1.2.0 — Live GitHub Release Download Statistics Engine
// Fetches download counts for every release and asset from Tele2Runner-Team/Tele2Runner.
// Pure Rust (zero external crates).

use std::process::Command;

use crate::dev_mode::{extract_json_str, extract_json_u64, REPO_FULL_NAME};

pub const GITHUB_RELEASES_API_URL: &str =
    "https://api.github.com/repos/Tele2Runner-Team/Tele2Runner/releases?per_page=100";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetStat {
    pub name: String,
    pub download_count: u64,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseStat {
    pub tag_name: String,
    pub title: String,
    pub published_at: String,
    pub prerelease: bool,
    pub assets: Vec<AssetStat>,
}

impl ReleaseStat {
    pub fn total_downloads(&self) -> u64 {
        self.assets.iter().map(|a| a.download_count).sum()
    }
}

/// Splits a top-level JSON array string into object substrings `{...}`.
pub fn split_json_objects(array_json: &str) -> Vec<String> {
    let mut objs = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    let mut start: Option<usize> = None;

    for (idx, ch) in array_json.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => {
                if depth == 0 {
                    start = Some(idx);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(s) = start.take() {
                        objs.push(array_json[s..=idx].to_string());
                    }
                }
            }
            _ => {}
        }
    }
    objs
}

/// Extracts the JSON array slice belonging to a given key (e.g. `"assets"`).
fn extract_json_array<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('[') {
        return None;
    }
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for (i, ch) in after.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&after[..=i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Parses GitHub `/releases` JSON payload into per-version download statistics.
pub fn parse_releases_json(json: &str) -> Vec<ReleaseStat> {
    let mut releases = Vec::new();
    for obj in split_json_objects(json) {
        let Some(tag_name) = extract_json_str(&obj, "tag_name") else {
            continue;
        };
        let title = extract_json_str(&obj, "name").unwrap_or_else(|| tag_name.clone());
        let published_at = extract_json_str(&obj, "published_at")
            .unwrap_or_default()
            .chars()
            .take(10)
            .collect();
        let prerelease = obj.contains("\"prerelease\":true") || obj.contains("\"prerelease\": true");

        let mut assets = Vec::new();
        if let Some(arr) = extract_json_array(&obj, "assets") {
            for aobj in split_json_objects(arr) {
                let name = extract_json_str(&aobj, "name").unwrap_or_else(|| String::from("asset"));
                let download_count = extract_json_u64(&aobj, "download_count").unwrap_or(0);
                let size_bytes = extract_json_u64(&aobj, "size").unwrap_or(0);
                assets.push(AssetStat {
                    name,
                    download_count,
                    size_bytes,
                });
            }
        }
        releases.push(ReleaseStat {
            tag_name,
            title,
            published_at,
            prerelease,
            assets,
        });
    }
    releases
}

/// Fetches live release download statistics from GitHub via system `curl`.
pub fn fetch_release_stats() -> Result<Vec<ReleaseStat>, String> {
    let out = Command::new("curl")
        .args([
            "-sS",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: Tele2Runner-DevPanel/1.2.0",
            GITHUB_RELEASES_API_URL,
        ])
        .output()
        .map_err(|e| format!("Failed to invoke curl: {}", e))?;

    if !out.status.success() {
        return Err(format!("GitHub API request failed: {}", out.status));
    }
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let trimmed = text.trim();
    if !trimmed.starts_with('[') {
        return Err(format!("Unexpected GitHub API response: {}", &trimmed.chars().take(240).collect::<String>()));
    }
    Ok(parse_releases_json(trimmed))
}

/// Formats a complete per-version and grand-total download report for developers.
pub fn format_release_stats_report() -> String {
    let mut out = String::new();
    out.push_str(&format!("Tele2Runner 1.2.0 — Download Statistics ({})\n", REPO_FULL_NAME));
    out.push_str("===============================================================\n\n");
    match fetch_release_stats() {
        Ok(releases) if releases.is_empty() => {
            out.push_str("No published releases found on GitHub yet.\n");
        }
        Ok(releases) => {
            let mut grand_total = 0u64;
            out.push_str("VERSION / TAG    | DATE       | TYPE    | DOWNLOADS\n");
            out.push_str("-----------------+------------+---------+-----------\n");
            for r in &releases {
                let dls = r.total_downloads();
                grand_total = grand_total.saturating_add(dls);
                let kind = if r.prerelease { "pre" } else { "stable" };
                out.push_str(&format!(
                    "{:<16} | {:<10} | {:<7} | {:>9}\n",
                    r.tag_name, r.published_at, kind, dls
                ));
                for a in &r.assets {
                    out.push_str(&format!("   └─ {:<30} : {:>9} downloads ({:.2} MB)\n",
                        a.name,
                        a.download_count,
                        a.size_bytes as f64 / (1024.0 * 1024.0)
                    ));
                }
            }
            out.push_str(&format!(
                "\nTotal releases: {} | TOTAL DOWNLOADS: {}\n",
                releases.len(),
                grand_total
            ));
        }
        Err(err) => {
            out.push_str(&format!("Could not fetch live stats from GitHub:\n{}\n", err));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_releases_json() {
        let sample = r#"[
          {"tag_name":"v1.1.0","name":"v1.1.0","published_at":"2026-12-23T16:56:00Z","prerelease":false,
           "assets":[{"name":"setup.tele2runner.py","download_count":14,"size":1245275}]},
          {"tag_name":"Full","name":"v1.0.0","published_at":"2026-12-22T14:08:00Z","prerelease":false,
           "assets":[{"name":"setup.tele2runner.py","download_count":27,"size":1130143}]}
        ]"#;
        let parsed = parse_releases_json(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].tag_name, "v1.1.0");
        assert_eq!(parsed[0].total_downloads(), 14);
        assert_eq!(parsed[1].total_downloads(), 27);
    }
}
