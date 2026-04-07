# Flag Sequence

`flag_seq` is a pathfinding and simulation project built around a grid-based traversal problem: given a board with walls, flags, a start position, and teleporters, find the shortest valid sequence of actions that collects every flag.

The project is intended to grow from a solver prototype into a portfolio-quality systems project with three core pillars:

- exact pathfinding algorithms
- procedural board generation
- visualization and benchmarking

An optional later extension is a learned heuristic or policy model that helps guide search, but the project is pathfinding-first rather than ML-first.

## Problem

Each board is a 2D grid containing:

- `S`: start tile
- `F`: flag tile
- `1`: traversable tile
- `0`: blocked tile
- `T1`, `T2`, ...: paired teleporter tiles

Allowed actions:

- `UP`
- `DOWN`
- `LEFT`
- `RIGHT`
- `TELEPORT`

Goal:

- collect every flag
- return a valid action sequence
- prefer the shortest sequence

## Project Goals

This project should demonstrate:

- graph/state-space modeling
- shortest-path search over augmented state
- clean Rust code organization
- test-driven reasoning around tricky edge cases
- benchmark-driven optimization
- clear visualization of algorithm behavior

## Scope

### 1. Baseline Solver

Implement a complete exact solver using BFS over:

- current position
- collected-flag bitmask

Requirements:

- reconstruct the full action sequence
- support teleporters correctly
- guarantee shortest path for uniform-cost actions
- handle multiple test cases

Deliverable:

- a correct reference solver

### 2. Board Generator

Add a generator that can create random but configurable boards.

Parameters:

- width
- height
- wall density
- number of flags
- number of teleporter pairs
- solvable-only mode
- random seed

Deliverable:

- reproducible generated boards for testing and benchmarking

### 3. Visualization

Add a visualization layer to make solver behavior easy to inspect.

Recommended implementation order:

1. terminal/ASCII playback
2. colored terminal rendering or frame stepping
3. optional lightweight web viewer

Visualizer features:

- render board state
- animate action sequence
- highlight flags collected so far
- show teleporter use explicitly
- optionally display explored states / visited count

Deliverable:

- a step-by-step playback of a solved board

### 4. Benchmarks

Add a benchmark harness that compares solvers across generated boards.

Metrics:

- solve time
- explored states
- queue operations
- memory usage proxy
- solution length

Deliverable:

- reproducible benchmark results and summary tables

### 5. Optimized Solvers

After the baseline is complete, add alternative search strategies.

Possible directions:

- search-space pruning
- improved state encoding
- bidirectional ideas where valid
- A* with admissible heuristic
- decomposition strategies for many-flag boards

Deliverable:

- at least one solver that is measurably better than the baseline on some class of boards

## Optional ML Extension

If an ML component is added, it should be positioned as an experiment in learned search guidance.

Good framing:

- train a model on generated boards and optimal trajectories
- predict promising moves or estimated remaining cost
- use the model to guide search ordering or pruning
- compare against exact classical baselines

Bad framing:

- replacing the exact solver with a black-box model
- making performance claims without benchmarks
- presenting ML as the main point of the project

Deliverable:

- a benchmarked learned heuristic or policy experiment

## Architecture Plan

Target module layout:

```text
src/
  main.rs
  board.rs
  solver/
    mod.rs
    bfs.rs
    astar.rs
  generator.rs
  visualize.rs
  benchmark.rs
  types.rs
```

Key abstractions:

- `Board`: parsed board representation
- `State`: solver search state
- `Move`: action enum
- `Solver`: common interface for solver implementations
- `GeneratorConfig`: board generation parameters
- `RunResult`: moves, stats, and metadata

## CLI Goals

The project should eventually support commands like:

```bash
cargo run -- solve --input test_cases.json
cargo run -- generate --width 20 --height 20 --flags 4 --teleporters 2 --seed 42
cargo run -- visualize --input board.json --solver bfs
cargo run -- bench --cases 100 --solver bfs
```

## Testing Requirements

Add tests for:

- empty / trivial boards
- single-flag boards
- multiple-flag boards
- teleporter correctness
- unsolvable boards
- shortest-path correctness on small hand-built cases
- generator invariants

The baseline solver should be trusted before optimization work begins.

## Milestones

### Milestone 1

- refactor out of a single-file prototype
- finish BFS move reconstruction
- add correctness tests

### Milestone 2

- implement board generator
- add CLI entry points
- support reproducible seeds

### Milestone 3

- build terminal visualization
- add playback of solved paths

### Milestone 4

- add benchmark harness
- compare baseline against at least one improved solver

### Milestone 5

- optional ML-guided search experiment
- document wins, losses, and tradeoffs honestly

## Portfolio Positioning

This project should present as:

“A Rust pathfinding and simulation toolkit for solving collectible-grid traversal problems, with exact solvers, random board generation, visualization, and benchmarked optimization experiments.”

That is a stronger and more credible story than a generic “maze game” or a weakly justified “neural network project.”

## Immediate Next Steps

1. Refactor the current code into modules.
2. Change the solver to return actual `Move` commands instead of coordinates.
3. Add unit tests for teleporter and multi-flag cases.
4. Implement a seeded board generator.
5. Add an ASCII visualization mode.
