# CSES Labyrinth (1193) — Rust Implementation

## Project Overview

This project implements a solution to the CSES Problem Set problem **Labyrinth (1193)** using the Rust programming language.

The objective is to find the shortest path from a starting position `A` to a destination `B` in a grid-based labyrinth.

The solution uses **Breadth-First Search (BFS)** to find the shortest path in an unweighted grid.

## Problem Requirements

- `.` represents an empty cell.
- `#` represents a wall.
- `A` represents the starting position.
- `B` represents the destination.
- Movement is allowed in four directions: Left, Right, Up and Down.

The program prints:
- `YES` if a path exists.
- `NO` if no path exists.
- The shortest path length and movement directions when a path exists.

## Technologies Used

- Rust
- Cargo
- Breadth-First Search (BFS)
- Rust standard library
- VecDeque
- Git and GitHub

## Project Structure

```text
labyrinth-rust/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
├── src/
│   ├── main.rs
│   └── lib.rs
├── tests/
│   └── labyrinth_tests.rs
└── examples/
    └── benchmark.rs
```

## Algorithm Explanation

The project uses Breadth-First Search (BFS).

BFS explores the labyrinth level by level, visiting neighbouring cells before moving to cells that are further away.

### Implementation Steps

1. Read the grid dimensions and labyrinth.
2. Locate the starting position `A` and destination `B`.
3. Initialize a queue using `VecDeque`.
4. Mark the starting position as visited.
5. Explore neighbouring cells in four directions.
6. Ignore walls and previously visited cells.
7. Store parent information for each visited cell.
8. Reconstruct the path from the destination to the starting position.
9. Reverse the reconstructed path and print the result.

### Why BFS?

Since every movement has equal cost, BFS guarantees that the first discovered path to the destination is a shortest path.

## Complexity Analysis

Let:
- `n` = number of rows.
- `m` = number of columns.

| Operation | Complexity |
|---|---|
| Grid traversal | O(n × m) |
| BFS traversal | O(n × m) |
| Path reconstruction | O(n × m) worst case |
| Total time complexity | O(n × m) |
| Space complexity | O(n × m) |

Each cell is visited at most once.

## Testing

The project includes eight integration tests.

| Test | Result |
|---|---|
| Finds a simple path | Passed |
| Finds the shortest path | Passed |
| Handles a single row | Passed |
| Handles a single column | Passed |
| Handles an empty grid | Passed |
| Handles start next to destination | Passed |
| Rejects inconsistent row lengths | Passed |
| Returns None when no path exists | Passed |

### Test Execution

Command:

```bash
cargo test
```

Recorded result:

```text
running 8 tests

test result: ok. 8 passed; 0 failed
```

## Benchmark and Performance Analysis

The project includes a benchmark example to measure BFS performance on a large grid.

### Benchmark Configuration

| Parameter | Value |
|---|---:|
| Grid dimensions | 1000 × 1000 |
| Total cells | 1,000,000 |
| Algorithm | BFS |
| Repetitions | 20 |
| Build profile | Release |

### Measured Results

| Metric | Result |
|---|---:|
| Total execution time | 947.209134 ms |
| Average execution time | 47.360456 ms |

### Benchmark Interpretation

The benchmark demonstrates the performance of the BFS implementation on a grid containing one million cells.

The average measured execution time was approximately 47.36 milliseconds over 20 repetitions.

The algorithm has linear time complexity relative to the number of grid cells, O(n × m), because each reachable cell is visited at most once.

The space complexity is also O(n × m), because the implementation stores visited information, parent information and the BFS queue.

The measurements depend on the computer hardware, compiler optimizations and system load. They should therefore be treated as local experimental results rather than guaranteed execution times.

## How to Run the Project

### Run the application

```bash
cargo run
```

### Run the tests

```bash
cargo test
```

### Build the optimized version

```bash
cargo build --release
```

### Run the benchmark

```bash
cargo run --release --example benchmark
```

## Example Input

```text
3 4
####
#AB#
####
```

## Example Output

```text
YES
1
R
```

## Conclusion

This project demonstrates the application of Breadth-First Search to shortest-path problems in grid-based environments.

The implementation separates the reusable algorithm from command-line input/output, includes integration tests and provides a benchmark for evaluating performance.

The solution is designed for the CSES Labyrinth problem constraints of up to 1000 rows and 1000 columns.

## Individual Contribution

The project was implemented in Rust, including the BFS algorithm, path reconstruction, command-line interface, integration tests and benchmark example.

The implementation and test results were evaluated locally using Cargo.
