//! Who is signed in to Claude Code and how much of the plan's limits is used.
//!
//! The limits come from Claude Code's status line: sessions the app starts carry a `statusLine`
//! in their `--settings` (see `session_state::hook_settings`) that runs `ow statusline`, which
//! saves `rate_limits` here. Claude documents two windows, the rolling five hours and the week;
//! it reports no per-model limit. The account comes from `claude auth status --json`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One limit window, as Claude Code reports it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    /// 0 to 100.
    pub used_percentage: f64,
    /// Unix seconds.
    pub resets_at: i64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Limits {
    pub five_hour: Option<Window>,
    pub seven_day: Option<Window>,
    /// When a session last reported them.
    pub at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub email: Option<String>,
    /// The plan tier when Claude names one (`max_5x`), else the subscription (`pro`).
    pub plan: Option<String>,
}

fn outerwordy_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp")).join(".outerwordy")
}

pub fn file() -> PathBuf {
    outerwordy_dir().join("usage.json")
}

/// Where the last signed-in account is remembered, so a switch is noticed across launches.
pub fn account_file() -> PathBuf {
    outerwordy_dir().join("usage-account.json")
}

/// The account seen last and since when it has been the one signed in.
#[derive(Serialize, Deserialize)]
struct Seen {
    email: Option<String>,
    since: DateTime<Utc>,
}

/// Since when `email` has been signed in. A new account starts now, so limits saved under the
/// previous one stop counting; the first account ever seen counts from the start.
pub fn signed_in_since(path: &Path, email: Option<&str>, now: DateTime<Utc>) -> DateTime<Utc> {
    let seen: Option<Seen> = fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok());
    if let Some(seen) = seen.as_ref().filter(|seen| seen.email.as_deref() == email) {
        return seen.since;
    }
    let since = if seen.is_some() { now } else { DateTime::UNIX_EPOCH };
    if let (Some(dir), Ok(text)) = (path.parent(), serde_json::to_string(&Seen { email: email.map(str::to_owned), since })) {
        let _ = fs::create_dir_all(dir).and_then(|()| fs::write(path, text));
    }
    since
}

fn window(raw: Option<&Value>) -> Option<Window> {
    let raw = raw?;
    Some(Window { used_percentage: raw.get("used_percentage")?.as_f64()?, resets_at: raw.get("resets_at")?.as_i64()? })
}

/// Reads `rate_limits` out of one status line payload; `None` before the session's first reply.
pub fn limits_from(payload: &Value, now: DateTime<Utc>) -> Option<Limits> {
    let raw = payload.get("rate_limits")?;
    let limits = Limits { five_hour: window(raw.get("five_hour")), seven_day: window(raw.get("seven_day")), at: Some(now) };
    (limits.five_hour.is_some() || limits.seven_day.is_some()).then_some(limits)
}

/// The short line the status line prints under Claude's prompt.
pub fn line(limits: &Limits) -> String {
    let part = |label: &str, w: Option<Window>| w.map(|w| format!("{label} {:.0}% used", w.used_percentage));
    [part("5h", limits.five_hour), part("week", limits.seven_day)].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// One status line call: save what it reports and return the line to print.
pub fn record(path: &Path, payload: &Value) -> crate::Result<String> {
    let Some(limits) = limits_from(payload, Utc::now()) else { return Ok(String::new()) };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // Write then rename, so the window never reads half a file.
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string(&limits)?)?;
    fs::rename(tmp, path)?;
    Ok(line(&limits))
}

/// The last saved limits, if saved after `since`, without windows that have reset since: their
/// numbers no longer hold.
pub fn load(path: &Path, since: DateTime<Utc>, now: DateTime<Utc>) -> Option<Limits> {
    let mut limits: Limits = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    if limits.at.is_none_or(|at| at < since) {
        return None;
    }
    let live = |w: Option<Window>| w.filter(|w| w.resets_at > now.timestamp());
    limits.five_hour = live(limits.five_hour);
    limits.seven_day = live(limits.seven_day);
    Some(limits)
}

pub fn account_from(json: &str) -> Option<Account> {
    let v: Value = serde_json::from_str(json).ok()?;
    if v.get("loggedIn").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    let text = |key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(Account { email: text("email"), plan: text("planTier").or_else(|| text("subscriptionType")) })
}

/// The signed-in account; `None` when Claude is missing or signed out.
pub fn account() -> Option<Account> {
    let out = Command::new("claude").args(["auth", "status", "--json"]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    account_from(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(secs: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(secs, 0).unwrap()
    }

    #[test]
    fn reads_both_windows_and_prints_them() {
        let payload = json!({ "rate_limits": { "five_hour": { "used_percentage": 23.5, "resets_at": 2000 }, "seven_day": { "used_percentage": 41.2, "resets_at": 9000 } } });
        let limits = limits_from(&payload, at(1000)).unwrap();
        assert_eq!(limits.five_hour, Some(Window { used_percentage: 23.5, resets_at: 2000 }));
        assert_eq!(line(&limits), "5h 24% used · week 41% used");
    }

    #[test]
    fn nothing_before_the_first_reply() {
        assert_eq!(limits_from(&json!({ "model": {} }), at(0)), None);
        assert_eq!(limits_from(&json!({ "rate_limits": {} }), at(0)), None);
    }

    #[test]
    fn a_reset_window_is_dropped_on_load() {
        let dir = std::env::temp_dir().join(format!("ow-usage-{}", std::process::id()));
        let path = dir.join("usage.json");
        let payload = json!({ "rate_limits": { "five_hour": { "used_percentage": 80.0, "resets_at": 2000 }, "seven_day": { "used_percentage": 10.0, "resets_at": 9000 } } });
        record(&path, &payload).unwrap();
        let saved = limits_from(&payload, at(1000)).unwrap();
        fs::write(&path, serde_json::to_string(&saved).unwrap()).unwrap();
        let limits = load(&path, at(0), at(3000)).unwrap();
        assert_eq!(limits.five_hour, None);
        assert_eq!(limits.seven_day.map(|w| w.resets_at), Some(9000));
        assert_eq!(load(&path, at(1500), at(3000)), None);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_new_account_starts_fresh() {
        let dir = std::env::temp_dir().join(format!("ow-account-{}", std::process::id()));
        let path = dir.join("usage-account.json");
        assert_eq!(signed_in_since(&path, Some("a@b.c"), at(100)), DateTime::UNIX_EPOCH);
        assert_eq!(signed_in_since(&path, Some("a@b.c"), at(200)), DateTime::UNIX_EPOCH);
        assert_eq!(signed_in_since(&path, Some("d@e.f"), at(300)), at(300));
        assert_eq!(signed_in_since(&path, Some("d@e.f"), at(400)), at(300));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn account_needs_a_login() {
        let json = r#"{"loggedIn":true,"email":"a@b.c","subscriptionType":"max","planTier":"max_5x"}"#;
        assert_eq!(account_from(json), Some(Account { email: Some("a@b.c".into()), plan: Some("max_5x".into()) }));
        assert_eq!(account_from(r#"{"loggedIn":false}"#), None);
    }
}
