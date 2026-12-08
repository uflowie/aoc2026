advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    Some(get_password(input, 0))
}

pub fn part_two(input: &str) -> Option<String> {
    Some(get_password(input, 100000000000000))
}

fn get_password(input: &str, start_offset: u64) -> String {
    let mut parts = input.lines().map(|line| line.split_once(": ").unwrap().1);

    let seed = parts.next().unwrap();
    let start = parts.next().unwrap().parse::<u64>().unwrap() - 1 + start_offset;
    let length = parts.next().unwrap().parse::<u64>().unwrap();

    let password: Vec<u8> = (start..start + length)
        .map(|idx| get_letter(idx as u64, seed))
        .collect();

    str::from_utf8(&password).unwrap().to_string()
}

fn get_letter(idx: u64, seed: &str) -> u8 {
    // The source index of a letter grows much slower (1 per iteration) than the length of
    // the string (Guassian sum formula). We can map the length back to the source index recursively
    // until we are back at our seed by solving the sum formula and fiddling around with the result
    if idx < seed.len() as u64 {
        seed.as_bytes()[idx as usize]
    } else {
        let root = triangular_root_ceil(idx + 1 - seed.len() as u64);
        let actual_len = ((root * (root + 1)) / 2) + 8;
        let actual_idx = root + (actual_len - idx) - 2;

        get_letter(actual_idx, seed)
    }
}

fn triangular_root_ceil(x: u64) -> u64 {
    let n = {
        let d = 8 * x + 1;
        (d.isqrt() - 1) / 2
    };
    if n * (n + 1) / 2 < x {
        (n + 1) as u64
    } else {
        n as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
