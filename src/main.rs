use itertools::{repeat_n, Itertools};

fn verify_number(
    digits: &[usize],
    true_counts: &mut Vec<usize>,
    expected_counts: &mut Vec<usize>,
) -> bool {
    true_counts.fill(0);
    expected_counts.fill(0);
    for (ind, digit) in digits.iter().enumerate() {
        true_counts[*digit] += 1;
        expected_counts[ind] = *digit;
    }
    true_counts == expected_counts
}

fn main() {
    // Create storage vectors to reuse
    let mut true_counts = vec![0; 10];
    let mut expected_counts = vec![0; 10];

    // Generate and check all 10-digit combinations of digits 0 to 6
    repeat_n(0..=6, 10)
        .multi_cartesian_product()
        .for_each(|digits| {
            if verify_number(&digits, &mut true_counts, &mut expected_counts) {
                println!("Found: {}", digits.iter().fold(0, |acc, &d| acc * 10 + d));
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_number() {
        let mut true_counts = vec![0; 10];
        let mut expected_counts = vec![0; 10];

        assert!(!verify_number(
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 0],
            &mut true_counts,
            &mut expected_counts
        )); // Should be invalid
        assert!(verify_number(
            &[6, 2, 1, 0, 0, 0, 1, 0, 0, 0],
            &mut true_counts,
            &mut expected_counts
        )); // Should be valid
    }
}
