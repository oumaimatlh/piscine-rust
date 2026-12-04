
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
    fn from(mut value: u32) -> Self {
        if value == 0 {
            return RomanNumber(vec![Nulla]);
        }

        let values = [
            (1000, M),
            (900, C), // handled below
        ];

        let mut result = Vec::new();

        let digits = [
            (1000, M),
            (900, C),
            (500, D),
            (400, C),
            (100, C),
            (90, X),
            (50, L),
            (40, X),
            (10, X),
            (9, I),
            (5, V),
            (4, I),
            (1, I),
        ];

        for (number, digit) in digits {
            while value >= number {
                value -= number;

                match number {
                    900 => result.extend([C, M]),
                    400 => result.extend([C, D]),
                    90 => result.extend([X, C]),
                    40 => result.extend([X, L]),
                    9 => result.extend([I, X]),
                    4 => result.extend([I, V]),
                    _ => result.push(digit),
                }
            }
        }

        RomanNumber(result)
    }
}
