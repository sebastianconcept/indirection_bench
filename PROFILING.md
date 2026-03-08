# Profiling the indirection benchmark

The benchmark compares **inlined** (work in one function) vs **extracted** (same work behind an extra call). Criterion often shows no difference because the compiler inlines the helper. These tools let you see call counts and CPU time so the indirection can become visible (especially if you force no-inline or use a build where inlining differs).

Build the release binary and run the profile harness (10 seconds of work):

```bash
cargo build --release
./target/release/indirection_bench profile
```

Use that same command under each profiler below.

---

## 1. Valgrind (Callgrind) — Linux

**Good for:** Call counts and estimated instruction/cache cost. No inlining → you see `do_some_work` in the call tree.

```bash
valgrind --tool=callgrind --dump-instr=yes ./target/release/indirection_bench profile
```

This writes `callgrind.out.<pid>`. View with:

- **kcachegrind** (GUI): `kcachegrind callgrind.out.<pid>`
- **callgrind_annotate** (CLI): `callgrind_annotate callgrind.out.<pid>` and look for `do_the_work_inlined`, `do_the_work_extracted`, `do_some_work`

**What to look for:** In “Call graph” or “Self” view, compare cost of the inlined path vs the extracted path; if the helper is not inlined, `do_some_work` will show up as a separate node with non-zero cost.

*Note: Valgrind is Linux-only; on macOS use Instruments or dtrace instead.*

---

## 2. perf (record / report) and FlameGraph — Linux

**Good for:** CPU sampling, call stacks, and flame graphs. Shows where time is spent and whether the extra call appears in the stack.

**Record (default 10s is enough if the harness is still running):**

```bash
perf record -g -F 999 ./target/release/indirection_bench profile
```

**Report (text):**

```bash
perf report
# or with full symbol resolution:
perf report --stdio
```

**Flame graph:**

```bash
# Clone the FlameGraph repo if needed:
# git clone https://github.com/brendangregg/FlameGraph

perf script | stackcollapse-perf.pl | flamegraph.pl > flamegraph.svg
# Open flamegraph.svg in a browser.
```

**What to look for:** In the flame graph or `perf report`, look for `do_the_work_inlined`, `do_the_work_extracted`, and `do_some_work`. If the extracted path is not inlined, you’ll see a distinct `do_some_work` frame (or an extra call level) under `do_the_work_extracted`.

---

## 3. DTrace — macOS

**Good for:** Sampling the process and inspecting call stacks from the command line.

**Sample user stacks for 10 seconds (match the harness duration):**

```bash
sudo dtrace -n 'profile-997 /pid == $target/ { @[ustack(100)] = count(); }' -p $(pgrep -f "indirection_bench profile" | head -1)
```

Or run the binary under dtrace and aggregate stacks:

```bash
sudo dtrace -n 'profile-997 /execname == "indirection_bench"/ { @[ustack(100)] = count(); }' -c './target/release/indirection_bench profile'
```

**What to look for:** The aggregated stacks will show `do_the_work_inlined` and `do_the_work_extracted` (and possibly `do_some_work` if not inlined). Compare the number of samples in each path.

---

## 4. Instruments (Time Profiler) — macOS

**Good for:** GUI timeline, call tree, and seeing inlined vs extracted in one place.

1. Open **Instruments** (Xcode → Open Developer Tool → Instruments).
2. Choose **Time Profiler**.
3. Set the target to your binary: click the target chooser, **Choose Target** → **Other**, then select `./target/release/indirection_bench`. In **Arguments**, add `profile`.
4. Start recording and let it run for the 10-second harness (or longer).
5. Stop and inspect the **Call Tree**. Enable **Invert Call Tree** and **Hide System Libraries** to focus on your code.

**What to look for:** Look for `do_the_work_inlined` and `do_the_work_extracted` (and `do_some_work`). Compare self time and number of samples; if the compiler didn’t inline the helper, `do_some_work` will appear as a separate frame under `do_the_work_extracted`.

---

## Making the indirection visible

If everything is inlined, all three tools will show nearly identical cost for both paths. To make the extra call visible:

- Add **`#[inline(never)]`** to `do_some_work()` in `src/lib.rs`, rebuild, and re-run the profiler; the extracted path should show an extra frame and possibly slightly more cost.
- Or build a **separate crate** that defines the helper and call across the crate boundary so the compiler doesn’t inline across modules.

Then compare again with Criterion, callgrind, perf, and Instruments to see the difference.
