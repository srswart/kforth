# Phase 16 · Choosing a Wasm compiler

**Use direct emission for the Phase 17 browser compiler. Keep the existing CLI choices.** On all six programs, direct emission produced smaller files and reduced the estimated wait from source to first result. Once the bytes existed, neither route had a clear startup advantage. Two of six repeated-call comparisons favored direct emission under the [preregistered rule](../tech-direction/wasm-performance.md#phase-16--preregistered-comparison).

[Raw samples](phase-16-comparison.json) · [Browser coverage](phase-16.md) · [Lesson 82](../learning/phase-16.md#82--which-clock-matters) · [ADV-HOSTS-012](../../arrive/systems/081-freecast-core/advances/ADV-HOSTS-012.md)

## What the choice means

A backend translates the checked knotforth program into its executable form. `--target wasm` generates Rust and uses Cargo to make a Wasm module. `--target wasm-direct` emits a validated Wasm module inside knotforth. Both produce import-free browser modules. A browser or Node can run the bytes locally. A hosting platform such as wasmCloud is a separate deployment choice.

| Need | Choice today |
| --- | --- |
| Native command or WASI Preview 1 | Plain `kforth build` defaults to native. Select `--target wasi` for WASI. Both use Rust. |
| Existing browser build or reference behavior | Keep `--target wasm`. Its toolchain and work limits differ from the direct route. |
| Short edit-build cycles or an installed CLI without Cargo | Use `--target wasm-direct` for the [supported contract](../tech-direction/prototype-contract.md#direct-wasm-experiment). It reports unsupported programs without falling back. |
| Interactive commands, clicks or graphics | Use the playground interpreter. Compiling edited files inside the browser is [next](../roadmap.md#phase-17). |

The [parity suite](phase-16.md) exercises 59 portable programs, 247 public functions and 1,920 invocations. It also checks 20 rejected sources and an interactive-only fixture. Nine calls have intentionally different expectations. Direct image and text work limits cause five traps and four different subsequent reads. Keep the Rust reference for compatibility. A default change would need a separate decision about those limits and measurements on real browser projects.

## From source to a first result

Every timing is the **median [minimum–maximum]** of seven samples. Bold direct timings differ by at least 20% relative to Rust with disjoint ranges. The rule uses unrounded nanoseconds. It is descriptive. Bytes are exact sizes of entire modules, including other exports.

Build clocks include launching the CLI and file I/O. Cold means an empty working directory with dependencies already installed. Warm repeats the command there immediately. Cargo can reuse previous work. Direct emission writes and validates a module again. The direct warm median can therefore exceed its cold median, as it did for math. Times in milliseconds.

| Program | Route | Cold build | Warm build | Bytes |
| --- | --- | ---: | ---: | ---: |
| Math | Rust | 231.50 [210.93–560.62] | 32.38 [26.97–54.32] | 371 |
| Math | Direct | **3.92 [2.88–4.52]** | **4.54 [3.31–6.82]** | 120 |
| Numbers | Rust | 262.13 [177.14–292.55] | 30.24 [24.31–154.19] | 32,748 |
| Numbers | Direct | **4.58 [2.98–8.23]** | **4.03 [2.39–5.52]** | 515 |
| Branch | Rust | 209.96 [175.65–249.01] | 29.64 [24.57–96.77] | 337 |
| Branch | Direct | **4.06 [2.62–4.80]** | **3.22 [2.47–3.69]** | 144 |
| Buffer | Rust | 419.83 [326.44–508.31] | 27.41 [22.11–30.74] | 28,824 |
| Buffer | Direct | **4.85 [3.07–6.90]** | **3.25 [2.69–9.46]** | 876 |
| Cells | Rust | 445.03 [398.85–506.83] | 25.87 [22.86–30.29] | 43,104 |
| Cells | Direct | **3.43 [3.05–9.03]** | **3.21 [2.72–5.86]** | 2,024 |
| Output | Rust | 313.37 [293.76–455.70] | 24.62 [22.10–28.81] | 42,089 |
| Output | Direct | **4.22 [2.70–12.03]** | **3.65 [2.75–5.60]** | 1,095 |

Startup sums compilation, instantiation and first call within each round. Cold and warm estimates each add their own build time to that round's startup for identical bytes. Take the median **after** addition. For direct output, adding the individual stage medians would give 5.34 ms instead of 6.59 ms. Node process startup, reading the file into Node, preparing inputs and checking answers fall outside these sums. Times in milliseconds.

| Program | Route | Startup | Cold first result | Warm first result |
| --- | --- | ---: | ---: | ---: |
| Math | Rust | 0.749 [0.629–1.664] | 232.247 [211.558–561.922] | 33.129 [28.512–55.619] |
| Math | Direct | 0.795 [0.471–1.106] | **4.442 [3.630–5.531]** | **5.650 [3.949–7.794]** |
| Numbers | Rust | 1.088 [0.676–1.443] | 262.808 [177.896–293.801] | 30.996 [25.560–155.279] |
| Numbers | Direct | 0.727 [0.493–1.075] | **5.069 [3.697–9.310]** | **4.746 [3.327–6.595]** |
| Branch | Rust | 0.596 [0.416–0.760] | 210.476 [176.355–249.659] | 30.233 [25.078–97.423] |
| Branch | Direct | 0.606 [0.418–2.036] | **4.494 [3.560–6.321]** | **3.829 [3.412–5.578]** |
| Buffer | Rust | 1.242 [1.058–4.482] | 421.822 [327.502–512.788] | 28.893 [23.177–35.223] |
| Buffer | Direct | 1.086 [0.601–1.961] | **6.548 [3.689–7.984]** | **4.786 [3.314–11.417]** |
| Cells | Rust | 1.248 [1.124–3.145] | 448.175 [400.070–507.958] | 27.816 [23.981–31.752] |
| Cells | Direct | 0.750 [0.664–5.089] | **4.153 [3.882–9.730]** | **3.956 [3.408–8.396]** |
| Output | Rust | 1.369 [0.946–5.962] | 319.337 [295.152–456.643] | 28.003 [24.635–30.176] |
| Output | Direct | 1.067 [0.771–4.420] | **6.593 [4.996–12.942]** | **5.973 [4.272–8.074]** |

## When the module already exists

For one million calls, the direct buffer median fell by 73% and output by 66%. Math rose by 28%, with overlapping ranges. The other three median reductions also lack clear separation. The cells median fell by 31%, yet the slowest direct batch took 73.38 ms against a Rust maximum of 63.68 ms. Signed division missed the magnitude threshold as well as overlapping. Every batch includes the JavaScript loop, typed arrays and host boundary. Output includes UTF-8 production inside Wasm. Reading bytes into JavaScript, displaying text and drawing a UI are separate costs.

| Program | Rust, ms | Direct, ms | Median change | Rule |
| --- | ---: | ---: | ---: | --- |
| Math | 13.04 [9.42–24.29] | 16.65 [10.97–28.38] | +27.6% | Overlap |
| Numbers | 13.14 [9.66–17.09] | 10.54 [9.16–12.80] | -19.8% | Overlap |
| Branch | 10.73 [7.53–20.77] | 8.35 [8.01–30.46] | -22.2% | Overlap |
| Buffer | 65.41 [52.68–85.95] | 17.53 [12.66–21.26] | -73.2% | Direct faster |
| Cells | 56.80 [52.61–63.68] | 39.47 [34.87–73.38] | -30.5% | Overlap |
| Output | 40.79 [36.65–46.08] | 13.81 [11.82–22.89] | -66.2% | Direct faster |

Individual startup clocks below use **microseconds**. Math instantiation cleared the rule by a gap of just 0.36 µs between ranges. The first cells call also cleared it. Neither isolated result carried through to total startup.

| Program | Route | Compile | Instantiate | First call |
| --- | --- | ---: | ---: | ---: |
| Math | Rust | 461.411 [374.010–1349.028] | 154.892 [90.445–600.138] | 102.353 [88.653–602.131] |
| Math | Direct | 562.391 [282.042–749.502] | **73.290 [57.937–90.085]** | 168.042 [104.497–267.600] |
| Numbers | Rust | 676.673 [423.924–769.211] | 181.702 [109.453–452.722] | 198.437 [142.923–247.791] |
| Numbers | Direct | 464.135 [317.395–862.971] | 84.266 [69.223–215.212] | 128.152 [103.635–177.896] |
| Branch | Rust | 411.876 [246.910–581.550] | 115.262 [73.740–148.852] | 94.241 [90.806–115.803] |
| Branch | Direct | 399.367 [256.544–955.670] | 69.684 [49.644–533.463] | 113.780 [108.813–802.040] |
| Buffer | Rust | 645.736 [387.700–3779.445] | 110.125 [104.366–195.813] | 530.674 [472.798–888.169] |
| Buffer | Direct | 671.915 [318.867–1561.857] | 116.735 [87.340–416.083] | 229.794 [174.351–489.482] |
| Cells | Rust | 574.570 [499.888–2502.715] | 129.715 [118.768–187.651] | 535.371 [445.807–1098.533] |
| Cells | Direct | 421.331 [380.389–4281.316] | 121.031 [111.517–483.944] | **170.084 [158.758–323.504]** |
| Output | Rust | 556.513 [427.630–3925.439] | 126.960 [112.368–716.903] | 420.529 [363.224–1320.055] |
| Output | Direct | 791.044 [469.503–4070.967] | 146.158 [101.752–327.901] | 175.493 [147.711–409.683] |

## Correctness and limits

- The [protocol](../tech-direction/wasm-performance.md) was frozen at `e6fbf67` before the run at `223ffab`. The [harness](../../tests/perf/run.mjs) checked every input table and rejected 12 constant substitutions before timing. It checked 92,400,084 first, warmup and measured return values. Traps, recovery, state reads and byte checks run outside the timed loops. All distinct output scalars were checked before timing, then the last published bytes at each stage.
- Each target used the same release CLI and source within a pair. Module digests matched preflight, cold and warm builds throughout. The four original math and numbers binaries were byte-identical to [Phase 15](phase-15-comparison.json). Their changed timings illustrate run-to-run variability. The comparison here always uses the new, matched Rust reference.
- All observations remain in the record. Round 1 of numbers included a 154.19 ms Rust rebuild. Both routes had their slowest branch batch in round 4. A 4.28 ms direct compilation in cells round 4 widened its startup range. These zero-based round numbers identify unusual samples. The clocks cannot determine whether scheduling, engine behavior or another cause explains the delays.
- Results describe one quiet shared Linux x64 host, AMD EPYC 9V74, Rust and Cargo 1.100.1, Node 24.22.3 and V8 13.6. OS caches were retained and no extra Rust flags were set. Neither browser speed nor phone latency follows from Node results. Large projects, image processing, concurrent workloads and worker startup require separate measurements. Before changing defaults, repeat on target devices and measure the editor through the first visible result, including the cost of loading the compiler itself.

## Separate terminal runs

These process times include loading definitions, printing each stack and dropping results. Only the original two programs have REPL trials. Times in milliseconds.

| Program | One input | 100 inputs |
| --- | ---: | ---: |
| Math | 4.75 [2.66–8.98] | 10.33 [7.55–16.73] |
| Numbers | 4.10 [3.03–10.47] | 13.94 [10.54–18.45] |

## Reproduce

Use a clean checkout, the [Rust targets](../development.md#test-all-three-hosts), cached locked dependencies, Git and Node 22 or newer. Run on a quiet machine. Keep the output file outside the tracked sources. Use `node tests/perf/run.mjs --report docs/evaluations/phase-16-comparison.json` to inspect this run without rebuilding.

```sh
cargo build --release --locked
node tests/perf/perf.test.mjs
node tests/perf/run.mjs --full > target/phase-16.json
node tests/perf/run.mjs --report target/phase-16.json
```

The [raw record](phase-16-comparison.json) includes tool versions, CLI and source hashes, input hashes, preflight results and every paired round. The reporter rejects missing or reordered pairs, changed modules, missing verified calls and invalid clocks. The original `--baseline` and `--compare` commands retain the Phase 15 workload. Run the browser checks separately as described in the [coverage report](phase-16.md).
