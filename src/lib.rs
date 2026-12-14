
use std::collections::VecDeque;

/// Finds the shortest path from A to B using Breadth-First Search.
/// Returns the path as a string of L, R, U, D directions.
/// Returns None if no path exists.
pub fn find_shortest_path(grid: &[Vec<u8>]) -> Option<String> {
    let n = grid.len();

    if n == 0 {
        return None;
    }

    let m = grid[0].len();

    if m == 0 || grid.iter().any(|row| row.len() != m) {
        return None;
    }

    let mut start = None;
    let mut end = None;

    for i in 0..n {
        for j in 0..m {
            match grid[i][j] {
                b'A' => start = Some((i, j)),
                b'B' => end = Some((i, j)),
                _ => {}
            }
        }
    }

    let start = start?;
    let end = end?;

    let directions: [(isize, isize, u8); 4] = [
        (-1, 0, b'U'),
        (1, 0, b'D'),
        (0, -1, b'L'),
        (0, 1, b'R'),
    ];

    let mut visited = vec![vec![false; m]; n];
    let mut parent = vec![vec![None; m]; n];
    let mut queue = VecDeque::new();

    visited[start.0][start.1] = true;
    queue.push_back(start);

    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == end {
            break;
        }

        for &(dx, dy, direction) in &directions {
            let nx = x as isize + dx;
            let ny = y as isize + dy;

            if nx < 0 || nx >= n as isize || ny < 0 || ny >= m as isize {
                continue;
            }

            let nx = nx as usize;
            let ny = ny as usize;

            if grid[nx][ny] != b'#' && !visited[nx][ny] {
                visited[nx][ny] = true;
                parent[nx][ny] = Some((x, y, direction));
                queue.push_back((nx, ny));
            }
        }
    }

    if !visited[end.0][end.1] {
        return None;
    }

    let mut path = Vec::new();
    let mut current = end;

    while current != start {
        let (px, py, direction) = parent[current.0][current.1]?;
        path.push(direction as char);
        current = (px, py);
    }

    path.reverse();

    Some(path.into_iter().collect())
}
