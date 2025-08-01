use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
pub mod boss;
pub mod members;

pub use boss::Boss;
pub use members::{Member, Role};

#[derive(Debug, PartialEq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn recruit(&mut self, member_info: (&str, u32)) {
        let mem = Member {
            role: Role::Associate,
            age: member_info.1,
        };
        self.members.insert(member_info.0.to_string(), mem);
    }
    pub fn attack(&mut self, other: &mut Mob) {
        fn score(members: &HashMap<String, Member>) -> u32 {
            members
                .values()
                .map(|m| match m.role {
                    Role::Underboss => 4,
                    Role::Caporegime => 3,
                    Role::Soldier => 2,
                    Role::Associate => 1,
                })
                .sum()
        }

        let my_score = score(&self.members);
        let other_score = score(&other.members);

        // Clone names early to avoid borrowing problems later
        let self_name = self.name.clone();
        let other_name = other.name.clone();

        // Determine loser & winner (attacker loses ties)
        let (loser_name, _winner_name) = match my_score.cmp(&other_score) {
            Ordering::Less | Ordering::Equal => (self_name, other_name),
            Ordering::Greater => (other_name, self_name),
        };

        // Now get mutable references to loser and winner mobs:
        // Compare names and pick mutable refs accordingly
        let (loser, winner) = if loser_name == self.name {
            (self, other)
        } else {
            (other, self)
        };

        if loser.members.is_empty() {
            return;
        }

        // Remove youngest member(s)
        let youngest_age = loser.members.values().map(|m| m.age).min().unwrap();
        let to_remove: Vec<String> = loser
            .members
            .iter()
            .filter(|(_, m)| m.age == youngest_age)
            .map(|(name, _)| name.clone())
            .collect();

        for name in to_remove {
            loser.members.remove(&name);
        }

        // If loser out of members, winner takes cities and wealth
        if loser.members.is_empty() {
            for city in loser.cities.drain() {
                winner.cities.insert(city);
            }
            winner.wealth += loser.wealth;
            loser.wealth = 0;
        }
    }

    // pub fn attack(&mut self, other: &mut Mob) {
    //     fn score(members: &HashMap<String, Member>) -> u32 {
    //         let mut res = 0;
    //         for member in members.values() {
    //             match member.role {
    //                 Role::Underboss => res += 4,
    //                 Role::Caporegime => res += 3,
    //                 Role::Soldier => res += 2,
    //                 Role::Associate => res += 1,
    //                 _ => res += 0,
    //             }
    //         }
    //         res
    //     }
    //     let my_score = score(&self.members);
    //     let other_score = score(&other.members);
    //     let winner = my_score.cmp(&other_score);
    //     println!("winner = {:?}", winner);
    //     let mut loser: &mut Mob;
    //     let loser_members: &mut HashMap<String, Member>;

    //     match my_score.cmp(&other_score) {
    //         Ordering::Less => {
    //             loser = self;
    //             loser_members = &mut self.members;
    //         }
    //         Ordering::Greater => {
    //             loser = other;
    //             loser_members = &mut other.members;
    //         }
    //         Ordering::Equal => {
    //             loser = self;
    //             loser_members = &mut self.members;
    //         }
    //     }
    //     if loser_members.is_empty() {
    //         return;
    //     }
    //     let young = loser_members.values().map(|m| m.age).min().unwrap();
    //     let remove_member: Vec<String> = loser_members
    //         .iter()
    //         .filter(|(_, m)| m.age == young)
    //         .map(|(name, _)| name.clone())
    //         .collect();
    //     for name in remove_member {
    //         loser_members.remove(&name);
    //     }
    //     if loser_members.is_empty() {
    //         let winner;
    //         // let mut loser: &mut Mob;
    //         // let name = self.name.clone();
    //         let loser_name = if my_score <= other_score {
    //             self.name.clone()
    //         } else {
    //             other.name.clone()
    //         };

    //         if loser.name == self.name {
    //             winner = other;
    //             loser = self;
    //         } else {
    //             loser = other;
    //             winner = self;
    //         }

    //         // let (winner, loser_ref) = if loser.name == self.name {
    //         //     (other, loser)
    //         // } else {
    //         //     (self, loser)
    //         // };

    //         for city in loser.cities.iter() {
    //             winner.cities.insert(city.clone());
    //         }

    //         winner.wealth += loser.wealth;
    //         loser.wealth = 0;
    //     }
    // }

    pub fn steal(&mut self, target: &mut Mob, value: u64) {
        let stolen = value.min(target.wealth);
        target.wealth -= stolen;
        self.wealth += stolen;
    }

    pub fn conquer_city(&mut self, other: &[&Mob], city: String) {
        if other.iter().any(|mob| mob.cities.contains(&city)) {
            return;
        }
        self.cities.insert(city);
    }
}
