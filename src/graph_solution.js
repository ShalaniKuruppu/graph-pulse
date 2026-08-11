#!/usr/bin/env node
"use strict";

const fs = require("fs");

const DAMPING = 0.85;
const ITERATIONS = 20;

function parseGraph(filePath) {
  const text = fs.readFileSync(filePath, "utf8");
  const edges = [];
  const nodeSet = new Set();

  for (const rawLine of text.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line) continue;
    const comma = line.indexOf(",");
    if (comma < 0) {
      throw new Error(`Invalid edge line: ${line}`);
    }
    const src = Number(line.slice(0, comma));
    const dst = Number(line.slice(comma + 1));
    if (!Number.isInteger(src) || !Number.isInteger(dst) || src < 0 || dst < 0) {
      throw new Error(`Invalid edge values: ${line}`);
    }
    edges.push([src, dst]);
    nodeSet.add(src);
    nodeSet.add(dst);
  }

  const nodes = Array.from(nodeSet).sort((a, b) => a - b);
  const indexOf = new Map(nodes.map((id, i) => [id, i]));
  const n = nodes.length;

  const outAdj = Array.from({ length: n }, () => []);
  const inDegree = new Array(n).fill(0);
  const outDegree = new Array(n).fill(0);

  for (const [src, dst] of edges) {
    const u = indexOf.get(src);
    const v = indexOf.get(dst);
    outAdj[u].push(v);
    outDegree[u] += 1;
    inDegree[v] += 1;
  }

  return { n, outAdj, inDegree, outDegree };
}

function isDag(n, outAdj) {
  // 0 = unvisited, 1 = visiting, 2 = done
  const state = new Uint8Array(n);
  const stack = [];

  for (let start = 0; start < n; start++) {
    if (state[start] !== 0) continue;
    stack.push([start, 0]);
    state[start] = 1;

    while (stack.length > 0) {
      const frame = stack[stack.length - 1];
      const [u, edgeIdx] = frame;
      const neighbors = outAdj[u];

      if (edgeIdx < neighbors.length) {
        frame[1] = edgeIdx + 1;
        const v = neighbors[edgeIdx];
        if (state[v] === 1) return false;
        if (state[v] === 0) {
          state[v] = 1;
          stack.push([v, 0]);
        }
      } else {
        state[u] = 2;
        stack.pop();
      }
    }
  }

  return true;
}

function maxValue(arr) {
  let max = 0;
  for (let i = 0; i < arr.length; i++) {
    if (arr[i] > max) max = arr[i];
  }
  return max;
}

function pageRank(n, outAdj, outDegree) {
  if (n === 0) return { max: 0, min: 0 };

  const teleport = (1 - DAMPING) / n;
  let pr = new Float64Array(n);
  for (let i = 0; i < n; i++) pr[i] = 1 / n;
  let next = new Float64Array(n);

  for (let iter = 0; iter < ITERATIONS; iter++) {
    let danglingMass = 0;
    for (let i = 0; i < n; i++) next[i] = teleport;

    for (let u = 0; u < n; u++) {
      const rank = pr[u];
      if (outDegree[u] === 0) {
        danglingMass += rank;
      } else {
        const share = (DAMPING * rank) / outDegree[u];
        const neighbors = outAdj[u];
        for (let k = 0; k < neighbors.length; k++) {
          next[neighbors[k]] += share;
        }
      }
    }

    const danglingShare = (DAMPING * danglingMass) / n;
    for (let i = 0; i < n; i++) next[i] += danglingShare;

    const tmp = pr;
    pr = next;
    next = tmp;
  }

  let max = pr[0];
  let min = pr[0];
  for (let i = 1; i < n; i++) {
    const v = pr[i];
    if (v > max) max = v;
    if (v < min) min = v;
  }
  return { max, min };
}

function formatFloat(x) {
  return x.toFixed(6);
}

function main() {
  const filePath = process.argv[2];
  if (!filePath) {
    console.error("Usage: graph_solution <path-to-graph.csv>");
    process.exit(1);
  }

  const { n, outAdj, inDegree, outDegree } = parseGraph(filePath);
  const dag = isDag(n, outAdj);
  const maxIn = maxValue(inDegree);
  const maxOut = maxValue(outDegree);
  const { max: prMax, min: prMin } = pageRank(n, outAdj, outDegree);

  process.stdout.write(
    `is_dag: ${dag ? "true" : "false"}\n` +
      `max_in_degree: ${maxIn}\n` +
      `max_out_degree: ${maxOut}\n` +
      `pr_max: ${formatFloat(prMax)}\n` +
      `pr_min: ${formatFloat(prMin)}\n`
  );
}

main();
