advent_of_code::solution!(16);

const PATTERN: [i32; 4] = [0, 1, 0, -1];

/// Multiplier applied to the digit at `col` when computing output digit `row`:
/// the base pattern with each entry repeated `row + 1` times, shifted left by one.
fn multiplier(row: usize, col: usize) -> i32 {
    PATTERN[((col + 1) / (row + 1)) % 4]
}

fn parse_digits(input: &str) -> impl Iterator<Item = u8> + Clone + '_ {
    input.trim().bytes().map(|b| b - b'0')
}

fn digits_to_string(digits: impl Iterator<Item = u8>) -> String {
    digits.map(|d| char::from(d + b'0')).collect()
}

pub fn process_phase(numbers: &mut [i32]) {
    // The first `row` multipliers of each row are always 0, so skip them.
    let new_numbers: Vec<i32> = (0..numbers.len())
        .map(|row| {
            numbers
                .iter()
                .enumerate()
                .skip(row)
                .map(|(col, n)| n * multiplier(row, col))
                .sum::<i32>()
                .abs()
                % 10
        })
        .collect();

    numbers.copy_from_slice(&new_numbers);
}

pub fn process(numbers: &mut [i32], phase_count: usize) {
    (0..phase_count).for_each(|_| process_phase(numbers));
}

pub fn part_one(input: &str) -> Option<String> {
    let mut numbers: Vec<i32> = parse_digits(input).map(i32::from).collect();

    process(&mut numbers, 100);

    Some(digits_to_string(numbers[..8].iter().map(|n| *n as u8)))
}

pub fn part_two(input: &str) -> Option<String> {
    let offset: usize = input.trim()[..7]
        .parse()
        .expect("Should be a 7 digit number");
    let digits = parse_digits(input);
    let length = digits.clone().count();
    let total = length * 10_000;
    // From the midpoint on, each new digit is just the sum of itself and
    // everything after it (mod 10), so only the tail from `offset` matters.
    assert!(
        offset >= total / 2,
        "suffix-sum trick needs the offset in the second half"
    );

    let mut tail: Vec<u8> = digits
        .cycle()
        .skip(offset % length)
        .take(total - offset)
        .collect();

    for _ in 0..100 {
        let mut sum = 0;
        for d in tail.iter_mut().rev() {
            sum = (sum + *d) % 10;
            *d = sum;
        }
    }

    Some(digits_to_string(tail[..8].iter().copied()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplier() {
        let row = |row| (0..8).map(|col| multiplier(row, col)).collect::<Vec<_>>();
        assert_eq!(row(0), vec![1, 0, -1, 0, 1, 0, -1, 0]);
        assert_eq!(row(1), vec![0, 1, 1, 0, 0, -1, -1, 0]);
    }

    #[test]
    fn test_phase() {
        let mut test_numbers = vec![1, 2, 3, 4, 5, 6, 7, 8];
        process_phase(&mut test_numbers);
        assert_eq!(test_numbers, vec![4, 8, 2, 2, 6, 1, 5, 8]);
        process_phase(&mut test_numbers);
        assert_eq!(test_numbers, vec![3, 4, 0, 4, 0, 4, 3, 8]);
        process_phase(&mut test_numbers);
        assert_eq!(test_numbers, vec![0, 3, 4, 1, 5, 5, 1, 8]);
    }

    #[test]
    fn test_part_one() {
        let result = part_one("80871224585914546619083218645595");
        assert_eq!(result.as_deref(), Some("24176176"));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("03036732577212944063491565474664");
        assert_eq!(result.as_deref(), Some("84462026"));
    }
}
