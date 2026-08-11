use graph_pulse::{analyze_graph, format_analysis, parse_graph};
use std::env;
use std::io::{self, Write};
use std::process;

fn main() {
    let file_path = match env::args().nth(1) {
        Some(path) => path,
        None => {
            eprintln!("Usage: graph_solution <path-to-graph.csv>");
            process::exit(1);
        }
    };

    let graph = match parse_graph(&file_path) {
        Ok(graph) => graph,
        Err(err) => {
            eprintln!("Error reading graph: {err}");
            process::exit(1);
        }
    };

    let analysis = analyze_graph(&graph);
    let output = format_analysis(&analysis);

    io::stdout()
        .write_all(output.as_bytes())
        .expect("failed to write output");
}
