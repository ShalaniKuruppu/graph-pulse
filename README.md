# Graph Pulse

Solution for Ren's graph processing challenge.

## Requirements

- [Node.js](https://nodejs.org/) 18+ on PATH (`node`)

No other dependencies. PageRank, DAG detection, and degree calculations are implemented from scratch.

## Run

On macOS / Linux:

```bash
chmod +x graph_solution
./graph_solution test_cases/graph1.csv
```

On Windows (PowerShell / cmd):

```bat
graph_solution.cmd test_cases\graph1.csv
```

Or directly:

```bash
node src/graph_solution.js test_cases/graph1.csv
```

## Output

Exactly five lines:

```text
is_dag: true/false
max_in_degree: <integer>
max_out_degree: <integer>
pr_max: <float rounded to 6 decimals>
pr_min: <float rounded to 6 decimals>
```

## Verify test cases

```bash
./graph_solution test_cases/graph1.csv | diff -u test_cases/graph1_output.txt -
./graph_solution test_cases/graph2.csv | diff -u test_cases/graph2_output.txt -
./graph_solution test_cases/graph3.csv | diff -u test_cases/graph3_output.txt -
```

`graph1` and `graph2` match the provided expected outputs.

`graph3_output.txt` matches **1** PageRank iteration of the specified algorithm, not **20**. This implementation follows the challenge PageRank settings (d = 0.85, 20 iterations, dangling nodes redistribute to all N nodes), which also reproduces the README sink example (`pr_max: 0.649123`, `pr_min: 0.350877`).