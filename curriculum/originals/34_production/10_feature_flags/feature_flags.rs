// feature_flags: Project: feature flags
//
// With feature flags new code goes to production switched off. Then you turn it
// on for your own team, for 1 % of the users, for 50 %, for everybody. If
// something breaks, you turn it off within seconds, without a new release.
//
// The flags are in a TOML file:
//
//     [new_checkout]
//     enabled = true               # false: off for everybody, no exceptions
//     rollout = 25                 # percent of the users, default 0
//     countries = ["DE", "FR"]     # rollout only there, default: everywhere
//     allow = ["anna"]             # always on, in every country
//
// The percentage must be stable. The same user sees the same thing on every
// page and every server, and going from 25 to 50 only adds users. So we don't
// throw dice. We put each user into one of 100 buckets with a hash of the flag
// name and the user id, and the flag is on if the bucket is below `rollout`.
// The flag name is part of the hash, or else the same people would get all
// risky features first.
//
// YOUR TASK: write the parts that are missing. Suggested order: `parse`,
// `bucket`, `is_enabled`, and then `FlagStore`, which many threads use and
// which can load a new file while the service runs.
//
// Check it:  cargo run -- check feature_flags
// Stuck?     cargo run -- hint feature_flags

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;

/// One flag. Unknown fields are an error: a typo like `enabeld` must not be
/// ignored. `enabled` is required.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Flag {
    pub enabled: bool,
    pub rollout: u8,
    pub countries: Vec<String>,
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
        todo!("parse {text}")
    }

    /// Is the feature on for this user? Unknown flags are off.
    pub fn is_enabled(&self, name: &str, user: &User) -> bool {
        todo!(
            "decide {name} for {} from {} with {:?}",
            user.id,
            user.country,
            self.flags
        )
    }
}

/// The bucket of a user, from 0 to 99: the first four bytes of the SHA-256 of
/// "flag:user" as a big-endian number, modulo 100. Services in other languages
/// calculate the same, so the recipe is fixed.
pub fn bucket(flag: &str, user: &str) -> u8 {
    todo!("hash {flag}:{user}")
}

/// The current flags of a running service, shared by all threads.
#[derive(Default)]
pub struct FlagStore {
    // TODO: what do you need here?
}

impl FlagStore {
    /// The flags of this moment. Take one snapshot per request: then a reload
    /// can't change a flag in the middle of it.
    pub fn snapshot(&self) -> Arc<Flags> {
        todo!("return the current flags")
    }

    /// Replaces all flags. If the text is broken, the old ones stay.
    pub fn reload(&self, text: &str) -> Result<(), String> {
        todo!("replace the flags with {text}")
    }
}
