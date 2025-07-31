use std::{collections::HashMap, num::ParseFloatError};

pub struct Flag {
    // expected public fields
    pub short_hand: String,
    pub long_hand: String,
    pub desc: String,
}

impl <'a> Flag {
    pub fn opt_flag(name: &'a str, d: &'a str) -> Self {
        // todo!()
        Flag {
            short_hand: "-".to_string() + &name.chars().collect::<Vec<_>>()[0].to_string(),
            long_hand: "--".to_string() + &name.to_string(),
            desc: d.to_string(),
        }
    }
}

pub type Callback = fn(&str, &str) -> Result<String, ParseFloatError>;

pub struct FlagsHandler {
    pub flags: HashMap<String, Callback>,
}

impl FlagsHandler {
    pub fn add_flag(&mut self, flag: Flag, func: Callback) {
        // todo!()
        self.flags.insert(flag.short_hand, func);
        self.flags.insert(flag.long_hand, func);
    }

    pub fn exec_func(&self, input: &str, argv: &[&str]) -> Result<String, String> {
        // todo!()
        let mut res: Result<String, ParseFloatError> = Ok("".to_string());
        for fun in self.flags.keys() {
            if input == fun {
                if let Some(val) = self.flags.get(input) {
                    for _i in 0..argv.len() {
                        res = val(argv[0], argv[1]);
                    }
                }
            } else {
                //todo!()
                //unreachable!();
            }
        }
        match res {
            Ok(val) => Ok(val),
            Err(val) => Err(val.to_string()),
        }
    }
}

pub fn div(a: &str, b: &str) -> Result<String, ParseFloatError> {
    // todo!()
    let x: f64 = a.parse()?;
    let y: f64 = b.parse()?;
    let res = x / y;
    Ok(res.to_string())
}

pub fn rem(a: &str, b: &str) -> Result<String, ParseFloatError> {
    // todo!()
    let x: f64 = a.parse()?;
    let y: f64 = b.parse()?;
    let res = x % y;
    Ok(res.to_string())
}
