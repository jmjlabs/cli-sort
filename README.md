# cli-sort

A Rust implementation of Unix `sort` featuring pluggable sorting algorithms (`standard` driftsort, hand-rolled `merge`, `quick`, `heap`, and hash-based `random`), numeric ordering (`-n`), key/delimiter extraction (`-k`, `-t`), reverse (`-r`), case-folding (`-f`), and deduplication (`-u`).

---

## Architecture

```text
  files / stdin --> [ Line Ingestion: Vec<String> ]
                                 |
                                 v
               [ Comparator Pipeline (compare_lines) ]
                 1. Key extraction (-k, -t)
                 2. Mode: numeric (-n) | case-fold (-f) | lexicographic
                 3. Direction: asc | reverse (-r)
                                 |
                                 v
               [ Algorithm Dispatch (--algo / -R) ]
                 Standard | Merge | Quick | Heap | Random
                                 |
                                 v
               [ Optional Dedup (-u) ] --> BufWriter -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | Comparator pipeline (`compare_lines`), `merge_sort`, `quick_sort`, `heap_sort`, and unit tests. |
| `src/main.rs` | `clap` CLI options (`-u`, `-r`, `-n`, `-f`, `-k`, `-t`, `-R`, `--algo`), input loading, and output writing. |
| `tests/cli.rs` | End-to-end piped stdin tests verifying numeric, reverse, unique, and algorithm flags. |

---

## Design Decisions & Trade-Offs

- **Pluggable Sorting Engines:** Implementing `merge_sort` (stable, `O(N log N)` worst-case), `quick_sort` (in-place midpoint pivot), and `heap_sort` (`O(1)` extra space, `O(N log N)` worst-case) alongside Rust's default `slice::sort_by` lets users benchmark algorithmic behavior directly on real datasets.
- **`f64::total_cmp` for Numeric Sorting:** Avoids `NaN` panics while cleanly ordering negative, fractional, and non-numeric lines (falling back to `0.0` + lexicographic tie-breaker, matching GNU `sort -n`).
- **Post-Sort `dedup_by` with the Active Comparator:** Deduplicates using the exact active key/case comparator so `-u -k2 -t,` removes records that share the same sort key.

---

## Complexity & Performance Profile

| Algorithm | Time (Avg / Worst) | Extra Space | Stable? |
| --- | --- | --- | --- |
| `standard` | `O(N log N)` | `O(N)` | Yes |
| `merge` | `O(N log N)` | `O(N)` | Yes |
| `quick` | `O(N log N)` / `O(N^2)` | `O(log N)` | No |
| `heap` | `O(N log N)` | `O(1)` | No |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-sort -u words.txt
./target/release/cli-sort -t, -k2 -nr scores.csv
cat names.txt | ./target/release/cli-sort --algo heap -r

make test && make lint
```

---

## Key Engineering Learnings

- **Comparator Composition Cleanly Separates Policy from Algorithm:** Passing a single closure `F: Fn(&T, &T) -> Ordering` allows all four sorting engines to support `-n`, `-f`, `-r`, and `-k` with zero code duplication.
- **Midpoint Pivot Guards Against Pre-Sorted Inputs:** Swapping the middle element into the pivot slot prevents `O(N^2)` degradation on already-sorted files.
