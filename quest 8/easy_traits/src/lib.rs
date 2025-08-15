#[derive(Clone)]
pub struct StringValue {
    pub value: String,
}

pub trait AppendStr {
    fn append_str(&mut self, str_to_append: String) -> Self;

    fn append_number(&mut self, nb_to_append: f64) -> Self;

    fn remove_punctuation_marks(&mut self) -> Self;
}

impl AppendStr for StringValue {
    fn append_str(&mut self, str_to_append: String) -> Self {
        // todo!()
        let temp = &mut self.value;
        temp.push_str(&str_to_append);
        StringValue {
            value: temp.to_string(),
        }
    }
    fn append_number(&mut self, nb_to_append: f64) -> Self {
        // todo!()
        let temp = &mut self.value;
        temp.push_str(&nb_to_append.to_string());
        StringValue {
            value: temp.to_string(),
        }
    }
    fn remove_punctuation_marks(&mut self) -> Self {
        let modif: Vec<char> = self
            .value
            .chars()
            .filter(|c| !c.is_ascii_punctuation() || *c == '-')
            .collect();
        self.value = modif.iter().collect();
        self.clone()
    }
}
