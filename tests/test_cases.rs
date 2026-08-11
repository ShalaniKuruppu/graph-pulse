use graph_pulse::{analyze_graph, format_analysis, parse_graph};
use std::fs;
use std::path::PathBuf;

fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn test_case_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test_cases")
}

fn read_expected(name: &str) -> String {
    let path = test_case_dir().join(name);
    normalize_newlines(&fs::read_to_string(path).expect("read expected output"))
}

fn run_graph(name: &str) -> String {
    let csv = test_case_dir().join(format!("{name}.csv"));
    let graph = parse_graph(csv.to_str().unwrap()).expect("parse graph");
    normalize_newlines(&format_analysis(&analyze_graph(&graph)))
}

#[test]
fn graph1_matches_expected() {
    assert_eq!(run_graph("graph1"), read_expected("graph1_output.txt"));
}

#[test]
fn graph2_matches_expected() {
    assert_eq!(run_graph("graph2"), read_expected("graph2_output.txt"));
}

#[test]
fn graph3_degrees_and_dag_match_expected() {
    let expected = read_expected("graph3_output.txt");
    let got = run_graph("graph3");

    for (exp_line, got_line) in expected.lines().zip(got.lines()).take(3) {
        assert_eq!(got_line, exp_line);
    }
}
