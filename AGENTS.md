# AGENTS.md - guide for anyone working on this repo

## What this repo is
Alif 5.4.0: an Arabic programming language written in C++, with a lexer, a parser, an interpreter and a standard library.
Current direction: move parts of the language to **Rust**, and move whatever Alif can express into **Alif**, keeping C++ only as the reference to compare against.

## This file is the single source of truth
Every instruction the owner gives is appended here as a rule, in English, in his own meaning, and is followed before any work starts. If a later instruction contradicts an earlier rule, the rule is updated rather than both being left in place.

### Standing instructions from the owner (recorded as given)
- Port the language in order: parser, compiler/codegen, eval loop, object model, runtime services, modules, CLI. Work through the whole language until it is done and never idle waiting for a reply.
- Every stage is gated on equivalence (token stream, identical program output on all 14 programs, error messages included) and measured on the 6 benchmarks plus lexbench, with the delta reported per stage.
- Never break the C++ build. Keep the Rust path behind a flag (USE_RUST_LEXER and its successors) until its gate passes.
- The C++ side is the reference to compare against, never a place to write new code.
- `problems-لغة-ألف.md` lists every defect in the language itself, one or two lines each (symptom, file/function, status, repro). It stays in Arabic.
- Commit messages stay in Arabic.

## Never commit on a red build
Every commit goes through `scripts/commit-if-green.sh "message" <paths>`. It builds the C++ interpreter, runs every `tests/*.alif` against its `.expected`, and commits only if both pass; a red build or a failing test commits nothing. Use it instead of `git commit` so the check is not something anyone has to remember.

## Two rules that sit next to the governing rule

**1. Every finished part ships with a test.** A runnable program in `tests/` plus its `.expected` output, added in the same commit as the part itself. Nothing counts as done without one.

**2. Clean, short, no repetition.** One implementation per behaviour: shared helpers instead of copies, no duplicated rule living on both the C++ and the Rust side, and no dead or commented-out code left behind. His instruction: when Rust is done, the C++ is removed, not kept. While a part is being ported the C++ copy stands as the reference, and it is deleted in the same change that makes the Rust one pass its gate. The equivalence evidence - the token and AST dumps and the recorded numbers - is committed before the C++ side is removed, because after the removal that evidence is the only thing left to compare against. This applies to new code and to anything being touched.

## The governing rule
Write in Alif anything the language can express, even if it is slower today (it gets faster as the runtime improves).
What Alif cannot reach (libm, system calls, the lexer core, the object model, what the interpreter itself needs) is written in Rust.
C++ stays a reference for comparison only and is never chosen for new code.

## Build
- C++ path: `cd linuxBuild && make release -j4` -> `build/alif`
- Rust-lexer path: `cd linuxBuild && rm -f build/alif && make USE_RUST_LEXER=1 -j4` -> `build/alif` (Rust lexer; the C++ one stays available as `alifTokenizer_get_cpp`)
- Rust lexer library: `/workspace/alif-port/abiport` (staticlib+cdylib); Rust parser: `/workspace/alif-port/parser`
- Rust-parser path: build the crate (`cargo build --release` in `/workspace/alif-port/parser`, then compile
  `bridges.cpp` to `parser/bridges.o`), then `cd linuxBuild && rm -f build/obj/AlifCore/Objects/AlifParser.o && make USE_RUST_PARSER=1 -j4`.
  Removing that object is required when switching the flag: make does not track it, and a stale object leaves the
  link either undefined or pointed at the wrong parser.
- If the numbers look 5-6x slower than they should: check `nm build/obj/Alif/Alif.o | grep mcount` (stale profiling objects left in the tree).

## Gates (nothing counts as ported until it passes)
1. **Token dump**: `/workspace/tokdump/tokdump <file>` against `/tmp/rdump <file>` (the Rust lexer on the same input) - must match byte for byte.
2. **AST dump**: `/tmp/astdump <file>` (the C++ parser) - the reference for the Rust parser.
3. **Program output**: identical output from the C++ build and the Rust build, with memory addresses normalised (`0x[0-9a-f]*`), error messages included.
4. **Measurement**: `benchmarks/b1..b6`, three runs each, `/workspace/lexbench/lexbench.alif`, five runs
   (`ALIF_LEX_BENCH=1 ./alif-lex <file>` for Rust, `/workspace/tokdump/tokbench <file> 5` for C++), and the parse-only
   benchmark on the same file (`benchmarks/parsebench/`, `./parsebench <file> 5` from `linuxBuild/build`).

