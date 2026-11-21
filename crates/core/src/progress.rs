//! What a person's moves add up to: XP, level and streak. Derived from the move files every
//! time, never stored, so it cannot drift and both people can compute each other's.

use chrono::{DateTime, Duration, Local, NaiveDate, Utc};
use serde::Serialize;

use crate::model::{Move, MoveState};

/// XP needed per level. Flat on purpose: the next level is always about a week away.
pub const XP_PER_LEVEL: u32 = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    pub login: String,
    pub xp: u32,
    pub level: u32,
    /// XP inside the current level, 0 to `XP_PER_LEVEL - 1`.
    pub into_level: u32,
    /// Days in a row with at least one finished move. A day without one today does not break it.
    pub streak: u32,
    pub done_today: u32,
    /// Finished moves per day for the last seven days, oldest first, today last.
    pub week: Vec<u32>,
}

/// The local calendar day a moment falls on.
pub fn local_day(at: DateTime<Utc>) -> NaiveDate {
    at.with_timezone(&Local).date_naive()
}

/// `day_of` turns a timestamp into a calendar day; the app passes `local_day`.
pub fn standing(moves: &[Move], login: &str, today: NaiveDate, day_of: impl Fn(DateTime<Utc>) -> NaiveDate) -> Standing {
    let mine = moves.iter().filter(|m| !m.dropped);
    let mut xp = 0;
    let mut days: Vec<NaiveDate> = Vec::new();
    for m in mine {
        match m.state {
            MoveState::Done if m.done_by.as_deref() == Some(login) => {
                xp += m.size.xp();
                days.extend(m.done_at.map(&day_of));
            }
            // Started and left: half now, the rest when it is finished.
            MoveState::Back if m.by.as_deref() == Some(login) => xp += m.size.xp() / 2,
            _ => {}
        }
    }
    let on = |d: NaiveDate| days.iter().filter(|x| **x == d).count() as u32;
    let mut streak = 0;
    // Today counts once it has a move; until then the streak is whatever ended yesterday.
    let mut day = if on(today) > 0 { today } else { today - Duration::days(1) };
    while on(day) > 0 {
        streak += 1;
        day -= Duration::days(1);
    }
    Standing {
        login: login.to_owned(),
        xp,
        level: xp / XP_PER_LEVEL,
        into_level: xp % XP_PER_LEVEL,
        streak,
        done_today: on(today),
        week: (0..7).rev().map(|back| on(today - Duration::days(back))).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn mv(state: &str, size: &str, who: &str, day: Option<&str>) -> Move {
        let at = day.map(|d| format!("{d}T12:00:00Z"));
        serde_json::from_value(json!({
            "id": "m", "text": "T", "state": state, "size": size, "by": who, "doneBy": who, "doneAt": at,
            "createdAt": "2026-11-01T09:00:00Z", "createdBy": who, "updatedAt": "2026-11-01T09:00:00Z"
        }))
        .unwrap()
    }

    fn utc_day(at: DateTime<Utc>) -> NaiveDate {
        at.date_naive()
    }

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn xp_comes_from_size_and_half_from_a_move_left_unfinished() {
        let moves = vec![mv("done", "L", "alina", Some("2026-11-21")), mv("done", "S", "alina", Some("2026-11-21")), mv("back", "M", "alina", None), mv("done", "L", "dor", Some("2026-11-21")), mv("todo", "L", "alina", None)];
        let s = standing(&moves, "alina", day("2026-11-21"), utc_day);
        assert_eq!((s.xp, s.level, s.into_level, s.done_today), (72, 0, 72, 2));
    }

    #[test]
    fn a_streak_survives_a_day_that_has_not_started_yet() {
        let moves = vec![mv("done", "S", "alina", Some("2026-11-19")), mv("done", "S", "alina", Some("2026-11-20"))];
        assert_eq!(standing(&moves, "alina", day("2026-11-21"), utc_day).streak, 2, "nothing done today yet");
        assert_eq!(standing(&moves, "alina", day("2026-11-22"), utc_day).streak, 0, "a whole day missed");
        let with_today = [moves, vec![mv("done", "S", "alina", Some("2026-11-21"))]].concat();
        let s = standing(&with_today, "alina", day("2026-11-21"), utc_day);
        assert_eq!((s.streak, s.week), (3, vec![0, 0, 0, 0, 1, 1, 1]));
    }
}
