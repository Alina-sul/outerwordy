//! The account and plan limits the Sessions rail shows.

use chrono::Utc;
use ow_core::usage::{self, Account, Limits};
use serde::Serialize;

#[derive(Serialize)]
pub struct UsageView {
    account: Option<Account>,
    limits: Option<Limits>,
}

/// Who is signed in to Claude Code and the last limits a session reported.
#[tauri::command(async)]
pub fn usage_read() -> UsageView {
    UsageView { account: usage::account(), limits: usage::load(&usage::file(), Utc::now()) }
}
