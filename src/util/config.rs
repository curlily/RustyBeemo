use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::Error;

const CONFIG_PATH: &str = "config.json";
const TEMP_PATH: &str = "config.json.tmp";

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Voice notifications, join-to-create and on-join roles only run if this is true
    pub events_enabled: bool,
    pub activity: Option<SavedActivity>,
    pub dm_access: Option<DmAccess>,
    pub guilds: BTreeMap<u64, GuildConfig>,
    pub polls: Vec<Poll>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SavedActivity {
    pub kind: String,
    pub text: String,
}

/// Only members of `guild_id` who have `role_id` may use /dm
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct DmAccess {
    pub guild_id: u64,
    pub role_id: u64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GuildConfig {
    pub join_to_create_channel: Option<u64>,
    pub on_join_role: Option<u64>,
    /// Temporary voice channel -> owner
    pub temporary_channels: BTreeMap<u64, u64>,
    pub voice_subscribers: BTreeSet<u64>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Poll {
    pub id: u64,
    pub guild_id: u64,
    pub author_id: u64,
    pub title: String,
    pub choices: Vec<PollChoice>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PollChoice {
    pub name: String,
    pub voters: BTreeSet<u64>,
}

pub struct ConfigStore(Mutex<Config>);

impl ConfigStore {
    /// A missing file yields the defaults. A broken one is an error, so it never gets overwritten.
    pub fn load() -> Result<Self, Error> {
        let config = match fs::read_to_string(CONFIG_PATH) {
            Ok(text) => serde_json::from_str(&text)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self(Mutex::new(config)))
    }

    pub fn read<T>(&self, f: impl FnOnce(&Config) -> T) -> T {
        f(&self.0.lock().unwrap())
    }

    /// Applies the change only if it could be saved
    pub fn update<T>(&self, f: impl FnOnce(&mut Config) -> T) -> Result<T, Error> {
        let mut current = self.0.lock().unwrap();
        let mut changed = current.clone();
        let result = f(&mut changed);
        fs::write(TEMP_PATH, serde_json::to_string_pretty(&changed)?)?;
        fs::rename(TEMP_PATH, CONFIG_PATH)?;
        *current = changed;
        Ok(result)
    }
}
