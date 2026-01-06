use serde::{Deserialize, Serialize};
use std::{
    fmt::{self, Display, Formatter},
};
use rand::{Rng, SeedableRng};

#[derive(Debug, PartialEq, Eq)]
pub enum HackDice {
    D1,
    D4,
    D6,
    D8,
    D10,
    D12,
    D14,
    D16,
    D20,
    D24,
    D30,
    D100,
}

impl HackDice {
    // pour connaitre la position du dé dans la ronde des dés : 
    // 1 ->d3 ->d4 -> d5 -> d6 -> d7 -> d8 -> d10 -> d12 -> d14 -> d16 -> d20 -> d24 -> d30 -> d100.
    #[allow(dead_code)]
    pub fn get_dice_level(self) -> i32 {
        match self {
            HackDice::D1 => 1,
            HackDice::D4 => 2,
            HackDice::D6 => 3,
            HackDice::D8 => 4,
            HackDice::D10 => 5,
            HackDice::D12 => 6,
            HackDice::D20 => 7,
            HackDice::D100 => 8,
            HackDice::D14 => 40,
            HackDice::D16 => 50,
            HackDice::D24 => 60,
            HackDice::D30 => 70,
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
            7 => HackDice::D20,
            8 => HackDice::D100,
            40 => HackDice::D14,
            50 => HackDice::D16,
            60 => HackDice::D24,
            70 => HackDice::D30,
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
            HackDice::D12 => HackDice::D12,
            HackDice::D14 => HackDice::D12,
            HackDice::D16 => HackDice::D14,
            HackDice::D20 => HackDice::D16,
            HackDice::D24 => HackDice::D20,
            HackDice::D30 => HackDice::D24,
            HackDice::D100 => HackDice::D24,
        }
    }

    pub fn add_one(self)-> HackDice{
        match self {
            HackDice::D1 => HackDice::D4,
            HackDice::D4 => HackDice::D6,
            HackDice::D6 => HackDice::D8,
            HackDice::D8 => HackDice::D10,
            HackDice::D10 => HackDice::D12,
            HackDice::D12 => HackDice::D12,
            HackDice::D14 => HackDice::D16,
            HackDice::D16 => HackDice::D20,
            HackDice::D20 => HackDice::D24,
            HackDice::D24 => HackDice::D30,
            HackDice::D30 => HackDice::D100,
            HackDice::D100 => HackDice::D100,
        }
    }

    pub fn max(self)-> u8{
        match self {
            HackDice::D1 => 1,
            HackDice::D4 => 4,
            HackDice::D6 => 6,
            HackDice::D8 => 8,
            HackDice::D10 => 10,
            HackDice::D12 => 12,
            HackDice::D14 => 14,
            HackDice::D16 => 16,
            HackDice::D20 => 20,
            HackDice::D24 => 24,
            HackDice::D30 => 30,
            HackDice::D100 => 100,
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
            HackDice::D14 => "D14",
            HackDice::D16 => "D16",
            HackDice::D20 => "D20",
            HackDice::D24 => "D24",
            HackDice::D30 => "D30",
            HackDice::D100 => "D100",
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
            14 => HackDice::D14,
            16 => HackDice::D16,
            20 => HackDice::D20,
            24 => HackDice::D24,
            30 => HackDice::D30,
            100 => HackDice::D100,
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
            "D14" => HackDice::D14,
            "D16" => HackDice::D16,
            "D20" => HackDice::D20,
            "D24" => HackDice::D24,
            "D30" => HackDice::D30,
            "D100" => HackDice::D100,
            _ => HackDice::D6, // valeur par défaut (au choix)
        }
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minus_one() {
        assert_eq!(HackDice::D4.sub_one(), HackDice::D1);
    }

    #[test]
    fn test_print(){
        assert_eq!(HackDice::D100.to_string(), "D100");
    }
}
