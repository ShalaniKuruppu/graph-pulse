.PHONY: build test run verify clean

build:
	cargo build --release

test:
	cargo test

run: build
	./graph_solution test_cases/graph1.csv

verify: build
	./graph_solution test_cases/graph1.csv | diff -u test_cases/graph1_output.txt -
	./graph_solution test_cases/graph2.csv | diff -u test_cases/graph2_output.txt -
	./graph_solution test_cases/graph3.csv | diff -u test_cases/graph3_output.txt -

clean:
	cargo clean
