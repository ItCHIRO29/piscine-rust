// pub use chrono::*;
// pub use std::{
//     collections::HashMap,
//     fmt::{Debug, Display},
// };

// #[derive(Debug, PartialEq, Eq)]
// pub struct Week(IsoWeek);

// impl Display for Week {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         write!(f, "{:?}", self.0)
//     }
// }

// pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
//     let mut commits = HashMap::new();
//     // let mut counter = 0;
//     for c in data.members() {
//         *commits.entry(c["author"]["login"].to_string()).or_insert(0) += 1;
//         // *counter += 1;
//     }
//     commits
// }

// pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
//     let mut commits = HashMap::new();
//     // let mut counter = 0;
//     for c in data.members() {
//         *commits
//             .entry(
//                 Week(
//                     DateTime::parse_from_rfc3339(&c["commit"]["author"]["date"].to_string())
//                         .unwrap()
//                         .iso_week(),
//                 )
//                 .to_string(),
//             )
//             .or_insert(0) += 1;
//         // *counter += 1;
//     }
//     commits
// }
// # Instructions:

// In this exercise you will be provided with a json file with data
// corresponding to git commits in github (extracted using the github
// rest api) your job is to extract the relevant data and place it in
// a struct called `CommitData` to get the following information:

// 1. Number of commits per author (identified by the github login)
// 2. And the number of commits per author

// Create two functions:
// fn commits_per_author(data: &Vec<CommitData>) -> HashMap<&str, u32>
// fn commits_per_date(data: &Vec<CommitData>) -> HashMap<String, u32>
// A week is represented by the a year followed by the number of the
// week for example January 1, 2020 is in week 1 of 2020 an will be
// represented by a String with the form "2020-W1"

// # Notions:
// https://docs.rs/chrono/0.4.19/chrono/#modules
// https://serde.rs/

use chrono::IsoWeek;
use chrono::prelude::*;

#[derive(Debug)]
struct Week(IsoWeek);

use std::fmt;

impl fmt::Display for Week {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

use std::collections::HashMap;

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut commits_per_author: HashMap<String, u32> = HashMap::new();
    for commit in data.members() {
        let count = commits_per_author
            .entry(commit["author"]["login"].to_string())
            .or_insert(0);
        *count += 1;
    }
    commits_per_author
}

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
    let mut commits_per_week: HashMap<String, u32> = HashMap::new();
    for commit in data.members() {
        let count = commits_per_week
            .entry(
                Week(
                    DateTime::parse_from_rfc3339(&commit["commit"]["author"]["date"].to_string())
                        .unwrap()
                        .iso_week(),
                )
                .to_string(),
            )
            .or_insert(0);
        *count += 1;
    }
    commits_per_week
}
