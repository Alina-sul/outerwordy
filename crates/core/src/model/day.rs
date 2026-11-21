//! One person's run for one day, stored as `days/<login>/<date>.json`. Only that person writes
//! it, so it can never conflict; the other person reads it to see their day.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// How much time the day has. Decides how many moves a run may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Budget {
    Quick,
    #[default]
    Half,
    Full,
}

impl Budget {
    /// The most moves a run of this size holds. Short on purpose: a run is not a backlog.
    pub fn cap(self) -> usize {
        match self {
            Budget::Quick => 3,
            Budget::Half => 5,
            Budget::Full => 7,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MoveRef {
    pub project: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayRun {
    pub login: String,
    pub date: NaiveDate,
    #[serde(default)]
    pub budget: Budget,
    /// The projects picked for the day, in the order they were ranked.
    #[serde(default)]
    pub projects: Vec<String>,
    /// The run itself, in order.
    #[serde(default)]
    pub moves: Vec<MoveRef>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budgets_cap_the_run() {
        assert_eq!([Budget::Quick.cap(), Budget::Half.cap(), Budget::Full.cap()], [3, 5, 7]);
    }

    #[test]
    fn a_minimal_file_reads_with_defaults() {
        let run: DayRun = serde_json::from_str(r#"{"login":"dor","date":"2026-11-21","updatedAt":"2026-11-21T08:00:00Z"}"#).unwrap();
        assert_eq!((run.budget, run.moves.len()), (Budget::Half, 0));
    }
}
