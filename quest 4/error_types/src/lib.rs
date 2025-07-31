pub use chrono::Utc;

// this will be the structure that wil handle the errors
#[derive(Debug, Eq, PartialEq)]
pub struct FormError {
    pub form_values: (&'static str, String),
    pub date: String,
    pub err: &'static str,
}

impl FormError {
    pub fn new(field_name: &'static str, field_value: String, err: &'static str) -> Self {
        // todo!()
        let time_now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        Self {
            form_values: (field_name, field_value),
            date: time_now,
            err: err,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]

pub struct Form {
    pub name: String,
    pub password: String,
}

impl Form {
    pub fn validate(&self) -> Result<(), FormError> {
        // todo!()
        let mut alphabetic = false;
        let mut num = false;
        let mut character = false;
        for c in self.password.chars() {
            if c.is_alphabetic() {
                alphabetic = true;
            } else if c.is_digit(10) {
                num = true;
            } else {
                character = true;
            }
            if alphabetic && num && character {
                break;
            }
        }
        //Err
        if self.name.is_empty() {
            return Err(FormError::new(
                "name",
                self.name.clone(),
                "Username is empty",
            ));
        } else if self.password.len() < 8 {
            return Err(FormError::new(
                "password",
                self.password.clone(),
                "Password should be at least 8 characters long",
            ));
        }
        if !(alphabetic && num && character) {
            return Err(FormError::new(
                "password",
                self.password.clone(),
                "Password should be a combination of ASCII numbers, letters and symbols",
            ));
        }
        Ok(())
    }
}


