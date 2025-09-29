use itertools::Itertools;
use rayon::prelude::*;

fn verify_number(digits: &[usize]) -> bool {
    // Extract the true and expected digit counts from the number
    let mut true_counts= vec![0; 10];
    let mut expected_counts= vec![0; 10];
    for (ind, digit) in digits.iter().enumerate() {
        true_counts[*digit] += 1;
        expected_counts[ind] = *digit;
    }
    true_counts == expected_counts
}

fn main() {

    // Search for all valid 10 digit numbers, using only digits 0..=6
    std::iter::repeat(0..=6).take(10).multi_cartesian_product().par_bridge()
        .into_par_iter().for_each(|digits| {
            if verify_number(&digits) {
                println!("Found valid number: {}", digits.iter().fold(0, |acc, &d| acc * 10 + d));
            }
        });

    // Exhaustive search of all 10 digit numbers (commented out for performance reasons)
    // let valid_numbers = (1_000_000_000..10_000_000_000)
    //     .into_par_iter().filter(|&number| verify_number(number))
    //     .collect::<Vec<_>>();
    // for number in valid_numbers {
    //     println!("Found valid number: {}", number);
    // }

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