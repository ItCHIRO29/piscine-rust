pub mod mobs;
pub use mobs::*;
use std::collections::{HashMap, HashSet};

fn main() {
    let boss1 = Boss::new("Don Vito", 65);
    let boss2 = Boss::new("Tony", 55);

    let mut mob1 = Mob {
        name: "Corleone".to_string(),
        boss: boss1,
        members: HashMap::new(),
        cities: HashSet::new(),
        wealth: 1000,
    };

    let mut mob2 = Mob {
        name: "Soprano".to_string(),
        boss: boss2,
        members: HashMap::new(),
        cities: HashSet::new(),
        wealth: 500,
    };

    // Recruit members
    mob1.recruit(("Luca", 30));
    mob1.recruit(("Rocco", 40));
    mob2.recruit(("Paulie", 25));
    mob2.recruit(("Silvio", 35));

    // Promote a member
    if let Some(member) = mob1.members.get_mut("Luca") {
        member.get_promotion(); // Associate -> Soldier
        member.get_promotion(); // Soldier -> Caporegime
    }

    // Steal from another mob
    mob1.steal(&mut mob2, 200);

    // Attempt to conquer city
    mob1.conquer_city(&[&mob2], "New York".to_string());

    // Mob attack
    mob1.attack(&mut mob2);

    // Print result
    println!("Mob1 (Corleone): {:?}", mob1);
    println!("Mob2 (Soprano): {:?}", mob2);
}
