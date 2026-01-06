use serde::{Deserialize, Serialize};
use std::{
    fmt::{self, Display, Formatter},
};
use rand::{Rng, SeedableRng};


pub enum HackDice {
    D1,
    D4,
    D6,
    D8,
    D10,
    D12,
}

impl HackDice {
    #[allow(dead_code)]
    pub fn get_dice_level(self) -> i32 {
        match self {
            HackDice::D1 => 1,
            HackDice::D4 => 2,
            HackDice::D6 => 3,
            HackDice::D8 => 4,
            HackDice::D10 => 5,
            HackDice::D12 => 6,
        }
    }
    pub fn from_level(value: i32) -> HackDice {
        match value {
            1 => HackDice::D1,
            2 => HackDice::D4,
            3 => HackDice::D6,
            4 => HackDice::D8,
            5 => HackDice::D10,
            6 => HackDice::D12,
            _ => HackDice::D1, // valeur par défaut (au choix)
        }
    }

    pub fn sub_one(self)-> HackDice{
        match self{
            HackDice::D1 => HackDice::D1,
            HackDice::D4 => HackDice::D1,
            HackDice::D6 => HackDice::D4,
            HackDice::D8 => HackDice::D6,
            HackDice::D10 => HackDice::D8,
            HackDice::D12 => HackDice::D12
        }
    }

    pub fn add_one(self)-> HackDice{
        match self {
            HackDice::D1 => HackDice::D4,
            HackDice::D4 => HackDice::D6,
            HackDice::D6 => HackDice::D8,
            HackDice::D8 => HackDice::D10,
            HackDice::D10 => HackDice::D12,
            HackDice::D12 => HackDice::D12
        }
    }

    pub fn max(self)-> u8{
        match self {
            HackDice::D1 => 1,
            HackDice::D4 => 4,
            HackDice::D6 => 6,
            HackDice::D8 => 8,
            HackDice::D10 => 10,
            HackDice::D12 => 12
        }
    }

    pub fn roll(self)-> u8{
        let val = getrandom::u64().unwrap();
        let mut rng = rand::rngs::SmallRng::seed_from_u64(val);
        rng.random_range(1..self.max())
    }

}

// Implémentation de Display
impl fmt::Display for HackDice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            HackDice::D1 => "1",
            HackDice::D4 => "D4",
            HackDice::D6 => "D6",
            HackDice::D8 => "D8",
            HackDice::D10 => "D10",
            HackDice::D12 => "D12",
        };
        write!(f, "{}", s)
    }
}

// Implémentation de From<i32>
impl From<i32> for HackDice {
    fn from(value: i32) -> Self {
        match value {
            1 => HackDice::D1,
            4 => HackDice::D4,
            6 => HackDice::D6,
            8 => HackDice::D8,
            10 => HackDice::D10,
            12 => HackDice::D12,
            _ => HackDice::D6, // valeur par défaut (au choix)
        }
    }

}

impl From<&str> for HackDice{
    fn from(value: &str) -> Self {
        match value {
            "1" => HackDice::D1,
            "D4" => HackDice::D4,
            "D6" => HackDice::D6,
            "D8" => HackDice::D8,
            "D10" => HackDice::D10,
            "D12" => HackDice::D12,
            _ => HackDice::D6, // valeur par défaut (au choix)
        }
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {

    }
}
