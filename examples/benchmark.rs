
use std::hint::black_box;
use std::time::Instant;

use labyrinth_rust::find_shortest_path;

fn create_grid(n: usize, m: usize) -> Vec<Vec<u8>> {
    let mut grid = vec![vec![b'.'; m]; n];

    // Place the start and destination.
    grid[0][0] = b'A';
    grid[n - 1][m - 1] = b'B';

    grid
}

fn main() {
    let n = 1000;
    let m = 1000;
    let repetitions = 20;

    let grid = create_grid(n, m);

    println!("Labyrinth BFS Benchmark");
    println!("Grid size: {n} x {m}");
    println!("Repetitions: {repetitions}");

    // Warm-up run.
    let result = find_shortest_path(&grid);
    assert!(result.is_some());

    let start = Instant::now();

    for _ in 0..repetitions {
        let result = find_shortest_path(black_box(&grid));
        black_box(result);
    }

    let elapsed = start.elapsed();
    let average = elapsed / repetitions as u32;

    println!("\nBenchmark results:");
    println!("Total time: {elapsed:?}");
    println!("Average time: {average:?}");

    println!("\nPerformance interpretation:");
    println!("Algorithm: Breadth-First Search (BFS)");
    println!("Time complexity: O(n * m)");
    println!("Space complexity: O(n * m)");
    println!("BFS visits each reachable cell at most once.");
    println!("The algorithm finds a shortest path in an unweighted grid.");
}
