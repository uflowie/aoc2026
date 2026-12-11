use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use itertools::iproduct;

advent_of_code::solution!(10);

type Region = Vec<Vec<char>>;
type Pos = (usize, usize);

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn parse_regions(input: &str) -> Vec<Region> {
    input
        .replace("\r\n", "\n")
        .split("\n\n")
        .map(|region| region.lines().map(|line| line.chars().collect()).collect())
        .collect()
}

fn find_tiles(region: &[Vec<char>], tile: char) -> Vec<Pos> {
    iproduct!(0..region.len(), 0..region[0].len())
        .filter(|&(i, j)| region[i][j] == tile)
        .collect()
}

fn neighbor(
    region: &[Vec<char>],
    (row, col): Pos,
    (dr, dc): (isize, isize),
) -> Option<(Pos, char)> {
    let (nr, nc) = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
    region.get(nr)?.get(nc).map(|&tile| ((nr, nc), tile))
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        parse_regions(input)
            .iter()
            .map(|r| solve_region(r))
            .product(),
    )
}

fn solve_region(region: &[Vec<char>]) -> u64 {
    find_tiles(region, '@')
        .into_iter()
        .map(|pos| get_distance(region, pos))
        .sum()
}

fn get_distance(region: &[Vec<char>], start: Pos) -> u64 {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([(start, 0)]);
    loop {
        let (pos, dist) = queue.pop_front().unwrap();

        if region[pos.0][pos.1] == 'S' {
            return dist;
        }

        if !seen.insert(pos) {
            continue;
        }

        for dir in DIRECTIONS {
            if let Some((next, '.' | 'S')) = neighbor(region, pos, dir) {
                queue.push_back((next, dist + 1));
            }
        }
    }
}

fn distances_to_exit(region: &[Vec<char>]) -> HashMap<Pos, u64> {
    let exits = find_tiles(region, 'S');
    let mut distances: HashMap<Pos, u64> = exits.iter().map(|&pos| (pos, 0)).collect();
    let mut queue = VecDeque::from(exits);

    while let Some(pos) = queue.pop_front() {
        let dist = distances[&pos];
        for dir in DIRECTIONS {
            if let Some((next, tile)) = neighbor(region, pos, dir)
                && tile != '#'
                && !distances.contains_key(&next)
            {
                distances.insert(next, dist + 1);
                queue.push_back(next);
            }
        }
    }

    distances
}

struct RobotState {
    positions: Vec<Pos>,
    min_moves: u64,
    curr_distance: u64,
}

impl RobotState {
    fn from_positions(
        positions: Vec<Pos>,
        distances: &HashMap<Pos, u64>,
        curr_distance: u64,
    ) -> Option<Self> {
        let min_moves = positions
            .iter()
            .map(|pos| distances.get(pos).copied())
            .try_fold(0, |acc, d| d.map(|d| acc.max(d)))?;
        Some(Self {
            positions,
            min_moves,
            curr_distance,
        })
    }

    fn key(&self) -> (u64, &[Pos]) {
        (self.curr_distance + self.min_moves, &self.positions)
    }
}

impl PartialOrd for RobotState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for RobotState {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for RobotState {}

impl Ord for RobotState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key().cmp(&other.key())
    }
}

fn solve_region_2(region: &[Vec<char>]) -> u64 {
    let move_to = |pos: Pos, dir: (isize, isize)| match neighbor(region, pos, dir) {
        Some((next, tile)) if tile != '#' => next,
        _ => pos,
    };

    let distances = distances_to_exit(region);

    let mut seen = HashSet::new();
    let mut queue = BTreeSet::new();
    queue.extend(RobotState::from_positions(
        find_tiles(region, '@'),
        &distances,
        0,
    ));

    while let Some(RobotState {
        positions,
        min_moves,
        curr_distance,
    }) = queue.pop_first()
    {
        if min_moves == 0 {
            return curr_distance;
        }
        if !seen.insert(positions.clone()) {
            continue;
        }
        for dir in DIRECTIONS {
            let next = positions.iter().map(|&pos| move_to(pos, dir)).collect();
            queue.extend(RobotState::from_positions(
                next,
                &distances,
                curr_distance + 1,
            ));
        }
    }

    0
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(
        parse_regions(input)
            .iter()
            .map(|r| solve_region_2(r))
            .product(),
    )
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
