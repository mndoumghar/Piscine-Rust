use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
	Nulla,
	I,
	V,
	X,
	L,
	C,
	D,
	M,
}
impl Iterator for RomanNumber {
    type Item = RomanNumber;

    fn next(&mut self) -> Option<Self::Item> {
        let mut value = 0;

        let mapping = |digit| match digit {
            RomanDigit::Nulla => 0,
            RomanDigit::I => 1,
            RomanDigit::V => 5,
            RomanDigit::X => 10,
            RomanDigit::L => 50,
            RomanDigit::C => 100,
            RomanDigit::D => 500,
            RomanDigit::M => 1000,
        };

        let digits = &self.0;
        let mut i = 0;

        while i < digits.len() {
            let current = mapping(digits[i]);

            if i + 1 < digits.len() {
                let next = mapping(digits[i + 1]);

                if current < next {
                    value += next - current;
                    i += 2;
                    continue;
                }
            }

            value += current;
            i += 1;
        }

        value += 1;

        *self = RomanNumber::from(value);

        Some(self.clone())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
	fn from(value: u32) -> Self {
		if value == 0 {
            return RomanNumber(vec![Nulla]);
        }
        let mut result = Vec::new();
        let mut n = value;

        let mapping = [
            (1000, vec![M]),
            (900, vec![C,M]),
            (500, vec![D]),
            (400, vec![C,D]),
            (100, vec![C]),
            (90, vec![X,C]),
            (50, vec![L]),
            (40, vec![X,L]),
            (10, vec![X]),
            (9, vec![I,X]),
            (5, vec![V]),
            (4, vec![I,V]),
            (1, vec![I]),
        ];
        for (value,digits) in mapping {
            while n>= value {
                result.extend(digits.clone());
                n-=value;
            }
        }

        RomanNumber(result)

    }
}