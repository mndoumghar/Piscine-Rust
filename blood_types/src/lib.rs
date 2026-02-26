pub use std::{fmt, str::FromStr};
#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
    O,
    A,
    B,
    AB,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() < 1 {
            return Err(());
        }

        // Split antigen and Rh factor
        let (antigen_part, rh_part) = s.split_at(s.len() - 1);

        let antigen = match antigen_part {
            "O" => Antigen::O,
            "A" => Antigen::A,
            "B" => Antigen::B,
            "AB" => Antigen::AB,
            _ => return Err(()),
        };

        let rh_factor = match rh_part {
            "+" => RhFactor::Positive,
            "-" => RhFactor::Negative,
            _ => return Err(()),
        };

        Ok(BloodType { antigen, rh_factor })
    }
}

impl fmt::Debug for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let antigen = match self.antigen {
            Antigen::O => "O",
            Antigen::A => "A",
            Antigen::B => "B",
            Antigen::AB => "AB",
        };
        let rh = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };
        write!(f, "{}{}", antigen, rh)
    }
}

impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
        // Rh factor rules
        if self.rh_factor == RhFactor::Negative && other.rh_factor == RhFactor::Positive {
            return false;
        }

        // Antigen rules
        match self.antigen {
            Antigen::O => other.antigen == Antigen::O,
            Antigen::A => other.antigen == Antigen::O || other.antigen == Antigen::A,
            Antigen::B => other.antigen == Antigen::O || other.antigen == Antigen::B,
            Antigen::AB => true, // universal recipient
        }
    }

    pub fn donors(self) -> Vec<Self> {
        let types = [
            (Antigen::O, RhFactor::Positive),
            (Antigen::O, RhFactor::Negative),
            (Antigen::A, RhFactor::Positive),
            (Antigen::A, RhFactor::Negative),
            (Antigen::B, RhFactor::Positive),
            (Antigen::B, RhFactor::Negative),
            (Antigen::AB, RhFactor::Positive),
            (Antigen::AB, RhFactor::Negative),
        ];

        types
            .iter()
            .filter_map(|(x, y)| {
                let bt = BloodType { antigen: *x, rh_factor: *y };
                if self.can_receive_from(bt) { Some(bt) } else { None }
            })
            .collect()
    }

    pub fn recipients(self) -> Vec<Self> {
        let types = [
            (Antigen::O, RhFactor::Positive),
            (Antigen::O, RhFactor::Negative),
            (Antigen::A, RhFactor::Positive),
            (Antigen::A, RhFactor::Negative),
            (Antigen::B, RhFactor::Positive),
            (Antigen::B, RhFactor::Negative),
            (Antigen::AB, RhFactor::Positive),
            (Antigen::AB, RhFactor::Negative),
        ];

        types
            .iter()
            .filter_map(|(x, y)| {
                let bt = BloodType { antigen: *x, rh_factor: *y };
                if bt.can_receive_from(self) { Some(bt) } else { None }
            })
            .collect()
    }
}