## Codegen stage gates (built before the port starts)
1. **Code dump**: `codedump <file>` (built like the tree dump, see `benchmarks/codegen/README.md`) prints the
   generated code in a normalized form - flags, stack size, consts and names, the bytecode as raw code units,
   the exception table - with no addresses. The C++ compiler and the Rust compiler must print identical output.
   The dump must also be deterministic and exit 0: two runs on the same file have to be byte-identical, and
   any pointer or address that reaches the output is a bug in the dump, not noise to tolerate.
2. **Program output**: the same 14-program comparison used for the parser.
3. **Measurement**: `codebench --compile <file>` (parse plus compile, no execution), C++ first, then Rust,
   reported as a delta per part.

## What is ported and what is not
- **Lexer: fully ported to Rust**, equivalent on 14 programs plus 4 error tests (identical token dumps, identical program output).
  Measured: lexbench 596,201 tokens - C++ 502.7 ms (mean) against Rust 17.7 ms.
- **Parser: ported to Rust and equivalent.** All 250 rule functions are translated by `parser/tools/cxx2rust.py`; the Rust parser
  produces a tree identical to the C++ one on every file in the repo, and the whole interpreter built with
  `USE_RUST_PARSER=1` prints identical output on all 14 programs. Measured on parsebench: see the numbers below.
- **Codegen: work in progress.** The gates exist (codedump and codebench above), the compiler's state structs are mirrored in
  Rust and verified 33/33 against the C++ layout, the 26 `_alifCompiler_*` accessors are bridged and compile, and the
  translator emits all 30 of AlifCompile.cpp's functions. 264 compiler errors remain in the generated code; nothing
  is swapped in yet, so the C++ compiler still produces all bytecode.
- **Time module: the arithmetic moved to Rust (not wired in yet).** `rust-port/time` converts epoch seconds to
  the time fields (UTC) and reproduces `checktm`'s Arabic validation messages; everything that calls the OS
  (localtime, clock_gettime, sleep) stays in C++. Parity: `cargo test --release` matches `الوقت.وقت()` from the
  C++ build under TZ=UTC on 13 timestamps, plus leap years and a pre-1970 timestamp. Throughput: 16.93 ns per
  conversion (`cargo run --release --example bench`).
- **Math module: ported to Rust (not wired in yet).** `rust-port/math` holds sin/cos/tan/abs/sqrt/exp/log/ceil/floor,
  degrees/radians, dist, factorial, gcd, lcm and the constants, with the same libm calls as C++.
  Parity: `cargo test --release` compares 88 values produced by the C++ build via
  `rust-port/math/tools/gen_golden.alif` (`tests/golden.txt`), bit-exact. Throughput
  (`cargo run --release --example bench`): sin 7.90 ns, sqrt 1.77, log 3.07, exp 3.34, degrees 0.53 per call.
  The golden avoids exponent notation: Alif prints it with an Arabic letter instead of `e`
  (logged in problems-لغة-ألف.md).
- **Random core: ported to Rust (not wired in yet).** `rust-port/random` holds MT19937 with CPython's seeding
  (`from_int` splits a non-negative seed into 32-bit words), `random()` and `getrandbits(k)` for k <= 32.
  Parity: `cargo test --release` compares against values produced by the C++ build via
  `rust-port/random/tools/gen_golden.alif` (`tests/golden.txt`). Throughput: 1.95 ns per 32-bit draw,
  5.67 ns per `random()` (`cargo run --release --example bench`); the interpreter path costs about 100 ns
  per call, so the call overhead, not the generator, is what a swap removes.
