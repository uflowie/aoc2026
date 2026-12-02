advent_of_code::solution!(2);

use phf::phf_map;

const COLORS: &str = "roygbv";

/// Distance travelled from a waypoint of the first color to the *next* waypoint of the second color.
const COLOR_DISTANCE: phf::Map<(char, char), u64> = phf_map! {
    ('r', 'r') => 6, ('r', 'o') => 1, ('r', 'y') => 2, ('r', 'g') => 3, ('r', 'b') => 4, ('r', 'v') => 5,
    ('o', 'r') => 5, ('o', 'o') => 6, ('o', 'y') => 1, ('o', 'g') => 2, ('o', 'b') => 3, ('o', 'v') => 4,
    ('y', 'r') => 4, ('y', 'o') => 5, ('y', 'y') => 6, ('y', 'g') => 1, ('y', 'b') => 2, ('y', 'v') => 3,
    ('g', 'r') => 3, ('g', 'o') => 4, ('g', 'y') => 5, ('g', 'g') => 6, ('g', 'b') => 1, ('g', 'v') => 2,
    ('b', 'r') => 2, ('b', 'o') => 3, ('b', 'y') => 4, ('b', 'g') => 5, ('b', 'b') => 6, ('b', 'v') => 1,
    ('v', 'r') => 1, ('v', 'o') => 2, ('v', 'y') => 3, ('v', 'g') => 4, ('v', 'b') => 5, ('v', 'v') => 6,
};

pub fn part_one(input: &str) -> Option<u64> {
    let mut distance = 0;
    let mut curr = 'r';

    for ch in input.trim().chars() {
        distance += COLOR_DISTANCE[&(curr, ch)];
        curr = ch;
    }

    Some(distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0u64; 256];
    for b in input.trim().bytes() {
        counts[b as usize] += 1;
    }

    let mut distance = 0;
    let mut curr = 'r';

    for ch in "rvbgyo".chars() {
        let count = counts[ch as usize];
        if count > 0 {
            // add the distance from the previous color group and 6 for each time the colors
            // travel between each other
            distance += COLOR_DISTANCE[&(curr, ch)] + (count - 1) * 6;
            curr = ch;
        }
    }

    Some(distance)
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
