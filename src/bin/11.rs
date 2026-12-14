advent_of_code::solution!(11);

pub fn part_one(input: &str) -> Option<i64> {
    Some(
        input
            .lines()
            .map(Instruction::from)
            .fold(-119787757604157, |acc, instruction| instruction.apply(acc)),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let instructions: Vec<_> = input.lines().map(Instruction::from).collect();
    Some(count_location_ids(&instructions, 2026))
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        let next_acc = self.operation.apply(acc);
        match self.condition {
            Some(Condition::GreaterThan(y)) if acc > y => next_acc,
            Some(Condition::SmallerThan(y)) if acc < y => next_acc,
            None => next_acc,
            _ => acc,
        }
    }
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let to_int = |x: &str| x.parse::<i64>().unwrap();

        let (_, rest) = value.split_once("= ").unwrap();
        let parts: Vec<_> = rest.split_whitespace().collect();
        let operation = if parts[0] == "acc" {
            Operation::AddXToAcc(to_int(parts[2]))
        } else {
            Operation::SubAccFromX(to_int(parts[0]))
        };
        let condition = if parts.len() == 3 {
            None
        } else {
            let compare_to = to_int(parts[6]);
            if parts[5] == ">" {
                Some(Condition::GreaterThan(compare_to))
            } else {
                Some(Condition::SmallerThan(compare_to))
            }
        };
        Self {
            operation,
            condition,
        }
    }
}

enum Operation {
    AddXToAcc(i64),
    SubAccFromX(i64),
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::AddXToAcc(x) => acc + x,
            Operation::SubAccFromX(x) => x - acc,
        }
    }

    fn apply_inverse(&self, acc: i64) -> i64 {
        match self {
            Operation::AddXToAcc(x) => acc - x,
            Operation::SubAccFromX(x) => x - acc,
        }
    }
}

enum Condition {
    SmallerThan(i64),
    GreaterThan(i64),
}

fn count_location_ids(instructions: &[Instruction], target: i64) -> u64 {
    let mut ranges = vec![(target, target)];

    for Instruction {
        operation,
        condition,
    } in instructions.iter().rev()
    {
        let mut previous = Vec::new();
        for &(start, end) in &ranges {
            let (a, b) = {
                let (a, b) = (operation.apply_inverse(start), operation.apply_inverse(end));
                (a.min(b), a.max(b))
            };
            match condition {
                None => previous.push((a, b)),
                Some(Condition::GreaterThan(y)) => {
                    previous.push((start, end.min(*y)));
                    previous.push((a.max(y + 1), b));
                }
                Some(Condition::SmallerThan(y)) => {
                    previous.push((start.max(*y), end));
                    previous.push((a, b.min(y - 1)));
                }
            }
        }

        previous.retain(|(start, end)| start <= end);
        previous.sort_unstable();
        let mut merged: Vec<(i64, i64)> = Vec::with_capacity(previous.len());

        for (start, end) in previous {
            match merged.last_mut() {
                Some(last) if start <= last.1 + 1 => last.1 = last.1.max(end),
                _ => merged.push((start, end)),
            }
        }

        ranges = merged;
    }

    ranges
        .iter()
        .map(|(start, end)| (end - start + 1) as u64)
        .sum()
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
