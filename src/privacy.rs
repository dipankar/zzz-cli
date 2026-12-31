//! Visitor IP pseudonymisation.
//!
//! Raw IP addresses are never stored. They are used transiently for the
//! optional GeoIP lookup and then replaced by a keyed SHA-256 hash.
//!
//! The key matters: an unkeyed `sha256(ip)` (or `sha256(ip:date)`) can be
//! reversed by hashing all ~4 billion IPv4 addresses, which takes seconds.
//! Mixing in a secret key makes that brute force infeasible for anyone who
//! does not hold the key.
//!
//! The key comes from `[consent].ip_salt` in zzz.toml. If it is not set, a
//! random key is generated at startup and kept only in memory, so hashes are
//! not comparable across restarts (stronger privacy, less stable unique-visitor
//! counts).

use chrono::{NaiveDate, Utc};
use sha2::{Digest, Sha256};

use crate::config::ConsentConfig;

/// Computes pseudonymous `ip_hash` values.
#[derive(Clone)]
pub struct IpHasher {
    key: Vec<u8>,
    daily_salt: bool,
}

impl IpHasher {
    /// Build a hasher from the `[consent]` config section.
    ///
    /// Returns the hasher and `true` if the key was randomly generated
    /// (no `ip_salt` configured).
    pub fn from_config(consent: &ConsentConfig) -> (Self, bool) {
        match consent.ip_salt.as_deref().filter(|s| !s.is_empty()) {
            Some(secret) => (
                Self::new(secret.as_bytes().to_vec(), consent.daily_salt),
                false,
            ),
            None => (Self::new(random_key(), consent.daily_salt), true),
        }
    }

    pub fn new(key: Vec<u8>, daily_salt: bool) -> Self {
        Self { key, daily_salt }
    }

    /// Hash an IP address for today's date.
    pub fn hash(&self, ip: &str) -> String {
        self.hash_on(ip, Utc::now().date_naive())
    }

    /// Hash an IP address as of `date` (the date is only mixed in when the
    /// daily-rotating salt is enabled).
    pub fn hash_on(&self, ip: &str, date: NaiveDate) -> String {
        let mut hasher = Sha256::new();
        hasher.update((self.key.len() as u64).to_be_bytes());
        hasher.update(&self.key);
        if self.daily_salt {
            hasher.update(date.format("%Y-%m-%d").to_string().as_bytes());
        }
        hasher.update(b":");
        hasher.update(ip.trim().as_bytes());
        to_hex(&hasher.finalize())
    }
}

/// Lowercase hex of a digest, same output as the old `{:x}` on sha2 0.10.
fn to_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn random_key() -> Vec<u8> {
    // uuid v4 draws from the OS CSPRNG (getrandom); two of them give 244
    // random bits, which is plenty for a hashing key.
    let mut key = Vec::with_capacity(32);
    key.extend_from_slice(uuid::Uuid::new_v4().as_bytes());
    key.extend_from_slice(uuid::Uuid::new_v4().as_bytes());
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn to_hex_matches_sha256_test_vector() {
        assert_eq!(
            to_hex(&Sha256::digest(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn hash_is_not_plain_sha256_of_ip() {
        let h = IpHasher::new(b"secret".to_vec(), false);
        let mut plain = Sha256::new();
        plain.update(b"203.0.113.42");
        assert_ne!(
            h.hash_on("203.0.113.42", d("2026-01-01")),
            to_hex(&plain.finalize())
        );
    }

    #[test]
    fn daily_salt_rotates_by_date() {
        let h = IpHasher::new(b"secret".to_vec(), true);
        let a = h.hash_on("203.0.113.42", d("2026-01-01"));
        let b = h.hash_on("203.0.113.42", d("2026-01-02"));
        assert_ne!(a, b);
        assert_eq!(a, h.hash_on("203.0.113.42", d("2026-01-01")));
    }

    #[test]
    fn persistent_mode_is_stable_across_dates() {
        let h = IpHasher::new(b"secret".to_vec(), false);
        assert_eq!(
            h.hash_on("203.0.113.42", d("2026-01-01")),
            h.hash_on("203.0.113.42", d("2026-06-01"))
        );
    }

    #[test]
    fn different_keys_give_different_hashes() {
        let a = IpHasher::new(b"one".to_vec(), false).hash_on("203.0.113.42", d("2026-01-01"));
        let b = IpHasher::new(b"two".to_vec(), false).hash_on("203.0.113.42", d("2026-01-01"));
        assert_ne!(a, b);
    }

    #[test]
    fn missing_salt_generates_random_key() {
        let cfg = ConsentConfig::default();
        let (a, generated) = IpHasher::from_config(&cfg);
        let (b, _) = IpHasher::from_config(&cfg);
        assert!(generated);
        assert_ne!(a.hash("203.0.113.42"), b.hash("203.0.113.42"));
    }

    #[test]
    fn configured_salt_is_used() {
        let cfg = ConsentConfig {
            ip_salt: Some("s3cret".into()),
            ..ConsentConfig::default()
        };
        let (a, generated) = IpHasher::from_config(&cfg);
        let (b, _) = IpHasher::from_config(&cfg);
        assert!(!generated);
        assert_eq!(a.hash("203.0.113.42"), b.hash("203.0.113.42"));
    }
}
