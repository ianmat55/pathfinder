/*
Find the optimal sequence of moves for a car to collect every flag on a 2D track.

The track is represented as a 2D grid of strings. Each cell may contain:

- "S": the starting position of the car
- "F": a flag that must be collected
- "1": a normal navigable tile
- "0": a blocked / out-of-bounds tile that cannot be entered
- "T1", "T2", "T3", ...: teleporter tiles

Movement rules:
- The car may move one tile at a time in the four cardinal directions:
  UP, DOWN, LEFT, RIGHT
- The car may only move onto navigable tiles:
  "S", "F", "1", and teleporter tiles
- If the car is currently standing on a teleporter tile, it may optionally use
  the TELEPORT command to move instantly to the matching teleporter tile with
  the same label
- Using TELEPORT counts as one move
- Teleporters always come in pairs

Goal:
- Return a valid move sequence that visits and collects every flag
- Prefer the shortest possible move sequence

Output format:
Return an object with a single key, "moves", whose value is an array of move
strings. Allowed move values are:

    "UP", "DOWN", "LEFT", "RIGHT", "TELEPORT"

Example:
{
    "moves": ["RIGHT", "RIGHT", "TELEPORT", "DOWN"]
}

Notes:
- All flags must be visited at least once
- Teleport usage is optional
- The solution should be efficient enough to handle multiple test cases under a
  shared total time limit
*/

use std::fs;

use serde::Deserialize;

use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

#[derive(Deserialize)]
struct TestCaseFile {
    test_cases: Vec<TestCase>,
}

#[derive(Deserialize)]
struct TestCase {
    id: String,
    category: String,
    description: String,
    grid: Vec<Vec<String>>,
}

struct Board {
    grid: Vec<Vec<Tile>>,
    start: (usize, usize),
    flags: Vec<(usize, usize)>,
    portals: HashMap<String, Vec<(usize, usize)>>, 
}

enum Tile {
    Start,
    Flag,
    Open,
    Blocked,
    Teleporter(String),
}

impl Tile {
    fn parse_tile(s: &str) -> Self {
        match s {
            "S" => Tile::Start,
            "F" => Tile::Flag,
            "0" => Tile::Blocked,
            "1" => Tile::Open,
            _ if s.starts_with('T') => Tile::Teleporter(s.to_string()),
            _ => panic!("unknown tile: {s}")
        }
    }
}

type State = (usize, usize, u128);

const DIRECTIONS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn process_points(input_grid: &[Vec<String>]) -> Board {
    let mut flags: Vec<(usize, usize)> = Vec::new();
    let mut portals: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
    let mut start: Option<(usize, usize)> = None;
    let mut grid: Vec<Vec<Tile>> = Vec::new();

    for row in 0..input_grid.len() {
        let mut row_vec = Vec::new();
        for col in 0..input_grid[row].len() {
            let tile = Tile::parse_tile(&input_grid[row][col]);

            match &tile {
                Tile::Start => start = Some((row, col)),
                Tile::Flag => flags.push((row, col)),
                Tile::Teleporter(t_str) => {
                    portals.entry(t_str.clone()).or_default().push((row, col));
                },
                _ => {}
            }

            row_vec.push(tile);
        }
        grid.push(row_vec);
    }

    let start = start.expect("grid missing start tile");

    Board {
        grid,
        start,
        flags,
        portals,
    }
}

fn explore(board: Board) -> (HashMap<State, State>, State) {
    let start = board.start;
    let grid = board.grid;
    let flags = board.flags;
    let portals = board.portals;
    
    let mut flag_bits: HashMap<(usize, usize), u32> = HashMap::new();
    for (idx, &(row, col)) in flags.iter().enumerate() {
        flag_bits.insert((row, col), idx as u32);
    }

    let all_flags_mask: u128 = if flags.is_empty() {
        0
    } else {
        (1u128 << flags.len()) - 1
    };

    let mut visited: HashSet<State> = HashSet::new();
    let mut queue: VecDeque<State> = VecDeque::new();
    let mut parent_map: HashMap<State, State> = HashMap::new();

    let start_state = (start.0, start.1, 0u128);
    queue.push_back(start_state);

    while let Some((row, col, mask)) = queue.pop_front() {
        let mut next_mask = mask;

        if let Some(&flag_idx) = flag_bits.get(&(row, col)) {
            next_mask |= 1u128 << flag_idx;
        }

        if visited.contains(&(row, col, next_mask)) {
            continue;
        }
        visited.insert((row, col, next_mask));

        if next_mask == all_flags_mask {
            return (parent_map, (row, col, next_mask));
        }

        match &grid[row][col] {
            Tile::Teleporter(label) => {
                if let Some(pair) = portals.get(label) {
                    for &(tp_row, tp_col) in pair {
                        if (tp_row != row || tp_col != col) && !visited.contains(&(tp_row, tp_col, next_mask)) {
                            let next_state = (tp_row, tp_col, next_mask);
                            parent_map.entry(next_state).or_insert((row, col, next_mask));
                            queue.push_back(next_state);
                        }
                    }
                }
            }
            _ => {}
        }

        for (d_row, d_col) in DIRECTIONS {
            let new_row = row as isize + d_row;
            let new_col = col as isize + d_col;

            if new_row < 0
                || new_col < 0
                || new_row >= grid.len() as isize
                || new_col >= grid[0].len() as isize
            {
                continue;
            }

            let new_row = new_row as usize;
            let new_col = new_col as usize;

            match &grid[new_row][new_col] {
                Tile::Blocked => continue,
                _ => {
                    if !visited.contains(&(new_row, new_col, next_mask)) {
                        let next_state = (new_row, new_col, next_mask);
                        parent_map.entry(next_state).or_insert((row, col, next_mask));
                        queue.push_back(next_state);
                    }
                },
            }
        }
    }

    panic!("no solution found");
}

fn construct_sequence(grid: &[Vec<String>]) -> Vec<(usize, usize)> {
    let board: Board = process_points(grid);
    let (parent_map, end_state) = explore(board);

    let mut moves: Vec<(usize, usize)> = Vec::new();
    let mut curr: State = end_state;
    while let Some(parent) = parent_map.get(&curr) {
        moves.push((curr.0, curr.1));
        curr = *parent;
    }

    moves.reverse();
    moves
}

fn main() {
    let raw_json = fs::read_to_string("test_cases.json").expect("failed to read test_cases.json");
    let test_file: TestCaseFile =
        serde_json::from_str(&raw_json).expect("failed to parse test_cases.json");

    for test_case in &test_file.test_cases {
        println!(
            "Running test case: {} [{}] - {}",
            test_case.id, test_case.category, test_case.description
        );
        construct_sequence(&test_case.grid);
    }
}
