#[derive(Debug, PartialEq, Clone)]
pub enum Role {
    CEO,
    Manager,
    Worker,
}

impl From<&str> for Role {
    fn from(value: &str) -> Self {
        match value {
            "CEO" => return Role::CEO,
            "Manager" => return Role::Manager,
            "Normal Worker" => return Role::Worker,
            _ => {
                todo!()
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct WorkEnvironment {
    pub grade: Link,
}

pub type Link = Option<Box<Worker>>;

#[derive(Debug, Clone)]
pub struct Worker {
    pub role: Role,
    pub name: String,
    pub next: Link,
}

impl WorkEnvironment {
    pub fn new() -> Self {
        // todo!()
        WorkEnvironment { grade: None }
    }

    pub fn add_worker(&mut self, name: &str, role: &str) {
        // todo!()
        self.grade = Some(Box::new(Worker {
            role: Role::from(role),
            name: name.to_string(),
            next: self.grade.take(),
        }))
    }

    pub fn remove_worker(&mut self) -> Option<String> {
        // todo!()
        if let Some(mut val) = self.grade.take() {
            // self.grade = val;
            let temp = val.next.take();
            self.grade = temp;
            return Some(val.name);
        } else {
            return None;
        }
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
        // todo!()
        if let Some(val) = &self.grade.as_ref().take() {
            //println!("role = {:?}", val.role);
            return Some((val.name.clone(), val.role.clone()));
        } else {
            return None;
        }
    }
}
// #[derive(Debug)]
// #[allow(dead_code)]
// pub struct WorkEnvironment {
//     pub grade: Link,
// }

// pub type Link = Option<Box<Worker>>;

// #[derive(Debug, Clone)]
// pub struct Worker {
//     pub role: Role,
//     pub name: String,
//     pub next: Link,
// }

// impl WorkEnvironment {
//     pub fn new() -> WorkEnvironment {
//         WorkEnvironment { grade: None }
//     }
//     pub fn add_worker(&mut self, role: &str, name: &str) {
//         // todo!()
//         // println!("self ==> {:?}", self);
//         let new_worker = Worker {
//             role: Role::from(role),
//             name: name.to_string(),
//             next: self.grade.take(),
//         };
//         self.grade = Some(Box::new(new_worker));
//     }
//     pub fn remove_worker(&mut self) -> Option<String> {
//         // todo!();
//         if let Some(mut val) = self.grade.take() {
//             let t = val.next.take();
//             self.grade = t;
//             //println!("val ; {:?}   ", val);
//             Some(val.name)
//         } else {
//             None
//         }
//     }
//     pub fn last_worker(&self) -> Option<(String, Role)> {
//         if let Some(val) = self.grade.as_ref().take() {
//             // println!("garde next ==> {:?}", val.name);
//             return Some((val.name.clone(), val.role.clone()));
//         } else {
//             return None;
//         }
//         // None
//     }
// }
