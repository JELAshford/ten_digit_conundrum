use itertools::Itertools;
use rayon::prelude::*;

fn verify_number(number: usize) -> bool {
    let formatted_number = format!("{:0>10}", number);
    // Extract the true and expected digit counts from the number
    let mut true_counts= vec![0; 10];
    let mut expected_counts= vec![0; 10];
    for (ind, digit) in formatted_number.chars().enumerate() {
        true_counts[digit.to_digit(10).unwrap() as usize] += 1;
        expected_counts[ind] = digit.to_digit(10).unwrap();
    }
    // Check that they are equivalent
    true_counts == expected_counts
}

fn main() {

    // Search for all valid 10 digit numbers, using only digits 0..=6
    std::iter::repeat(0..=6).take(10).multi_cartesian_product().par_bridge()
        .into_par_iter().for_each(|digits| {
            let number = digits.iter().fold(0, |acc, &d| acc * 10 + d);
            if verify_number(number) {
                println!("Found valid number: {}", number);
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
        assert!(!verify_number(1234567890)); // Should be invalid
        assert!(verify_number(6210001000)); // Should be valid
    }
}