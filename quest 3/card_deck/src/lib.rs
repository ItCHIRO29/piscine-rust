use rand::Rng;

#[derive(Debug,Clone,PartialEq)]

pub enum Suit {
    Heart, 
    Diamond, 
    Spade, 
    Club
}

#[derive(Debug,Clone,PartialEq)]


pub enum Rank {
    Ace, 
    King,
    Queen,
    Jack,
    Number(u8)
}

impl Suit {
    pub fn random() -> Suit {
        let mut rng = rand::thread_rng();
        let nb = rng.gen_range(1..=4);
        Suit::translate(nb)
    }

    pub fn translate(value: u8) -> Suit {
        match value  {
            1 => Suit::Heart,
            2 => Suit::Diamond,
            3 => Suit::Spade,
            4 => Suit::Club,
            0_u8 | 5_u8..=u8::MAX => todo!()
            // _ => println!("Error")
        }
    }
}

impl Rank {
    pub fn random() -> Rank {
        let mut rng = rand::thread_rng();
        let nb = rng.gen_range(1..=13);
        Rank::translate(nb)
    }

    pub fn translate(value: u8) -> Rank {
        match value {
            2..=10 => Rank::Number(value),
            1 => Rank::Ace,
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            0_u8 | 14_u8..=u8::MAX => todo!()
            // _ => println!("Error")
        }
    }
}

#[derive(Debug,Clone,PartialEq)]

pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

pub fn winner_card(card: &Card) -> bool {
    card.suit == Suit::Spade && card.rank == Rank::Ace
}


