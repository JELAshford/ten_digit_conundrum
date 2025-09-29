use itertools::Itertools;

fn verify_number(digits: &[usize]) -> bool {
    let mut true_counts = vec![0; 10];
    let mut expected_counts = vec![0; 10];
    for (ind, digit) in digits.iter().enumerate() {
        true_counts[*digit] += 1;
        expected_counts[ind] = *digit;
    }
    true_counts == expected_counts
}

fn main() {
    std::iter::repeat(0..=6)
        .take(10)
        .multi_cartesian_product()
        .for_each(|digits| {
            if verify_number(&digits) {
                let number = digits.iter().fold(0, |acc, &d| acc * 10 + d);
                println!("Found valid number: {}", number);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_number() {
        assert!(!verify_number(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 0])); // Should be invalid
        assert!(verify_number(&[6, 2, 1, 0, 0, 0, 1, 0, 0, 0])); // Should be valid
    }
}