- **Standard library: work in progress in Alif.** The inventory is in `documents/مخزون_المكتبة_في_ألف.md`.
  Done: `اجمع` in `library/الدوال_المنطقية.aliflib`, parity-tested against the C++ builtin in `tests/t7_sum_parity.alif`;
  cost `stdlib/bench_sum_lib.alif` (2,000,000 ints: C++ 24.9-25.2 ms, Alif 64.4-64.8 ms, 2.6x).
  Done: `ثلاثي` and `اسي` in `library/العشوائي.aliflib`, parity-tested against CPython `random` in `tests/t8_random_dist.alif`
  (exact float equality; the C++ random core is a port of CPython's, so CPython is the reference for the distribution layer);
  cost `stdlib/bench_random_dist.alif` (300,000 calls: عشوائي 30-32 ms, منتظم 50 ms, ثلاثي 87 ms, اسي 63 ms).
  Done: `عينة` (sample) in `library/العشوائي.aliflib`, parity-tested against CPython `random.sample` in `tests/t9_sample.alif`
  (both of CPython's branches: pool for small populations, set for large ones).
  Done: `اقصى`/`ادنى` (max/min) in `library/الدوال_المنطقية.aliflib`, 13 parity cases in `tests/t12_minmax.alif`
  (args, iterable, key, strings, empty-iterable message); cost `stdlib/bench_minmax.alif`
  (500,000 items: C++ 8.4-8.6 ms, Alif 24.0-25.8 ms, 2.9x). `default=` works in the Alif version; the C++ path
  returns without setting an exception (logged in problems-لغة-ألف.md).
  Done: `مرتب` (sorted, stable: key+position decoration then quicksort, `key=`/`reverse=` supported) in
  `library/الدوال_المنطقية.aliflib`, parity-tested on 13 cases in `tests/t11_sorted.alif`; cost
  `stdlib/bench_sorted_lib.alif` (20,000 ints: C++ 2.9-3.0 ms, Alif 68.3-69.5 ms, 23.5x). It stays in Alif by decision.
  Call library functions by their qualified name (`الدوال_المنطقية.مرتب`): a bare `مرتب(...)` resolves to the C++ builtin.
  Done: `منسق` (asctime) in `library/تنسيق_الوقت.aliflib`, byte-identical to the C++ one on 22 cases in `tests/t10_asctime.alif`
  (all seven weekdays, all twelve months, padding, midnight, year 1900); cost `stdlib/bench_asctime.alif`
  (200,000 calls: C++ 136-154 ms, Alif 236-241 ms, about 1.6x). Note the weekday mapping: Alif's tuple starts at Monday,
  the C++ table starts at Sunday, so the Alif version adds one and wraps.

## Measured numbers
- lexbench (596,201 tokens): C++ 502.7 ms, Rust 17.7 ms (mean of 5 runs).
- parsebench, same file (48,400 statements): C++ best 699.0 ms, Rust best 728.1 ms (5 runs each, after tuning).
  Lexing is about 500 ms of the C++ total and about 18 ms of the Rust one, so the Rust parser itself is roughly
  710 ms against the C++ ~200 ms: about 3.5x slower, which is the number the parser stage starts from.
- The six benchmarks (ms, mean of 3 runs, Rust/C++): b1 742/773, b2 1481/1502, b3 782/805, b4 797/770, b5 902/883, b6 942/941.
- Cost of writing it in Alif: a sum loop 2.25x, a sort with slicing and calls 30x.

## Tests
`tests/` holds programs with expected output (`.expected`), and `defects/` holds a reproduction of each defect.
Run with: `./linuxBuild/build/alif tests/tN_*.alif` and compare against the expected file.

## Known problems
`problems-لغة-ألف.md` - every defect in the language itself and its status.

### No Android build exists
There is no Android build in this repo at all: no Android project files, no NDK configuration and no
CMake target for it. Adding one is new work, not a CI change.

### Known gap: CI covers Linux only
CI builds and tests three paths on Linux: the C++ one, `USE_RUST_LEXER=1` and `USE_RUST_PARSER=1`,
each running every test against its `.expected`. The macOS job builds the C++ path only and the
Windows job is unchanged: neither has a Rust path wired up yet (the bridges would have to be built
with clang-cl and the MSVC toolchain respectively). This is a gap, not a decision to keep them
C++-only forever.

## Practical notes
- Do not edit `/memory`, and do not push to the remote repository.
- The repo contains earlier modified files that are not our work: add only your own paths to git, never `git add -A`.
- Traps, measurements and working steps are kept in `rust-port/NOTES.md` (the Rust crates live in
  `rust-port/`; `rust-port/build.sh` builds the libraries the Rust make paths need).
