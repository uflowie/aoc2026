advent_of_code::solution!(9);

const TRACES: [char; 6] = ['7', '-', 'F', 'J', '|', 'L'];
const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

pub fn part_one(input: &str) -> Option<u64> {
    Some(total_cost(&deduce(input)))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = deduce(input);

    let mut blobs: Vec<Vec<(usize, usize)>> = Vec::new();

    for (i, j) in positions(&grid) {
        if grid[i][j] == '.' && !blobs.iter().any(|blob| blob.contains(&(i, j))) {
            let mut traces = Vec::new();
            flood_fill(&grid, (i, j), &mut traces);
            blobs.push(traces);
        }
    }

    let solutions: Vec<Vec<Vec<char>>> = blobs
        .iter()
        .map(|blob| {
            let mut blob_solutions = Vec::new();
            collect_blob_solutions(&mut grid, blob, 0, &mut blob_solutions);
            blob_solutions
        })
        .collect();

    if !find_single_loop(&mut grid, &blobs, &solutions) {
        return None;
    }

    Some(total_cost(&grid))
}

fn deduce(input: &str) -> Vec<Vec<char>> {
    let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    loop {
        let mut placed = false;

        for (i, j) in positions(&grid) {
            if grid[i][j] != '.' {
                continue;
            }

            if let [trace] = get_possible_traces(&grid, (i, j))[..] {
                grid[i][j] = trace;
                placed = true;
            }
        }

        if !placed {
            return grid;
        }
    }
}

fn total_cost(grid: &[Vec<char>]) -> u64 {
    for row in grid {
        println!("{}", row.iter().collect::<String>());
    }

    positions(grid)
        .map(|(i, j)| (1 + i + j * 1000) as u64 * get_cost(grid[i][j]))
        .sum()
}

fn get_cost(trace: char) -> u64 {
    match trace {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn connections(trace: char) -> [bool; 4] {
    match trace {
        '|' => [true, false, true, false],
        '-' => [false, true, false, true],
        'F' => [false, true, true, false],
        '7' => [false, false, true, true],
        'L' => [true, true, false, false],
        'J' => [true, false, false, true],
        _ => [false; 4],
    }
}

fn positions(grid: &[Vec<char>]) -> impl Iterator<Item = (usize, usize)> + use<> {
    let (rows, cols) = (grid.len(), grid[0].len());
    (0..rows).flat_map(move |i| (0..cols).map(move |j| (i, j)))
}

fn step((i, j): (usize, usize), direction: usize) -> (usize, usize) {
    let (di, dj) = DIRECTIONS[direction];
    (i.wrapping_add_signed(di), j.wrapping_add_signed(dj))
}

fn tile_at(grid: &[Vec<char>], (i, j): (usize, usize)) -> Option<char> {
    grid.get(i)?.get(j).copied()
}

fn get_possible_traces(grid: &[Vec<char>], idx: (usize, usize)) -> Vec<char> {
    let constraints: [Option<bool>; 4] =
        std::array::from_fn(|direction| match tile_at(grid, step(idx, direction)) {
            None | Some('#') => Some(false),
            Some('.') => None,
            Some(tile) => Some(connections(tile)[(direction + 2) % 4]),
        });

    TRACES
        .into_iter()
        .filter(|&trace| {
            constraints
                .iter()
                .zip(connections(trace))
                .all(|(constraint, connects)| constraint.is_none_or(|c| c == connects))
        })
        .collect()
}

fn flood_fill(grid: &[Vec<char>], idx: (usize, usize), traces: &mut Vec<(usize, usize)>) {
    if tile_at(grid, idx) != Some('.') || traces.contains(&idx) {
        return;
    }

    traces.push(idx);

    for direction in [2, 0, 1, 3] {
        flood_fill(grid, step(idx, direction), traces);
    }
}

fn collect_blob_solutions(
    grid: &mut Vec<Vec<char>>,
    blob: &[(usize, usize)],
    index: usize,
    solutions: &mut Vec<Vec<char>>,
) {
    if index == blob.len() {
        solutions.push(blob.iter().map(|&(i, j)| grid[i][j]).collect());
        return;
    }

    let (row, col) = blob[index];

    for trace in get_possible_traces(grid, (row, col)) {
        grid[row][col] = trace;
        collect_blob_solutions(grid, blob, index + 1, solutions);
    }

    grid[row][col] = '.';
}

fn find_single_loop(
    grid: &mut Vec<Vec<char>>,
    blobs: &[Vec<(usize, usize)>],
    solutions: &[Vec<Vec<char>>],
) -> bool {
    let Some((blob, remaining_blobs)) = blobs.split_first() else {
        return is_single_loop(grid);
    };

    for solution in &solutions[0] {
        for (&(i, j), &trace) in blob.iter().zip(solution) {
            grid[i][j] = trace;
        }

        if closes_small_loop(grid, blob) {
            continue;
        }

        if find_single_loop(grid, remaining_blobs, &solutions[1..]) {
            return true;
        }
    }

    for &(i, j) in blob {
        grid[i][j] = '.';
    }

    false
}

fn loop_length(grid: &[Vec<char>], start: (usize, usize), limit: usize) -> Option<usize> {
    let mut previous = start;
    let mut current = start;
    let mut steps = 0;

    loop {
        let next = (0..4)
            .filter(|&direction| connections(grid[current.0][current.1])[direction])
            .map(|direction| step(current, direction))
            .find(|&neighbor| neighbor != previous)?;

        if get_cost(tile_at(grid, next)?) == 0 {
            return None;
        }

        previous = current;
        current = next;
        steps += 1;

        if current == start {
            return Some(steps);
        }

        if steps > limit {
            return None;
        }
    }
}

fn closes_small_loop(grid: &[Vec<char>], blob: &[(usize, usize)]) -> bool {
    let total = grid.iter().flatten().filter(|&&tile| tile != '#').count();

    blob.iter()
        .any(|&start| loop_length(grid, start, total).is_some_and(|steps| steps < total))
}

fn is_single_loop(grid: &[Vec<char>]) -> bool {
    let mut traces = positions(grid).filter(|&(i, j)| get_cost(grid[i][j]) > 0);

    let Some(start) = traces.next() else {
        return false;
    };

    let total = traces.count() + 1;

    loop_length(grid, start, total) == Some(total)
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
