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