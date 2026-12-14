
use labyrinth_rust::find_shortest_path;

fn is_valid_path(grid: &[Vec<u8>], path: &str) -> bool {
    let n = grid.len();
    let m = grid[0].len();

    let mut start = None;
    let mut end = None;

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == b'A' {
                start = Some((i, j));
            }
            if grid[i][j] == b'B' {
                end = Some((i, j));
            }
        }
    }

    let (mut x, mut y) = start.unwrap();

    for direction in path.bytes() {
        match direction {
            b'U' => {
                if x == 0 { return false; }
                x -= 1;
            }
            b'D' => {
                x += 1;
            }
            b'L' => {
                if y == 0 { return false; }
                y -= 1;
            }
            b'R' => {
                y += 1;
            }
            _ => return false,
        }

        if x >= n || y >= m || grid[x][y] == b'#' {
            return false;
        }
    }

    Some((x, y)) == end
}

#[test]
fn finds_a_simple_path() {
    let grid = vec![
        b"#####".to_vec(),
        b"#A..#".to_vec(),
        b"###B#".to_vec(),
        b"#####".to_vec(),
    ];

    let path = find_shortest_path(&grid).unwrap();

    assert_eq!(path, "RRD");
    assert!(is_valid_path(&grid, &path));
}

#[test]
fn returns_none_when_no_path_exists() {
    let grid = vec![
        b"#####".to_vec(),
        b"#A#B#".to_vec(),
        b"#####".to_vec(),
    ];

    assert_eq!(find_shortest_path(&grid), None);
}

#[test]
fn finds_the_shortest_path() {
    let grid = vec![
        b"#######".to_vec(),
        b"#A...B#".to_vec(),
        b"#.###.#".to_vec(),
        b"#.....#".to_vec(),
        b"#######".to_vec(),
    ];

    let path = find_shortest_path(&grid).unwrap();

    assert_eq!(path.len(), 4);
    assert!(is_valid_path(&grid, &path));
}

#[test]
fn handles_start_next_to_destination() {
    let grid = vec![
        b"###".to_vec(),
        b"#AB".to_vec(),
        b"###".to_vec(),
    ];

    let path = find_shortest_path(&grid).unwrap();

    assert_eq!(path, "R");
}

#[test]
fn handles_a_single_row() {
    let grid = vec![b"A...B".to_vec()];

    let path = find_shortest_path(&grid).unwrap();

    assert_eq!(path, "RRRR");
}

#[test]
fn handles_a_single_column() {
    let grid = vec![
        b"A".to_vec(),
        b".".to_vec(),
        b".".to_vec(),
        b"B".to_vec(),
    ];

    let path = find_shortest_path(&grid).unwrap();

    assert_eq!(path, "DDD");
}

#[test]
fn handles_an_empty_grid() {
    let grid: Vec<Vec<u8>> = vec![];

    assert_eq!(find_shortest_path(&grid), None);
}

#[test]
fn rejects_a_grid_with_inconsistent_row_lengths() {
    let grid = vec![
        b"A..".to_vec(),
        b"..B".to_vec(),
        b"...#".to_vec(),
    ];

    assert_eq!(find_shortest_path(&grid), None);
}
