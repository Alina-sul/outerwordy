//! Small on-disk cache for things fetched from GitHub, so the field opens instantly and the
//! network is asked at most every few minutes.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use chrono::{DateTime, Duration, Utc};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Entry {
    at: DateTime<Utc>,
    value: serde_json::Value,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Cache {
    #[serde(default)]
    entries: HashMap<String, Entry>,
}

impl Cache {
    fn path() -> PathBuf {
        crate::Config::path().with_file_name("cache.json")
    }

    pub fn load() -> Cache {
        fs::read_to_string(Self::path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string(self) {
            let _ = fs::create_dir_all(Self::path().parent().unwrap());
            let _ = fs::write(Self::path(), text);
        }
    }

    /// The cached value if younger than `max_age`.
    pub fn get<T: DeserializeOwned>(&self, key: &str, max_age: Duration) -> Option<T> {
        let e = self.entries.get(key)?;
        if Utc::now() - e.at > max_age {
            return None;
        }
        serde_json::from_value(e.value.clone()).ok()
    }

    /// The cached value at any age, for when the network is down.
    pub fn get_stale<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_value(self.entries.get(key)?.value.clone()).ok()
    }

    pub fn put<T: Serialize>(&mut self, key: &str, value: &T) {
        if let Ok(value) = serde_json::to_value(value) {
            self.entries.insert(key.to_owned(), Entry { at: Utc::now(), value });
        }
    }
}
