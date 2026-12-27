// feature_flags: Project: feature flags (one possible solution)

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::RwLock;

/// One flag. Unknown fields are an error: a typo like `enabeld` must not be
/// ignored. `enabled` is required.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flag {
    pub enabled: bool,
    #[serde(default)]
    pub rollout: u8,
    /// Empty means everywhere.
    #[serde(default)]
    pub countries: Vec<String>,
    #[serde(default)]
    pub allow: Vec<String>,
}

pub struct User<'a> {
    pub id: &'a str,
    pub country: &'a str,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Flags {
    flags: HashMap<String, Flag>,
}

impl Flags {
    /// Reads the TOML text. A rollout above 100 is an error that names the flag.
    pub fn parse(text: &str) -> Result<Flags, String> {
        let flags: HashMap<String, Flag> = toml::from_str(text).map_err(|e| e.to_string())?;
        for (name, flag) in &flags {
            if flag.rollout > 100 {
                return Err(format!(
                    "{name}: a rollout of {} % is not possible",
                    flag.rollout
                ));
            }
        }
        Ok(Flags { flags })
    }

    /// Is the feature on for this user? Unknown flags are off.
    pub fn is_enabled(&self, name: &str, user: &User) -> bool {
        let Some(flag) = self.flags.get(name) else {
            return false; // old code may ask for a flag that was removed
        };
        if !flag.enabled {
            return false; // first of all: the kill switch has no exceptions
        }
        let in_country =
            flag.countries.is_empty() || flag.countries.iter().any(|c| c == user.country);
        flag.allow.iter().any(|id| id == user.id)
            || in_country && bucket(name, user.id) < flag.rollout
    }
}

/// The bucket of a user, from 0 to 99: the first four bytes of the SHA-256 of
/// "flag:user" as a big-endian number, modulo 100. Services in other languages
/// calculate the same, so the recipe is fixed.
pub fn bucket(flag: &str, user: &str) -> u8 {
    let hash = Sha256::digest(format!("{flag}:{user}"));
    let number = u32::from_be_bytes([hash[0], hash[1], hash[2], hash[3]]);
    (number % 100) as u8
}

/// The current flags of a running service, shared by all threads.
#[derive(Default)]
pub struct FlagStore {
    // The lock protects only the pointer, so it is held for a moment.
    current: RwLock<Arc<Flags>>,
}

impl FlagStore {
    /// The flags of this moment. Take one snapshot per request: then a reload
    /// can't change a flag in the middle of it.
    pub fn snapshot(&self) -> Arc<Flags> {
        self.current.read().unwrap().clone()
    }

    /// Replaces all flags. If the text is broken, the old ones stay.
    pub fn reload(&self, text: &str) -> Result<(), String> {
        let new = Arc::new(Flags::parse(text)?);
        *self.current.write().unwrap() = new;
        Ok(())
    }
}
