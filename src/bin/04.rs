use itertools::Itertools;

advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<usize> {
    let total_instructions = input.lines().map(get_instructions).sum();

    Some(total_instructions)
}

pub fn part_two(input: &str) -> Option<usize> {
    let total_instructions = get_instructions(input);

    Some(total_instructions)
}

fn get_instructions(barcode: &str) -> usize {
    let mut instructions = 1;

    loop {
        if (0..instructions).all(|i| {
            barcode
                .chars()
                .filter(|ch| *ch != '\n')
                .skip(i)
                .step_by(instructions)
                .filter(|ch| *ch != '?')
                .all_equal()
        }) {
            return instructions;
        }
        instructions += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
