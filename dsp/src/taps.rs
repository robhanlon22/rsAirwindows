//! Sample offsets shared by FIRs, grain taps and reverb predelays.
//! Build the fixed tables at compile time, without a setup or render loop.

pub(crate) enum Positions {
    OddPrimes,
    BetweenOddPrimes,
}

impl Positions {
    pub(crate) const fn starting_at<const N: usize>(self, mut candidate: u16) -> [u16; N] {
        let primes = matches!(self, Self::OddPrimes);
        let mut result = [0; N];
        let mut filled = 0;
        while filled < N {
            if is_odd_prime(candidate) == primes {
                result[filled] = candidate;
                filled += 1;
            }
            candidate += 1;
        }
        result
    }
}

const fn is_odd_prime(n: u16) -> bool {
    if n < 3 || n.is_multiple_of(2) {
        return false;
    }
    let mut divisor = 3;
    while divisor <= n / divisor {
        if n.is_multiple_of(divisor) {
            return false;
        }
        divisor += 2;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::Positions;

    #[test]
    fn silken_includes_one_and_two_and_skips_only_odd_primes() {
        const SPARSE: [u16; 998] = Positions::OddPrimes.starting_at(3);
        const BETWEEN: [u16; 998] = Positions::BetweenOddPrimes.starting_at(1);
        assert_eq!(&SPARSE[..5], &[3, 5, 7, 11, 13]);
        assert_eq!(&BETWEEN[..7], &[1, 2, 4, 6, 8, 9, 10]);
        assert_eq!(SPARSE[997], 7907);
        assert_eq!(BETWEEN[997], 1192);
        for n in 1..=1192 {
            assert_ne!(SPARSE.contains(&n), BETWEEN.contains(&n));
        }
    }
}
