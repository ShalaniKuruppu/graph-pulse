# Graph Pulse

Rust solution for Ren's graph processing challenge. Reads a directed graph from a CSV adjacency list and computes structural and PageRank metrics.

## Project structure

```text
graph-pulse/
├── Cargo.toml              # Rust project manifest
├── Cargo.lock              # Locked dependency versions (no external crates)
├── Makefile                # build, test, verify targets
├── .gitignore              # Ignores target/ build artifacts
├── graph_solution          # *nix entry point (auto-build + run)
├── graph_solution.cmd      # Windows entry point (auto-build + run)
├── src/
│   ├── lib.rs              # Graph parsing, DAG check, PageRank
│   └── main.rs             # CLI entry point
├── tests/
│   └── test_cases.rs       # Integration tests against provided cases
├── test_cases/
│   ├── graph1.csv
│   ├── graph1_output.txt
│   ├── graph2.csv
│   ├── graph2_output.txt
│   ├── graph3.csv
│   └── graph3_output.txt
└── README.md
```

## Requirements

- [Rust](https://rustup.rs/) 1.70+ (`rustc`, `cargo` on PATH)

If `cargo` is not on PATH after installing Rust, restart your terminal. On Windows, the wrapper also checks `%USERPROFILE%\.cargo\bin\cargo.exe` automatically.

No third-party crates. PageRank, DAG detection, and degree calculations are implemented from scratch.

The first run builds a release binary to `target/release/graph-pulse`. Subsequent runs reuse the cached binary.

## Run

A single command builds (on first run) and executes the program — no separate compile step needed:

```bash
./graph_solution test_cases/graph1.csv
```

### macOS / Linux

```bash
chmod +x graph_solution   # only needed once on *nix
./graph_solution test_cases/graph1.csv
```

### Windows (PowerShell / cmd)

```powershell
.\graph_solution.cmd test_cases\graph1.csv
```

`chmod` is not available on Windows; use `graph_solution.cmd` instead.

### Direct (after building)

```bash
cargo build --release
./target/release/graph-pulse test_cases/graph1.csv
```

### Makefile (*nix)

```bash
make build    # cargo build --release
make test     # cargo test
make run      # build and run graph1
make verify   # build and diff all test_cases outputs
make clean    # cargo clean
```

### Reviewer setup

Install Rust once from [rustup.rs](https://rustup.rs/). The `./graph_solution` wrapper
automatically builds the release binary on first run — no manual `cargo build` needed.
The Rust toolchain itself is not included in the repo.

## Output

The program prints exactly five lines:

```text
is_dag: true/false
max_in_degree: <integer>
max_out_degree: <integer>
pr_max: <float rounded to 6 decimals>
pr_min: <float rounded to 6 decimals>
```

| Metric | Description |
|--------|-------------|
| `is_dag` | Whether the graph is a directed acyclic graph |
| `max_in_degree` | Maximum incoming edges to any node |
| `max_out_degree` | Maximum outgoing edges from any node |
| `pr_max` / `pr_min` | Max and min PageRank scores after 20 iterations |

### PageRank settings

- Damping factor: `d = 0.85`
- Iterations: `20`
- Initialization: uniform over all nodes
- Dangling nodes (no outgoing edges): redistribute rank equally to all `N` nodes
- Transition matrix: row-stochastic (implemented via sparse edge updates)

## Test

```bash
cargo test
```

Unit tests cover README examples (cycle detection, sink PageRank, uniform cycle rank). Integration tests verify the provided `test_cases/`.

## Verify test cases

### macOS / Linux

```bash
./graph_solution test_cases/graph1.csv | diff -u test_cases/graph1_output.txt -
./graph_solution test_cases/graph2.csv | diff -u test_cases/graph2_output.txt -
./graph_solution test_cases/graph3.csv | diff -u test_cases/graph3_output.txt -
```

### Windows

Run each command and compare output to the matching `test_cases/graph*_output.txt` file:

```powershell
.\graph_solution.cmd test_cases\graph1.csv
.\graph_solution.cmd test_cases\graph2.csv
.\graph_solution.cmd test_cases\graph3.csv
```

### Expected results

| Test | Status |
|------|--------|
| graph1 | Matches expected output |
| graph2 | Matches expected output |
| graph3 | DAG and degrees match; PageRank differs slightly |

For `graph3`, the provided `graph3_output.txt` matches **1** PageRank iteration, not **20**. This implementation follows the challenge spec (20 iterations), which also reproduces the README sink example (`pr_max: 0.649123`, `pr_min: 0.350877`).


