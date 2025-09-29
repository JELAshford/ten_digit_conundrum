use itertools::{repeat_n, Itertools};

struct DigitVerifier {
    true_counts: [usize; 10],
    expected_counts: [usize; 10],
}

impl DigitVerifier {
    fn new() -> Self {
        Self {
            true_counts: [0; 10],
            expected_counts: [0; 10],
        }
    }

    fn verify(&mut self, digits: &[usize]) -> bool {
        self.true_counts.fill(0);
        self.expected_counts.fill(0);

        for (ind, &digit) in digits.iter().enumerate() {
            self.true_counts[digit] += 1;
            self.expected_counts[ind] = digit;
        }

        self.true_counts == self.expected_counts
    }
}

fn main() {
    let mut verifier = DigitVerifier::new();

    repeat_n(0..=6, 10)
        .multi_cartesian_product()
        .for_each(|digits| {
            if verifier.verify(&digits) {
                println!("Found: {}", digits.iter().fold(0, |acc, &d| acc * 10 + d));
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_number() {
        let mut verifier = DigitVerifier::new();
        assert!(!verifier.verify(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 0])); // Should be invalid
        assert!(verifier.verify(&[6, 2, 1, 0, 0, 0, 1, 0, 0, 0])); // Should be valid
    }
}
