use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, |x| Reverse(x))
}

pub fn part_two(input: &str) -> Option<u64> {
    solve(input, |x| x)
}

fn solve<F, K>(input: &str, comp: F) -> Option<u64>
where
    F: Fn(i32) -> K,
    K: Ord,
{
    let mut ids = input
        .lines()
        .map(|x| x.parse::<u64>().unwrap())
        .fold(HashMap::new(), |mut map, x| {
            *map.entry(x).or_insert(0) += 1;
            map
        })
        .into_iter()
        .collect::<Vec<_>>();

    ids.sort_by_key(|(_, v)| comp(*v));

    Some(ids[0].0 * ids[1].0 * ids[2].0)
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
