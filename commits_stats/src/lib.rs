pub use chrono::*;
// pub use json::*;
pub use std::{
    collections::HashMap,
    fmt::{Debug, Display},
};

#[derive(Debug, PartialEq, Eq)]
pub struct Week(IsoWeek);

impl Display for Week {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut commits = HashMap::new();
    // let mut counter = 0;
    for c in data.members() {
        *commits.entry(c["author"]["login"].to_string()).or_insert(0) += 1;
        // *counter += 1;
    }
    commits
}

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut commits = HashMap::new();
    // let mut counter = 0;
    for c in data.members() {
        *commits
            .entry(
                Week(
                    DateTime::parse_from_rfc3339(&c["commit"]["author"]["date"].to_string())
                        .unwrap()
                        .iso_week(),
                )
                .to_string(),
            )
            .or_insert(0) += 1;
        // *counter += 1;
    }
    commits
}
