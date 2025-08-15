#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Person<'a> {
    pub name: &'a str,
    pub age: u8,
}

impl<'a> Person<'a> {
    pub fn new(name: &'a str) -> Person<'a> {
        Person { age: 0, name }
    }
}
