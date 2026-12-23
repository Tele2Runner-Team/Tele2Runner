// Tele2Runner 1.1.0-closed-beta.1 — Pure-Rust Integrity & Checksum Engine
// Implements standard FIPS 180-4 SHA-256 and IEEE 802.3 CRC-32 with zero external crates.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Streaming pure-Rust SHA-256 hasher (FIPS 180-4).
#[derive(Clone, Debug)]
pub struct Sha256 {
    state: [u32; 8],
    bit_len: u64,
    buffer: [u8; 64],
    buffer_len: usize,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
            ],
            bit_len: 0,
            buffer: [0u8; 64],
            buffer_len: 0,
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        let mut offset = 0usize;
        self.bit_len = self.bit_len.wrapping_add((data.len() as u64).wrapping_mul(8));

        if self.buffer_len > 0 {
            let take = (64 - self.buffer_len).min(data.len());
            self.buffer[self.buffer_len..self.buffer_len + take].copy_from_slice(&data[..take]);
            self.buffer_len += take;
            offset += take;
            if self.buffer_len == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffer_len = 0;
            }
        }

        while offset + 64 <= data.len() {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[offset..offset + 64]);
            self.compress(&block);
            offset += 64;
        }

        let rem = data.len() - offset;
        if rem > 0 {
            self.buffer[..rem].copy_from_slice(&data[offset..]);
            self.buffer_len = rem;
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        self.buffer[self.buffer_len] = 0x80;
        self.buffer_len += 1;

        if self.buffer_len > 56 {
            for b in &mut self.buffer[self.buffer_len..64] {
                *b = 0;
            }
            let block = self.buffer;
            self.compress(&block);
            self.buffer_len = 0;
        }

        for b in &mut self.buffer[self.buffer_len..56] {
            *b = 0;
        }
        self.buffer[56..64].copy_from_slice(&self.bit_len.to_be_bytes());
        let final_block = self.buffer;
        self.compress(&final_block);

        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..(i + 1) * 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    pub fn finalize_hex(self) -> String {
        to_hex(&self.finalize())
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }

        let mut a = self.state[0];
        let mut b = self.state[1];
        let mut c = self.state[2];
        let mut d = self.state[3];
        let mut e = self.state[4];
        let mut f = self.state[5];
        let mut g = self.state[6];
        let mut h = self.state[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA256_K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }
}

pub fn sha256_bytes(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize_hex()
}

/// Pure-Rust IEEE 802.3 CRC-32 checksum calculator.
pub struct Crc32 {
    crc: u32,
}

impl Default for Crc32 {
    fn default() -> Self {
        Self::new()
    }
}

impl Crc32 {
    pub fn new() -> Self {
        Self { crc: 0xffff_ffff }
    }

    pub fn update(&mut self, data: &[u8]) {
        for &byte in data {
            self.crc ^= byte as u32;
            for _ in 0..8 {
                let mask = (self.crc & 1).wrapping_neg();
                self.crc = (self.crc >> 1) ^ (0xedb8_8320 & mask);
            }
        }
    }

    pub fn finalize(self) -> u32 {
        !self.crc
    }
}

pub fn crc32_bytes(data: &[u8]) -> u32 {
    let mut c = Crc32::new();
    c.update(data);
    c.finalize()
}

pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Checksum metadata for a single file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChecksum {
    pub rel_path: String,
    pub size_bytes: u64,
    pub crc32: u32,
    pub sha256: String,
}

impl FileChecksum {
    pub fn from_file(root: &Path, path: &Path) -> io::Result<Self> {
        let mut f = File::open(path)?;
        let mut buf = [0u8; 16 * 1024];
        let mut sha = Sha256::new();
        let mut crc = Crc32::new();
        let mut size_bytes = 0u64;
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            sha.update(&buf[..n]);
            crc.update(&buf[..n]);
            size_bytes += n as u64;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        Ok(Self {
            rel_path: rel,
            size_bytes,
            crc32: crc.finalize(),
            sha256: sha.finalize_hex(),
        })
    }
}

/// Collection of checksums for a directory snapshot.
#[derive(Clone, Debug, Default)]
pub struct IntegrityManifest {
    pub entries: BTreeMap<String, FileChecksum>,
}

impl IntegrityManifest {
    pub fn scan_dir(root: &Path, max_files: usize) -> io::Result<Self> {
        let mut manifest = Self::default();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            if manifest.entries.len() >= max_files {
                break;
            }
            let Ok(rd) = fs::read_dir(&dir) else { continue };
            for entry in rd.flatten() {
                if manifest.entries.len() >= max_files {
                    break;
                }
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.is_file() {
                    if let Ok(fc) = FileChecksum::from_file(root, &p) {
                        manifest.entries.insert(fc.rel_path.clone(), fc);
                    }
                }
            }
        }
        Ok(manifest)
    }

    pub fn diff(&self, other: &IntegrityManifest) -> ManifestDiff {
        let mut diff = ManifestDiff::default();
        for (k, v) in &other.entries {
            match self.entries.get(k) {
                None => diff.added.push(k.clone()),
                Some(old) if old.sha256 != v.sha256 => diff.modified.push(k.clone()),
                Some(_) => diff.unchanged.push(k.clone()),
            }
        }
        for k in self.entries.keys() {
            if !other.entries.contains_key(k) {
                diff.removed.push(k.clone());
            }
        }
        diff
    }

    pub fn to_json(&self) -> String {
        let mut out = String::from("{\n  \"files\": [\n");
        let len = self.entries.len();
        for (i, fc) in self.entries.values().enumerate() {
            let comma = if i + 1 < len { "," } else { "" };
            out.push_str(&format!(
                "    {{\"path\":\"{}\",\"size\":{},\"crc32\":\"{:08x}\",\"sha256\":\"{}\"}}{}\n",
                fc.rel_path.replace('"', "\\\""),
                fc.size_bytes,
                fc.crc32,
                fc.sha256,
                comma
            ));
        }
        out.push_str("  ]\n}");
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct ManifestDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub modified: Vec<String>,
    pub unchanged: Vec<String>,
}

/// Runs an internal cryptographic self-test for the `--verify` CLI flag.
pub fn run_self_test() -> String {
    let empty_sha = sha256_bytes(b"");
    let abc_sha = sha256_bytes(b"abc");
    let crc_val = crc32_bytes(b"123456789");

    let empty_ok = empty_sha == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let abc_ok = abc_sha == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let crc_ok = crc_val == 0xcbf43926;

    format!(
        "Tele2Runner 1.1.0-closed-beta.1 — Pure-Rust Integrity Self-Test\n\n\
         SHA-256(\"\")      : {} [{}]\n\
         SHA-256(\"abc\")   : {} [{}]\n\
         CRC-32(\"123456789\"): {:08x} [{}]\n\n\
         Overall: {}\n",
        empty_sha,
        if empty_ok { "PASS" } else { "FAIL" },
        abc_sha,
        if abc_ok { "PASS" } else { "FAIL" },
        crc_val,
        if crc_ok { "PASS" } else { "FAIL" },
        if empty_ok && abc_ok && crc_ok { "ALL CHECKS PASSED" } else { "FAILED" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_vectors() {
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn test_crc32_vector() {
        assert_eq!(crc32_bytes(b"123456789"), 0xcbf43926);
    }
}
