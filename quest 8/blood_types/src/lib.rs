#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
    // Err(String),
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, PartialOrd)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

pub use std::cmp::{Ord, Ordering};

pub use std::str::FromStr;

impl FromStr for Antigen {
    type Err = String;
    // todo!()
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "A" => Ok(Antigen::A),
            "AB" => Ok(Antigen::AB),
            "B" => Ok(Antigen::B),
            "O" => Ok(Antigen::O),
            _ => Err("error poarssing bloodtype!".to_string()),
        }
    }
}
impl FromStr for RhFactor {
    type Err = String;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "-" => Ok(RhFactor::Negative),
            "+" => Ok(RhFactor::Positive),
            _ => Err("error poarssing bloodtype!".to_string()),
        }
    }
}
impl Ord for BloodType {
    // todo!()
    fn cmp(&self, other: &Self) -> Ordering {
        if self.rh_factor == other.rh_factor {
            return self.antigen.cmp(&other.antigen);
        }
        self.antigen.cmp(&other.antigen)
    }
}

impl FromStr for BloodType {
    // todo!()
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let rh_fac_str = input.get(input.len() - 1..);
        let rh_factor = rh_fac_str.unwrap().parse()?;
        let antigen = input.get(..input.len() - 1).unwrap().parse()?;
        println!("{:?}, {:?}", rh_fac_str, antigen);
        Ok(BloodType { antigen, rh_factor })
    }
    // fn from_str(input: &str) -> Result<Self, Self::Err> {
    //     // FromStr::from_str(self)
    //     let temp: Vec<char> = input.chars().collect();
    //     println!("temp => {:?}", temp);

    //     for e in temp {
    //         let x = FromStr::from_str(input);
    //         println!("x => {:?}", x);
    //         // match e {
    //         // "O+" => Ok(Self {
    //         // antigen: Antigen::O,
    //         // rh_factor: RhFactor::Positive,
    //         // }),
    //         // _ => Err("not done yet ".to_string()),
    //         // };
    //     }
    //     Ok(BloodType {
    //         antigen: Antigen::A,
    //         rh_factor: RhFactor::Positive,
    //     })
    // }
}

use std::fmt::{self, Debug};
use std::string;

impl Debug for BloodType {
    // todo!()
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.antigen)?;

        if self.rh_factor == RhFactor::Positive {
            return write!(f, "+");
        }

        write!(f, "-")
    }
}

impl BloodType {
    // pub fn can_receive_from(&self, other: &Self) -> bool {
    //     // todo!()
    //     if self.antigen != other.antigen && self.rh_factor == RhFactor::Negative {
    //         return false;
    //     } else if other.antigen == Antigen::O {
    //         return true;
    //     }
    //     other.antigen == self.antigen || self.antigen == Antigen::AB
    // }

    pub fn can_receive_from(&self, other: &Self) -> bool {
        // Antigen compatibility
        if self.antigen == Antigen::AB {
            // AB can receive from any antigen
        } else if self.antigen == Antigen::A {
            if other.antigen != Antigen::A && other.antigen != Antigen::O {
                return false;
            }
        } else if self.antigen == Antigen::B {
            if other.antigen != Antigen::B && other.antigen != Antigen::O {
                return false;
            }
        } else if self.antigen == Antigen::O {
            if other.antigen != Antigen::O {
                return false;
            }
        }

        if self.rh_factor == RhFactor::Negative && other.rh_factor == RhFactor::Positive {
            return false;
        }

        true
    }

    pub fn donors(&self) -> Vec<Self> {
        // todo!()
        let mut res = vec![];
        let mut antigens = Vec::new();

        if self.antigen == Antigen::O {
            antigens.push(Antigen::O);
        } else if self.antigen == Antigen::AB {
            antigens.push(Antigen::O);
            antigens.push(Antigen::A);
            antigens.push(Antigen::B);
            antigens.push(Antigen::AB);
        } else {
            // For A or B blood types
            antigens.push(Antigen::O);
            antigens.push(self.antigen.clone());
        }

        let rh_factors = if self.rh_factor == RhFactor::Negative {
            vec![RhFactor::Negative]
        } else {
            vec![RhFactor::Positive, RhFactor::Negative]
        };

        for rh in rh_factors {
            for antigen in &antigens {
                res.push(BloodType {
                    antigen: antigen.clone(),
                    rh_factor: rh.clone(),
                });
            }
        }

        res
    }

    pub fn recipients(&self) -> Vec<BloodType> {
        // todo!()
        let mut res: Vec<BloodType> = vec![];
        let mut antigens = Vec::new();
        let mut rh_factors = Vec::new();
        if self.rh_factor == RhFactor::Positive {
            if self.antigen == Antigen::O {
                // antigens.push(Antigen::O);
                antigens.push(Antigen::O);
                antigens.push(Antigen::A);
                antigens.push(Antigen::B);
                antigens.push(Antigen::AB);
            } else if self.antigen == Antigen::B || self.antigen == Antigen::A
            // || self.antigen == Antigen::AB
            // && self.rh_factor == RhFactor::Positive
            {
                if self.antigen == Antigen::B {
                    antigens.push(Antigen::B);
                } else {
                    antigens.push(Antigen::A);
                }
                // antigens.push(Antigen::O);
                antigens.push(Antigen::AB);
            } else {
                antigens.push(Antigen::AB);
                // rh_factors.push(RhFactor::Positive);
                // rh_factors.push(RhFactor::Negative);
                // For A or B blood types
                // antigens.push(Antigen::O);
                // antigens.push(self.antigen.clone());
            }
            rh_factors.push(RhFactor::Positive);
        } else {
            if self.antigen == Antigen::O {
                // antigens.push(Antigen::O);
                antigens.push(Antigen::O);
                antigens.push(Antigen::A);
                antigens.push(Antigen::B);
                antigens.push(Antigen::AB);
                rh_factors.push(RhFactor::Positive);
                rh_factors.push(RhFactor::Negative);
            } else if self.antigen == Antigen::B || self.antigen == Antigen::A
            // || self.antigen == Antigen::AB
            // && self.rh_factor == RhFactor::Positive
            {
                if self.antigen == Antigen::B {
                    antigens.push(Antigen::B);
                    // rh_factors.push(RhFactor::Positive);
                } else {
                    antigens.push(Antigen::A);
                }
                // antigens.push(Antigen::O);
                antigens.push(Antigen::AB);
                rh_factors.push(RhFactor::Positive);
                rh_factors.push(RhFactor::Negative);
            } else {
                antigens.push(Antigen::AB);
                rh_factors.push(RhFactor::Positive);
                rh_factors.push(RhFactor::Negative);
                // For A or B blood types
                // antigens.push(Antigen::O);
                // antigens.push(self.antigen.clone());
            }
        }

        // let rh_factors = if self.rh_factor == RhFactor::Negative {
        //     vec![RhFactor::Negative]
        // } else {
        //     vec![RhFactor::Positive, RhFactor::Negative]
        // };

        for rh in rh_factors {
            for antigen in &antigens {
                res.push(BloodType {
                    antigen: antigen.clone(),
                    rh_factor: rh.clone(),
                });
            }
        }

        res
    }
}
