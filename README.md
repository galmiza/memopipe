# memopipe

**A high-performance memoization wrapper for line-oriented subprocesses.**

`memopipe` intercepts repetitive stdin, caching results in memory to avoid redundant subprocess execution. It is designed for high-throughput data pipelines where the same inputs appear frequently.

## Usage

Simply prefix any line-oriented command with `memopipe`. 

```bash
# Standard execution (redundant work for every duplicate line)
cat names.txt | espeak-ng -q --ipa

# Optimized execution (computes unique lines once)
cat names.txt | memopipe espeak-ng -q --ipa
```

**Output Example (via stderr):**
`568886/586480 hits (97.0%) | 17594 unique | ~380kb | 11.53s`

## The Story

I built this to process **hundreds of millions of rows** in a ClickHouse table. The task (phonemizing names) was CPU-intensive, but the data was highly repetitive. By wrapping the worker in `memopipe`, I bypassed the subprocess overhead for **97% of the dataset**, turning an intractable multi-day job into a task that finished in minutes.

## Benchmark: Processing "War & Peace"

Using the word list from *War & Peace* (~586k words, ~17k unique) to demonstrate the speedup:

### 1. Setup
```bash
curl -s "https://www.gutenberg.org/files/2600/2600-0.txt" | tr '[:upper:][:lower:]' '[:lower:]\n' | tr -cs 'a-z' '\n' > words.txt
```

### 2. Results
| Method | Command | Time |
| :--- | :--- | :--- |
| **Baseline** | `cat words.txt \| espeak-ng -q --ipa` | **4m 19s** |
| **Memopipe** | `cat words.txt \| memopipe espeak-ng -q --ipa` | **11s** |

**Performance gain:** ~23x faster by avoiding 568k redundant calls.

## Key Features

- **Low Overhead**: Written in Rust for minimal latency between pipes.
- **Real-time Metrics**: Prints hit rate, unique count, and memory usage to `stderr` on exit.
- **Drop-in Compatible**: Works with any deterministic, line-oriented CLI tool.
- **Quiet Mode**: Use `-q` or `--quiet` to suppress metrics for production scripts.

## How it Works

`memopipe` maintains an in-memory Hash Map of `input -> output`.
1. **On Hit**: Result is served instantly from memory.
2. **On Miss**: The line is sent to the child process, and the response is cached before being sent to `stdout`.

**Constraints:**
- The wrapped tool must be **line-oriented** (1 line in = 1 line out).
- The tool must be **deterministic** (same input = same output).

## Installation

```bash
cargo build --release
# Binary available at ./target/release/memopipe
```

## Roadmap
- [ ] **Bounded LRU Cache**: For processing datasets with massive cardinality.
- [ ] **Persistent Backend**: Optional Sled/SQLite storage to reuse cache across runs.
- [ ] **Distributed Cache**: Redis integration for multi-node worker pools.

## License
MIT