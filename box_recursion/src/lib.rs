#[derive(Debug, PartialEq)]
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
            _ => todo!(),
        }
    }
}

#[derive(Debug)]
pub struct WorkEnvironment {
    pub grade: Link,
}

pub type Link = Option<Box<Worker>>;

#[derive(Debug)]
pub struct Worker {
    pub role: String,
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
            role: role.to_string(),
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
            return None
        }
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
        // todo!()
        if let Some(val) = &self.grade.as_ref().take() {
            //println!("role = {:?}", val.role);
            return Some((val.name.clone(), Role::from(val.role.as_str())));
        } else {
            return None;
        }
    }
}
