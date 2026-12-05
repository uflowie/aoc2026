advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    let height = rows.len();
    let width = rows[0].len();

    let mut squares = 0;

    for i in 0..height {
        for j in 0..width {
            if rows[i][j] == b'#' {
                for k in (j + 1)..width {
                    if rows[i][k] == b'#' {
                        let length = k - j;
                        if i + length < height
                            && (rows[i + length][j], rows[i + length][k]) == (b'#', b'#')
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    let height = rows.len();
    let width = rows[0].len();

    let mut squares = 0;

    for i in 0..height {
        for j in 0..width {
            if rows[i][j] == b'#' {
                for k in (j + 1)..width {
                    for l in i..height {
                        if rows[l][k] == b'#' {
                            let dx = k - j;
                            let dy = l - i;
                            if l + dx < height
                                && dy <= j
                                && (rows[l + dx][k - dy], rows[i + dx][j - dy]) == (b'#', b'#')
                            {
                                squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    Some(squares)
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
