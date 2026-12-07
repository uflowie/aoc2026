use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let lights = input.lines().fold(HashMap::new(), |mut map, line| {
        let mut parts = line.split("-");
        let from = parts.next().unwrap();
        let to = parts.next().unwrap().split(",");

        for el in to {
            map.entry(from).or_insert(Vec::new()).push(el);
            map.entry(el).or_insert(Vec::new()).push(from);
        }

        map
    });

    let neighbors = |id: &str| lights.get(id).unwrap();
    let half = lights.len().isqrt() / 2;

    let corner = *lights.iter().find(|(_, v)| v.len() == 2).unwrap().0;
    let mut prev = corner;
    let mut curr = neighbors(corner)[0];
    for _ in 1..half {
        let next = neighbors(curr)
            .iter()
            .copied()
            .find(|&x| x != prev && neighbors(x).len() < 4)
            .unwrap();
        prev = curr;
        curr = next;
    }

    let mut right = prev;
    let down = neighbors(curr)
        .iter()
        .copied()
        .find(|&x| neighbors(x).len() == 4)
        .unwrap();
    let mut left = neighbors(curr)
        .iter()
        .copied()
        .find(|&x| x != right && x != down)
        .unwrap();

    prev = curr;
    curr = down;
    for _ in 1..half {
        let side = |of: &str| {
            neighbors(curr)
                .iter()
                .copied()
                .find(|&x| x != prev && neighbors(x).contains(&of))
                .unwrap()
        };
        let (l, r) = (side(left), side(right));
        let next = neighbors(curr)
            .iter()
            .copied()
            .find(|&x| x != prev && x != l && x != r)
            .unwrap();
        left = l;
        right = r;
        prev = curr;
        curr = next;
    }

    curr.parse().ok()
}

pub fn part_two(input: &str) -> Option<String> {
    let lights = input.lines().fold(HashMap::new(), |mut map, line| {
        let mut parts = line.split("-");
        let from = parts.next().unwrap();
        let to = parts.next().unwrap().split(",");

        for el in to {
            map.entry(from).or_insert(Vec::new()).push(el);
            map.entry(el).or_insert(Vec::new()).push(from);
        }

        map
    });

    let coords = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))]
        .map(|(id, c)| get_coordinate_candidates(&lights, id, c))
        .into_iter()
        .reduce(|a, b| &a & &b)
        .unwrap();

    // 9 candidates for my input, got lucky on guessing. Proper way to do it probably takes longer than
    // the cooldown period
    Some(format!("{:?}", coords))
}

fn get_coordinate_candidates(
    lights: &HashMap<&str, Vec<&str>>,
    id: &str,
    coords: (i32, i32),
) -> HashSet<(i32, i32)> {
    let mut queue = VecDeque::new();
    queue.extend(lights.get(id).unwrap().iter().map(|x| (x, 1)));
    let mut seen = HashSet::from([id]);

    let distance = loop {
        let (node, dist) = queue.pop_front().unwrap();
        if !seen.insert(node) {
            continue;
        }

        if *node == "2026" {
            break dist;
        }

        for next in lights.get(node).unwrap() {
            queue.push_back((next, dist + 1));
        }
    };

    let mut candidates = HashSet::new();
    for i in 0..=distance {
        candidates.insert((coords.0 + i, coords.1 + distance - i));
        candidates.insert((coords.0 - i, coords.1 + distance - i));
        candidates.insert((coords.0 + i, coords.1 - (distance - i)));
        candidates.insert((coords.0 - i, coords.1 - (distance - i)));
    }

    candidates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
