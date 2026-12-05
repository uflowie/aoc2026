use std::collections::HashSet;

advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::from).collect();

    let mut seen = HashSet::new();

    get_distinct_nums_in_presses(0, 3, &mut seen, &buttons);

    Some(seen.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::from).collect();

    let mut seen = HashSet::new();

    get_distinct_four_digit_nums(0, &mut seen, &buttons);

    Some(seen.iter().sum())
}

fn get_distinct_nums_in_presses(
    num: u64,
    remaining_presses: u8,
    seen: &mut HashSet<u64>,
    buttons: &[Button],
) {
    seen.insert(num);

    if remaining_presses == 0 {
        return;
    }

    for button in buttons {
        get_distinct_nums_in_presses(button.press(num), remaining_presses - 1, seen, buttons);
    }
}

fn get_distinct_four_digit_nums(num: u64, seen: &mut HashSet<u64>, buttons: &[Button]) {
    if num > 9999 || !seen.insert(num) {
        return;
    }

    for button in buttons {
        get_distinct_four_digit_nums(button.press(num), seen, buttons);
    }
}

enum Button {
    Multiply(u64),
    ChangeDigitFromTo(u64, u64),
    Append(u64),
    Divide(u64),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, num: u64) -> u64 {
        match self {
            Button::Multiply(n) => n * num,
            Button::ChangeDigitFromTo(from, to) => num
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Append(n) => num * 10 + n,
            Button::Divide(n) => num / n,
            Button::Octal => format!("{num:o}").parse().unwrap(),
            Button::Backspace => num / 10,
        }
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let inner = &value[1..value.len() - 1];
        match inner {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ => {
                if let Some(n) = inner.strip_prefix('/') {
                    Button::Divide(n.parse().unwrap())
                } else if let Some(n) = inner.strip_prefix('*') {
                    Button::Multiply(n.parse().unwrap())
                } else if let Some((from, to)) = inner.split_once("->") {
                    Button::ChangeDigitFromTo(from.parse().unwrap(), to.parse().unwrap())
                } else {
                    Button::Append(inner.parse().unwrap())
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
