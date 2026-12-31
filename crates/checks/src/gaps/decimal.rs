//! Decimal numbers added and compared exactly, for the totals of a budget: the parts a person wrote as 0.1 and 0.2 come
//! to 0.3, which they do not when added as the binary numbers they are kept as.
//!
//! A number is taken as the shortest decimal that reads back as it, which is the one a person wrote (or a calculation
//! kept). Every such number fits, from the smallest a record can hold to the largest, so nothing here is rounded until a
//! total is handed out as a number again ([`Exact::nearest`]); what is compared is the exact one.

use std::cmp::Ordering;

/// Decimal digits in a limb.
const DIGITS: i32 = 9;
/// What a limb counts to.
const BASE: i64 = 1_000_000_000;
/// The power of ten of the lowest limb's last digit: below the last digit of the smallest number there is (5e-324, and
/// up to 17 digits of one not much larger).
const LOWEST: i32 = -351;
/// Enough limbs for the largest number (below 1.8e308) and for more parts than a design can hold.
const LIMBS: usize = 76;

/// An exact decimal: limbs of nine digits, the lowest first, each from 0 to 999,999,999 but the last, which carries the
/// sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Exact([i64; LIMBS]);

impl Exact {
    pub(crate) const ZERO: Exact = Exact([0; LIMBS]);

    /// The decimal `number` was written as; none for one that is no number (a limit cannot be infinite).
    pub(crate) fn of(number: f64) -> Option<Exact> {
        if !number.is_finite() {
            return None;
        }
        let written = format!("{:e}", number.abs());
        let (digits, power) = written.split_once('e')?;
        let power: i32 = power.parse().ok()?;
        let decimals = digits.split_once('.').map_or(0, |(_, after)| after.len());
        let last = power - i32::try_from(decimals).ok()?;
        let mut limbs = [0i64; LIMBS];
        for (above, digit) in digits.bytes().rev().filter(u8::is_ascii_digit).enumerate() {
            let place = last + i32::try_from(above).ok()? - LOWEST;
            let limb = usize::try_from(place / DIGITS).ok()?;
            let within = u32::try_from(place % DIGITS).ok()?;
            *limbs.get_mut(limb)? += i64::from(digit - b'0') * 10i64.pow(within);
        }
        let positive = Exact(limbs);
        Some(if number < 0.0 {
            Exact::ZERO.less(positive)
        } else {
            positive
        })
    }

    pub(crate) fn plus(self, other: Exact) -> Exact {
        self.with(other, |a, b| a + b)
    }

    pub(crate) fn less(self, other: Exact) -> Exact {
        self.with(other, |a, b| a - b)
    }

    /// Limb by limb, each carrying what it cannot hold to the next.
    fn with(self, other: Exact, both: impl Fn(i64, i64) -> i64) -> Exact {
        let mut limbs = [0i64; LIMBS];
        let mut carried = 0;
        for (i, limb) in limbs.iter_mut().enumerate() {
            let here = both(self.0[i], other.0[i]) + carried;
            if i + 1 == LIMBS {
                *limb = here;
            } else {
                *limb = here.rem_euclid(BASE);
                carried = here.div_euclid(BASE);
            }
        }
        Exact(limbs)
    }

    /// The number nearest to it, to be shown and kept.
    pub(crate) fn nearest(self) -> f64 {
        if self < Exact::ZERO {
            return -Exact::ZERO.less(self).nearest();
        }
        let digits: String = self.0.iter().rev().map(|l| format!("{l:09}")).collect();
        format!("{digits}e{LOWEST}").parse().unwrap_or(f64::NAN)
    }
}

impl Ord for Exact {
    fn cmp(&self, other: &Self) -> Ordering {
        // The highest limb carries the sign and those below it are never negative, so the first that differs decides.
        self.0.iter().rev().cmp(other.0.iter().rev())
    }
}

impl PartialOrd for Exact {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(number: f64) -> Exact {
        Exact::of(number).expect("a number")
    }

    fn sum(numbers: &[f64]) -> Exact {
        numbers
            .iter()
            .fold(Exact::ZERO, |sum, n| sum.plus(exact(*n)))
    }

    #[test]
    fn decimals_add_up_as_they_were_written() {
        let as_kept: f64 = [0.1, 0.2].iter().sum();
        assert!(as_kept > 0.3, "added as they are kept, they do not");
        assert_eq!(sum(&[0.1, 0.2]), exact(0.3));
        assert_eq!(sum(&[0.1; 10]), exact(1.0));
        assert_eq!(exact(1.1).less(exact(1.0)), exact(0.1));
        assert_eq!(sum(&[19.99, 5.01, -25.0]), Exact::ZERO);
    }

    #[test]
    fn a_difference_too_small_for_the_kept_number_is_still_seen() {
        let over = sum(&[1e16, 0.1]);
        let as_kept: f64 = [1e16, 0.1].iter().sum();
        assert_eq!(as_kept, 1e16, "the kept number cannot tell them apart");
        assert!(over > exact(1e16));
        assert!(sum(&[1e16, -0.1]) < exact(1e16));
    }

    #[test]
    fn every_number_is_read_and_given_back() {
        let edges = [
            0.0,
            5e-324,
            f64::MIN_POSITIVE,
            0.1,
            1.0 / 3.0,
            999_999_999.0,
            1e9,
            123_456_789.987_654_32,
            f64::MAX,
        ];
        // And numbers of every size, from a fixed walk over the bits a number is kept in.
        let mut bits: u64 = 0x9e37_79b9_7f4a_7c15;
        let walk = std::iter::repeat_with(|| {
            bits ^= bits << 13;
            bits ^= bits >> 7;
            bits ^= bits << 17;
            f64::from_bits(bits)
        });
        for n in edges.into_iter().chain(walk.take(20_000)) {
            if n.is_finite() {
                assert_eq!(exact(n).nearest(), n, "{n:e}");
                assert_eq!(exact(-n).nearest(), -n, "-{n:e}");
                assert_eq!(exact(n).less(exact(n)), Exact::ZERO, "{n:e}");
            }
        }
        assert_eq!(Exact::of(f64::NAN), None);
        assert_eq!(Exact::of(f64::INFINITY), None);
    }

    #[test]
    fn they_stand_in_the_order_of_the_numbers() {
        let in_order = [
            f64::MIN,
            -1e9,
            -1.5,
            -0.1,
            -5e-324,
            0.0,
            5e-324,
            0.1,
            1.5,
            1e9,
            f64::MAX,
        ];
        for pair in in_order.windows(2) {
            assert!(exact(pair[0]) < exact(pair[1]), "{} {}", pair[0], pair[1]);
        }
    }
}
