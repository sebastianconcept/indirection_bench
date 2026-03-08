# indirection_bench

Small Rust benchmark comparing **inlined** work (one function) vs **extracted** work (same logic behind an extra function call). Used to see how Criterion reports it and how profilers (callgrind, perf, Instruments) can make the difference visible.

## Quick start

```bash
cargo bench
```

Run the profile harness (for use under a profiler):

```bash
cargo run --release -- profile
```

## Interpreting results

- **Criterion** prints a confidence interval: `[low  estimate  high]` — the first and third values are the error bars.
- If the intervals for `inlined` and `extracted` overlap, there’s no statistically meaningful difference (often because the compiler inlined the helper).
- See [PROFILING.md](PROFILING.md) for using Valgrind (callgrind), `perf` / flame graphs, and macOS Instruments or dtrace to inspect call counts and CPU time.

## License

MIT — see [LICENSE](LICENSE).
