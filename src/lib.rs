use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

const DAMPING: f64 = 0.85;
const ITERATIONS: usize = 20;

#[derive(Debug, Clone)]
pub struct Graph {
    pub n: usize,
    pub out_adj: Vec<Vec<usize>>,
    pub in_degree: Vec<usize>,
    pub out_degree: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    pub is_dag: bool,
    pub max_in_degree: usize,
    pub max_out_degree: usize,
    pub pr_max: f64,
    pub pr_min: f64,
}

pub fn parse_graph(path: &str) -> io::Result<Graph> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut node_set = HashSet::new();
    let mut edges = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let (src, dst) = parse_edge(line)?;
        node_set.insert(src);
        node_set.insert(dst);
        edges.push((src, dst));
    }

    let mut nodes: Vec<u32> = node_set.into_iter().collect();
    nodes.sort_unstable();
    let n = nodes.len();
    let index_of: HashMap<u32, usize> = nodes.iter().copied().enumerate().map(|(i, id)| (id, i)).collect();

    let mut out_adj = vec![Vec::new(); n];
    let mut in_degree = vec![0usize; n];
    let mut out_degree = vec![0usize; n];

    for (src, dst) in edges {
        let u = index_of[&src];
        let v = index_of[&dst];
        out_adj[u].push(v);
        out_degree[u] += 1;
        in_degree[v] += 1;
    }

    Ok(Graph {
        n,
        out_adj,
        in_degree,
        out_degree,
    })
}

fn parse_edge(line: &str) -> io::Result<(u32, u32)> {
    let comma = line.find(',').ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, format!("invalid edge line: {line}"))
    })?;

    let src = line[..comma]
        .parse::<u32>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, format!("invalid source in: {line}")))?;
    let dst = line[comma + 1..]
        .parse::<u32>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, format!("invalid target in: {line}")))?;

    Ok((src, dst))
}

pub fn is_dag(n: usize, out_adj: &[Vec<usize>]) -> bool {
    let mut state = vec![0u8; n];
    let mut stack: Vec<(usize, usize)> = Vec::new();

    for start in 0..n {
        if state[start] != 0 {
            continue;
        }

        stack.push((start, 0));
        state[start] = 1;

        while let Some((u, edge_idx)) = stack.last().copied() {
            if edge_idx < out_adj[u].len() {
                stack.last_mut().unwrap().1 += 1;
                let v = out_adj[u][edge_idx];
                if state[v] == 1 {
                    return false;
                }
                if state[v] == 0 {
                    state[v] = 1;
                    stack.push((v, 0));
                }
            } else {
                state[u] = 2;
                stack.pop();
            }
        }
    }

    true
}

pub fn max_value(values: &[usize]) -> usize {
    values.iter().copied().max().unwrap_or(0)
}

pub fn page_rank(n: usize, out_adj: &[Vec<usize>], out_degree: &[usize]) -> (f64, f64) {
    if n == 0 {
        return (0.0, 0.0);
    }

    let teleport = (1.0 - DAMPING) / n as f64;
    let mut pr = vec![1.0 / n as f64; n];
    let mut next = vec![0.0; n];

    for _ in 0..ITERATIONS {
        let mut dangling_mass = 0.0;

        for value in &mut next {
            *value = teleport;
        }

        for u in 0..n {
            if out_degree[u] == 0 {
                dangling_mass += pr[u];
            } else {
                let share = DAMPING * pr[u] / out_degree[u] as f64;
                for &v in &out_adj[u] {
                    next[v] += share;
                }
            }
        }

        let dangling_share = DAMPING * dangling_mass / n as f64;
        for value in &mut next {
            *value += dangling_share;
        }

        std::mem::swap(&mut pr, &mut next);
    }

    let pr_max = pr.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let pr_min = pr.iter().copied().fold(f64::INFINITY, f64::min);
    (pr_max, pr_min)
}

pub fn analyze_graph(graph: &Graph) -> Analysis {
    let is_dag = is_dag(graph.n, &graph.out_adj);
    let max_in_degree = max_value(&graph.in_degree);
    let max_out_degree = max_value(&graph.out_degree);
    let (pr_max, pr_min) = page_rank(graph.n, &graph.out_adj, &graph.out_degree);

    Analysis {
        is_dag,
        max_in_degree,
        max_out_degree,
        pr_max,
        pr_min,
    }
}

pub fn format_analysis(analysis: &Analysis) -> String {
    format!(
        "is_dag: {}\nmax_in_degree: {}\nmax_out_degree: {}\npr_max: {:.6}\npr_min: {:.6}\n",
        if analysis.is_dag { "true" } else { "false" },
        analysis.max_in_degree,
        analysis.max_out_degree,
        analysis.pr_max,
        analysis.pr_min,
    )
}

pub fn graph_from_edges(edges: &[(u32, u32)]) -> Graph {
    let mut node_set = HashSet::new();
    for &(src, dst) in edges {
        node_set.insert(src);
        node_set.insert(dst);
    }

    let mut nodes: Vec<u32> = node_set.into_iter().collect();
    nodes.sort_unstable();
    let n = nodes.len();
    let index_of: HashMap<u32, usize> = nodes.iter().copied().enumerate().map(|(i, id)| (id, i)).collect();

    let mut out_adj = vec![Vec::new(); n];
    let mut in_degree = vec![0usize; n];
    let mut out_degree = vec![0usize; n];

    for &(src, dst) in edges {
        let u = index_of[&src];
        let v = index_of[&dst];
        out_adj[u].push(v);
        out_degree[u] += 1;
        in_degree[v] += 1;
    }

    Graph {
        n,
        out_adj,
        in_degree,
        out_degree,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cycle() {
        let graph = graph_from_edges(&[(1, 2), (2, 1)]);
        assert!(!is_dag(graph.n, &graph.out_adj));
    }

    #[test]
    fn detects_dag() {
        let graph = graph_from_edges(&[(1, 2), (2, 3)]);
        assert!(is_dag(graph.n, &graph.out_adj));
    }

    #[test]
    fn sink_pagerank_matches_readme() {
        let graph = graph_from_edges(&[(1, 2)]);
        let analysis = analyze_graph(&graph);
        assert!((analysis.pr_max - 0.649123).abs() < 1e-6);
        assert!((analysis.pr_min - 0.350877).abs() < 1e-6);
    }

    #[test]
    fn cycle_pagerank_is_uniform() {
        let graph = graph_from_edges(&[(1, 2), (2, 3), (3, 1)]);
        let analysis = analyze_graph(&graph);
        assert!((analysis.pr_max - 0.333333).abs() < 1e-6);
        assert!((analysis.pr_min - 0.333333).abs() < 1e-6);
    }

    #[test]
    fn max_degrees_example() {
        let graph = graph_from_edges(&[(1, 2), (2, 3), (3, 2)]);
        let analysis = analyze_graph(&graph);
        assert_eq!(analysis.max_in_degree, 2);
        assert_eq!(analysis.max_out_degree, 1);
    }
}
