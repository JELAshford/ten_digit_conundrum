fn sequences_with_sum(target_sum: usize, length: usize, max_val: usize) -> Vec<Vec<usize>> {
    let mut results = Vec::new();
    if length == 1 {
        if target_sum <= max_val {
            results.push(vec![target_sum]);
        }
    } else {
        for next_digit in 0..=max_val.min(target_sum) {
            for mut combo in sequences_with_sum(target_sum - next_digit, length - 1, max_val) {
                combo.insert(0, next_digit);
                results.push(combo);
            }
        }
    }
    results
}

#[derive(Default)]
struct DigitVerifier {
    true_counts: [usize; 10],
    expected_counts: [usize; 10],
}
impl DigitVerifier {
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
    let mut verifier = DigitVerifier::default();
    sequences_with_sum(10, 10, 9)
        .into_iter()
        .for_each(|digits| {
            if verifier.verify(&digits) {
                println!("Found: {}", digits.iter().fold(0, |acc, &d| acc * 10 + d));
            }
        });
    println!("{:?}", sequences_with_sum(5, 3, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_number() {
        let mut verifier = DigitVerifier::default();
        assert!(!verifier.verify(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 0])); // Should be invalid
        assert!(verifier.verify(&[6, 2, 1, 0, 0, 0, 1, 0, 0, 0])); // Should be valid
    }
}
