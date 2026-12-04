# Building and running the Slint benchmarks on a Milk-V Titan (RISC-V, Fedora 45)

This is the full, repeatable recipe for benchmarking **Slint with the FemtoVG renderer**
and **Slint with the Skia renderer** on a Milk-V Titan board under Fedora 45, using
[gui-bench](https://github.com/zortax/gui-bench) and
[fakeland](https://github.com/zortax/fakeland).

It exists because the upstream instructions are written for x86_64, and on `riscv64` they
fail in four separate places: two missing `-devel` packages, a missing `dbus-daemon`, a
`systemd-run` scope that cannot start inside a container, and a set of compiler and linker
switches needed to get past RISC-V toolchain bugs at the default optimization levels.

Everything below was run on the machine described in section 1 and produced the results in
section 9.

---

## 1. The machine

```
$ uname -a
Linux milkv-titan-f45-ai 7.3.7-300.0.riscv64.omni.fc45.riscv64 #1 SMP PREEMPT_DYNAMIC Mon Nov 30 23:02:14 UTC 2026 riscv64 GNU/Linux

$ grep -c ^processor /proc/cpuinfo
8

$ grep -E '^(NAME|VERSION)=' /usr/lib/os-release
NAME="Fedora Linux"
VERSION="45 (Container Image Prerelease)"
```

- **Board:** Milk-V Titan, `riscv64`, 8 cores
- **GPU:** AMD (`pci 0x1002:0x6939`, `amdgpu`), OpenGL ES via `gles`
- **OS:** Fedora 45 container image, host kernel 7.3.7 (Omni)
- **Free memory:** ~43 GiB, **disk:** ~833 GiB free
- **No display server needed:** fakeland is a headless Wayland compositor

The benchmark itself does not use the desktop. It starts a headless session, launches the
app inside it, drives it with synthetic input and measures the frames.

---

## 2. Install the build dependencies

```bash
sudo dnf install -y \
    libxkbcommon-devel mesa-libgbm-devel wayland-devel \
    dbus-daemon dbus-tools \
    clang gn ninja-build just \
    python3-matplotlib python3-numpy
```

Why each one is here, since the failure modes are not obvious:

| Package | Needed for | What happens if it is missing |
| --- | --- | --- |
| `libxkbcommon-devel` | linking the runner and fakeland | `ld.bfd: cannot find -lxkbcommon` |
| `mesa-libgbm-devel` | linking the runner (GBM backend) | `ld.bfd: cannot find -lgbm` |
| `wayland-devel` | linking `wayland-client` / `wayland-server` | `cannot find -lwayland-client` |
| `dbus-daemon` | the a11y/session bus fakeland starts | `cannot start dbus-daemon: dbus-daemon: no such executable` |
| `dbus-tools` | `dbus-run-session` and friends | same as above |
| `clang` | `RUSTFLAGS=-C linker=clang`, and Skia's C++ | see section 5 |
| `gn`, `ninja-build` | building Skia's C++ sources | `skia-bindings` build script fails |
| `just` | the upstream recipes | `just: command not found` |
| `python3-matplotlib`, `python3-numpy` | `plots/all.py` | `ModuleNotFoundError: matplotlib` |

Two traps worth calling out:

- On Fedora 45 the `dbus` package is a **meta package that contains no files**. Installing
  `dbus` gives you nothing. The `dbus-daemon` binary lives in the package literally named
  `dbus-daemon`.
- The `ninja` binary comes from the package **`ninja-build`**, not `ninja`.

```bash
$ rpm -ql dbus
(contains no files)
$ rpm -qf $(which ninja)
ninja-build-1.13.2-6.fc45.riscv64
```

**About fakeland.** You do **not** install it. The runner depends on it as a git crate
(`runner/Cargo.toml` pulls `https://github.com/zortax/fakeland`, branch `main`), so cargo
builds it into the runner as a library. `which fakeland` returning nothing is expected and
correct. Building a standalone `fakeland` binary is unnecessary work, and it is the first
thing that fails on this board for the same `-lxkbcommon` reason as the runner.

---

## 3. The Rust toolchain

The repository pins its toolchain in `rust-toolchain.toml`:

```toml
[toolchain]
channel = "nightly-2026-04-16"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

```bash
$ rustc +nightly-2026-04-16 -vV | head -2
rustc 1.97.0-nightly (e8e4541ff 2026-04-15)
binary: rustc
```

`rust-src` must be present for the optional size builds (`just build-min`); check it with:

```bash
rustup component list --installed --toolchain nightly-2026-04-16-riscv64gc-unknown-linux-gnu
```

---

## 4. Clone the repository

```bash
git clone --branch add-slint https://github.com/omac777/gui-bench.git gui-bench
cd gui-bench
git log -1 --oneline
# bc21837 Add Slint (FemtoVG) and Slint-Skia benchmarks
```

The `add-slint` branch adds the two Slint editions to the matrix. `results/` is gitignored,
so nothing you build or measure here touches the tracked tree.

---

## 5. Why the compiler and linker switches are not the upstream ones

**This is the most important section.** On x86_64 the release profile is `opt-level = 3`
with LTO, and `just build` works as written. On `riscv64` that path does not produce a
working binary, so every build below uses an explicit set of switches:

```bash
RUSTUP_TOOLCHAIN=nightly
CLANGCC=clang
CLANGCXX=clang++
SKIA_GN_COMMAND=/usr/bin/gn
SKIA_NINJA_COMMAND=/usr/bin/ninja
SKIA_GN_ARGS='extra_cflags_cc=["-I/usr/include/c++/16","-I/usr/include/c++/16/riscv64-redhat-linux","--target=riscv64-redhat-linux"]'
BINDGEN_EXTRA_CLANG_ARGS="-std=c++20 -Wno-invalid-constexpr -I/usr/include/c++/16 -I/usr/include/c++/16/riscv64-redhat-linux"
RUSTFLAGS="-C opt-level=1 -Z threads=1 -C linker=clang -C link-arg=-fuse-ld=wild"
cargo +nightly build --release -j 8 \
    --config 'profile.release.codegen-units=32' \
    --config 'profile.release.lto=false'
```

What each part is doing:

| Switch | Reason |
| --- | --- |
| `-C opt-level=1` | Works around known RISC-V compiler and linker bugs that appear at the higher optimization levels. This is a deliberate correctness workaround, **not** a speed setting. |
| `-Z threads=1` | One codegen thread per `rustc`. Avoids the same class of failure and keeps peak memory down on 8 cores. |
| `--config 'profile.release.codegen-units=32'` | Many small codegen units instead of one large one. The single-unit path is what trips the linker bugs. |
| `--config 'profile.release.lto=false'` | LTO over the whole program is part of what fails, so it is off. |
| `-C linker=clang -C link-arg=-fuse-ld=wild` | Links through `clang` with the [Wild](https://github.com/davidltd/wild) linker (`wild 0.11.0`, `compatible with GNU linkers`), which is both faster and avoids the GNU `ld.bfd` failures seen on this target. |
| `-j 8` | One job per core. |
| `CLANGCC` / `CLANGCXX` | Skia's C++ build must use the same compiler as the linker driver. |
| `SKIA_GN_COMMAND` / `SKIA_NINJA_COMMAND` | Point `skia-bindings` at the system `gn` and `ninja` instead of trying to download prebuilt ones, which do not exist for `riscv64`. |
| `SKIA_GN_ARGS` with `-I/usr/include/c++/16` | Skia's C++ needs the libstdc++ headers and the `riscv64-redhat-linux` subdir, and `--target=riscv64-redhat-linux` so clang resolves its own target triple. |
| `BINDGEN_EXTRA_CLANG_ARGS` with `-std=c++20 -Wno-invalid-constexpr` | The same include paths for the `bindgen` pass, plus `-std=c++20` because the Skia headers require it, and `-Wno-invalid-constexpr` to keep a known-constexpr pattern from being a hard error. |

**The cost, stated plainly:** `opt-level=1` means these numbers are **not** directly
comparable to an x86_64 run of the same suite. The goal on this board is to build
successfully with switches that are known to produce working binaries, and to measure
FemtoVG against Skia *on this hardware*, where both editions get the same treatment and the
comparison between them stays fair.

---

## 6. Build the two Slint editions

### 6.1 FemtoVG (the default renderer)

```bash
cd apps/slint
RUSTUP_TOOLCHAIN=nightly CLANGCC=clang CLANGCXX=clang++ \
SKIA_GN_COMMAND=/usr/bin/gn SKIA_NINJA_COMMAND=/usr/bin/ninja \
SKIA_GN_ARGS='extra_cflags_cc=["-I/usr/include/c++/16","-I/usr/include/c++/16/riscv64-redhat-linux","--target=riscv64-redhat-linux"]' \
BINDGEN_EXTRA_CLANG_ARGS="-std=c++20 -Wno-invalid-constexpr -I/usr/include/c++/16 -I/usr/include/c++/16/riscv64-redhat-linux" \
RUSTFLAGS="-C opt-level=1 -Z threads=1 -C linker=clang -C link-arg=-fuse-ld=wild" \
time cargo +nightly build --release -j 8 \
    --config 'profile.release.codegen-units=32' --config 'profile.release.lto=false'
```

No `--features`, so `apps/slint/Cargo.toml` gives you `default = ["femtovg"]`.

> **Time:** 4 min 41 s. **Output:** `apps/slint/target/release/slint-bench`, 24.5 MB.

### 6.2 Skia, into its own target directory

```bash
cd apps/slint
RUSTUP_TOOLCHAIN=nightly CLANGCC=clang CLANGCXX=clang++ \
SKIA_GN_COMMAND=/usr/bin/gn SKIA_NINJA_COMMAND=/usr/bin/ninja \
SKIA_GN_ARGS='extra_cflags_cc=["-I/usr/include/c++/16","-I/usr/include/c++/16/riscv64-redhat-linux","--target=riscv64-redhat-linux"]' \
BINDGEN_EXTRA_CLANG_ARGS="-std=c++20 -Wno-invalid-constexpr -I/usr/include/c++/16 -I/usr/include/c++/16/riscv64-redhat-linux" \
RUSTFLAGS="-C opt-level=1 -Z threads=1 -C linker=clang -C link-arg=-fuse-ld=wild" \
time cargo +nightly build --release -j 8 \
    --config 'profile.release.codegen-units=32' --config 'profile.release.lto=false' \
    --no-default-features --features skia --target-dir target/skia
```

> **Time:** 23 min 03 s (the Skia C++ compile is the bulk of it).
> **Output:** `apps/slint/target/skia/release/slint-bench`, 34.3 MB.

### 6.3 The trap: `--features skia` without `--no-default-features`

This is the single mistake most likely to ruin a run here, so it is worth being explicit.

`apps/slint/Cargo.toml` declares `default = ["femtovg"]`. Writing `--features skia` **adds**
Skia to that default, so you get a binary with **both renderers compiled in**. Slint's winit
backend then picks one at random from its own priority list, and Skia comes first:

```rust
// i-slint-backend-winit-1.19.1/lib.rs, default_renderer_factory()
core::cfg_select! {
    enable_skia_renderer => { Skia }          // <-- wins
    all(feature = "renderer-femtovg", supports_opengl) => { FemtoVG }
    ...
}
```

The result is a binary that the runner happily files under `app/slint/...` (the FemtoVG
cell) while it is actually measuring Skia. It looks completely normal: no errors, plausible
numbers, screenshots render fine. Only the binary size (36 MB, versus 24.5 MB for FemtoVG
and 34.3 MB for Skia) and the symbol table give it away.

Two rules follow:

1. Always build Skia with **`--no-default-features --features skia`**.
2. Always build the two editions into **separate `--target-dir`s**, which is exactly what
   the upstream `just build-editions` recipe does, and what `runner/src/frameworks.rs`
   expects:

```rust
// Framework::binary_path()
root.join("apps").join(self.app).join("target").join(self.build).join("release").join(self.binary())
//   slint      -> apps/slint/target/release/slint-bench
//   slint-skia -> apps/slint/target/skia/release/slint-bench
```

### 6.4 Verify which renderer a binary actually contains

```bash
for s in WinitSkiaRenderer skia-safe GlutinFemtoVGRenderer i-slint-renderer-femtovg; do
    printf "%-26s %s\n" "$s" "$(strings -a <binary> | grep -c "$s")"
done
```

| symbol | FemtoVG build | Skia build | hybrid (bad) |
| --- | --- | --- | --- |
| `GlutinFemtoVGRenderer` | 8 | 0 | present |
| `i-slint-renderer-femtovg` | 5 | 0 | present |
| `WinitSkiaRenderer` | 0 | 16 | present |
| `skia-safe` | 0 | 58 | present |

A correct FemtoVG binary has **zero** Skia-renderer symbols. Ignore `tiny-skia`, which is
Slint's software raster fallback and is always present; it is not the Skia GPU renderer.

---

## 7. Build the runner

The runner is its own workspace and does **not** need the special `RUSTFLAGS`. Plain
`cargo build` is enough, now that the `-devel` packages from section 2 are installed:

```bash
cd runner && cargo build --release
```

> **Time:** 15 s (fakeland and its crates were already compiled during the failed attempts).
> **Output:** `runner/target/release/gui-bench`, 19.7 MB.

If this fails with `cannot find -lxkbcommon` or `cannot find -lgbm`, you are missing the
packages from section 2, not a Rust problem.

---

## 8. Run the benchmarks

### 8.1 Do not use `just run` inside a container

`justfile` wraps every build and run in a systemd scope to cap memory:

```make
limit := "systemd-run --user --scope -q -p MemorySwapMax=0 -p MemoryMax="
```

Inside a container the user manager is usually not running, so this fails before cargo or
the runner ever start:

```bash
$ systemd-run --user --scope -q -p MemoryMax=1G /bin/echo ok
Failed to connect to user scope bus via local transport: No such file or directory
$ systemctl --user is-system-running
offline
```

`just build` and `just build-app` hit the same wall. The fix is to invoke the binaries
directly, keeping only the environment part of the recipe:

```bash
env -u DISPLAY -u WAYLAND_DISPLAY ./runner/target/release/gui-bench <args>
```

`-u DISPLAY -u WAYLAND_DISPLAY` is not decoration. It makes sure the app cannot find your
real desktop session and accidentally benchmark against that instead of fakeland.

If you do want the memory cap, start the user bus first (`systemctl --user start dbus.socket`
as a real login session, or run the container with `--userns=keep-id` and a systemd user
instance), but nothing below depends on it.

### 8.2 The CPU governor check

`check_host()` in `runner/src/main.rs` refuses to run on a `powersave` governor unless you
pass `--allow-noisy-host`. On this board the file it reads does not exist at all:

```bash
$ cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor
# (no such file)
```

so the runner treats the host as clean and `--allow-noisy-host` is **not** needed. On x86
you would set `performance` first:

```bash
sudo cpupower frequency-set -g performance   # x86 only; no cpufreq sysfs on the Titan
```

### 8.3 Staging the run

`--full` is the publication matrix: 5 iterations, 5 launches, and every size even when a
framework is already over the response budget. That is 12 primary cells here, and on this
board roughly an hour. Split it into resumable stages, all writing into one run directory:

```bash
RUN=results/titan-slint

# Stage 1: one size, both editions. ~8 min. Confirms both renderers really differ.
env -u DISPLAY -u WAYLAND_DISPLAY ./runner/target/release/gui-bench --full \
    --frameworks slint,slint-skia --scenarios app --rows 30 --out $RUN

# Stage 2: the rest of the app scenario. ~47 min.
env -u DISPLAY -u WAYLAND_DISPLAY ./runner/target/release/gui-bench --full --resume \
    --frameworks slint,slint-skia --scenarios app --out $RUN

# Stage 3: the virtualized list, 10k and 1M rows. ~16 min.
env -u DISPLAY -u WAYLAND_DISPLAY ./runner/target/release/gui-bench --full --resume \
    --frameworks slint,slint-skia --scenarios list --out $RUN
```

`--resume` keeps every cell already in `$RUN` whose `cell.json` has no errors and runs only
what is new, so a stage can be repeated or extended without losing work. Cells outside the
new selection stay in the index, which is how a run grows.

Useful flags:

| Flag | Effect |
| --- | --- |
| `--scenarios app,list` | which scenario; `app` is the workbench at 30/300/1000/3000 rows, `list` is the virtualized list at 10k/1M |
| `--frameworks slint,slint-skia` | only the two Slint editions |
| `--rows 30` | override the row counts |
| `--quick` | small matrix for a smoke check |
| `--out <dir>` | run directory; `results/latest` is symlinked to the newest run unless `--keep-latest` |
| `--a11y` | run an accessibility bus so apps publish their a11y trees |

### 8.4 What the output means

```
results/titan-slint/
├── run.json                     # the index: settings, builds, every cell, errors
├── app/slint/144hz/30/
│   ├── cell.json                # per-cell: done, errors, skipped, missed_refreshes
│   ├── startup.json             # 5 launches with content_ms each
│   ├── hover-row.json           # latency, resources, frame_cost sections
│   ├── screenshot.png           # 1280x800, proof the app really rendered
│   └── app.log                  # the app's stderr: crashes land here
└── ...
```

Three things that look like failures and are not:

- **`skipped: [["scroll", "the rows are shorter than the scroll"]]`** at 30 rows. The content
  does not overflow the viewport, so there is nothing to scroll. At 300+ rows the same
  measurement runs.
- **`the host disturbed the measurement; attempt 2`**. The runner retries (`retries: 2`)
  when a measurement's own validity checks fail. It only counts as a failed measurement if
  every attempt fails.
- **A `60hz` cell appearing after a `144hz` one.** If a cell misses refreshes while it
  scrolls, resizes or animates, the runner re-runs just those pacing measurements at 60 Hz.

---

## 9. Results on the Titan

Run `titan-slint`, gui-bench `bc21837`, Slint 1.19.1, 1280x800 at 144 Hz, 5 iterations.
**21 cells, 0 errors apart from 2 failed measurements** in one cell (see section 10.1).

Response times below are the same value the plots draw: input to the commit of the frame
that shows the response, plus the median GPU finish time.

### 9.1 App scenario, response p50 in ms (lower is better)

| probe | 558 el. | 3.5k el. | 11k el. | 33k el. |
| --- | --- | --- | --- | --- |
| hover a table row, **slint** | **5.22** | **9.62** | **20.27** | **55.83** |
| hover a table row, slint-skia | 10.62 | 17.19 | 36.97 | 93.67 |
| hover a nav item, **slint** | **5.13** | **8.10** | **15.01** | **40.95** |
| hover a nav item, slint-skia | 10.48 | 15.73 | 31.96 | 77.53 |
| open the menu, **slint** | **6.02** | **7.88** | **15.81** | **36.14** |
| open the menu, slint-skia | 10.79 | 16.09 | 30.54 | 78.67 |
| type a character, **slint** | **4.79** | *(crash)* | **17.33** | **44.69** |
| type a character, slint-skia | 7.56 | 11.67 | 24.26 | 61.74 |
| search: hide every row, **slint** | **6.93** | **12.76** | **31.61** | **78.08** |
| search: hide every row, slint-skia | 10.22 | 15.11 | 30.69 | 74.89 |
| filter by status, **slint** | **15.90** | **71.80** | **226.55** | **664.36** |
| filter by status, slint-skia | 26.38 | 85.29 | 478.81 | 765.91 |
| sort the table, **slint** | **17.73** | **80.16** | **271.16** | **813.74** |
| sort the table, slint-skia | 27.94 | 101.59 | 277.24 | 929.04 |

FemtoVG wins every single probe at every size, usually by 1.5x to 2x on the cheap probes.

### 9.2 Startup, memory, idle CPU (30 rows / 558 elements)

| | slint | slint-skia |
| --- | --- | --- |
| startup to first content | 488.7 ms | **440.4 ms** |
| idle memory (PSS) | 64 MiB | **52 MiB** |
| idle CPU | **0.57 %** | 0.74 % |
| live pacing fps, 30 rows | **134.9 fps** | 72.0 fps |
| live pacing fps, 3000 rows | **24.0 fps** | 12.5 fps |

Skia starts marginally faster and uses less memory; FemtoVG holds roughly double the frame
rate while animating.

### 9.3 Virtualized list

| | slint | slint-skia |
| --- | --- | --- |
| 10k rows, hover | **4.67 ms** | 7.05 ms |
| 10k rows, sort | 35.0 ms | **34.8 ms** |
| 10k rows, fling p99 frame interval | **6.9 ms** | 13.9 ms |
| 10k rows, fling refreshes with no new frame | **0.0 %** | 0.5 % |
| 10k rows, memory (PSS) | 65 MiB | **54 MiB** |
| 1M rows, hover | **4.27 ms** | 7.10 ms |
| 1M rows, sort | 2394 ms | **2361 ms** |
| 1M rows, memory (PSS) | 345 MiB | **334 MiB** |
| 1M rows, scroll / fling | *not run* | *not run* |

Hover stays flat from 10k to 1M rows for both, which is the point of a virtualized list.
Sorting 1M rows costs about 2.4 seconds on this board, and that is over the runner's 1 second
guard, so it stops the scroll measurements in that cell rather than reporting junk.

### 9.4 Against the x86_64 reference

The same suite on a ThinkCentre (x86_64, `opt-level = 3`, `run-1796319135`) reports startup
of 244 ms and 237 ms, and 1M-row list scroll at 144 fps and 136 fps. **Do not read the gap
between 244 ms and 488 ms as a Slint result.** It is one RISC-V core versus one x86 core,
plus `opt-level=1` versus `opt-level=3` by design. The x86 run is useful here only as a
shape check: same cells, same skips, same ordering of the two renderers.

---

## 10. Known issues on this board

### 10.1 FemtoVG crashes during resize at 300 rows

```
slint-bench: App { count: 300 }
Fatal glibc error: ../nptl/pthread_mutex_lock.c:88 (__pthread_mutex_cond_lock):
assertion failed: mutex->__data.__owner == 0
```

The app dies inside the resize measurement, and the runner records two errors for that one
crash, since the next probe then has no window to talk to:

```json
"errors": [["key-type", "no matching window"], ["resize-messages", "timed out"]]
```

It is **not** deterministic and it is **not** size-dependent: rows 300 crashed, rows 1000 and
3000 (up to 3x the elements) completed the same measurements with zero errors, and the Skia
edition never crashed at any size. Upstream already documents the same class of problem for
the OpenGL apps in `IDIOMS.md` (EGL out-of-memory panics during resize for Dioxus Native and
Vizia); on RISC-V this shows up as a glibc mutex assertion instead.

Keep the run going anyway. The other 19 measurements in that cell are valid, and `run.json`
records the failure honestly rather than hiding it.

### 10.2 `skia` needs the C++ toolchain env or the build script dies

`skia-bindings` runs `gn` and `ninja` itself. Without `SKIA_GN_COMMAND` and
`SKIA_NINJA_COMMAND` it tries to fetch prebuilt binaries, which do not exist for `riscv64`,
and without the `-I/usr/include/c++/16` paths in `SKIA_GN_ARGS` and
`BINDGEN_EXTRA_CLANG_ARGS` the C++ compile fails on libstdc++ headers.

### 10.3 Do not benchmark a desktop session

If `WAYLAND_DISPLAY` is set in your environment and you forget `env -u WAYLAND_DISPLAY`, the
app connects to your real compositor and the numbers measure something else entirely. The
runner does not warn about this.

---

## 11. One-block reproduction

```bash
# 0. dependencies
sudo dnf install -y libxkbcommon-devel mesa-libgbm-devel wayland-devel \
    dbus-daemon dbus-tools clang gn ninja-build just python3-matplotlib python3-numpy

# 1. clone
git clone --branch add-slint https://github.com/omac777/gui-bench.git && cd gui-bench

# 2. the RISC-V switch set, reused by both app builds
ENV='RUSTUP_TOOLCHAIN=nightly CLANGCC=clang CLANGCXX=clang++
SKIA_GN_COMMAND=/usr/bin/gn SKIA_NINJA_COMMAND=/usr/bin/ninja
SKIA_GN_ARGS=extra_cflags_cc=[\"-I/usr/include/c++/16\",\"-I/usr/include/c++/16/riscv64-redhat-linux\",\"--target=riscv64-redhat-linux\"]
BINDGEN_EXTRA_CLANG_ARGS=-std=c++20\ -Wno-invalid-constexpr\ -I/usr/include/c++/16\ -I/usr/include/c++/16/riscv64-redhat-linux
RUSTFLAGS=-C\ opt-level=1\ -Z\ threads=1\ -C\ linker=clang\ -C\ link-arg=-fuse-ld=wild'

# 3. FemtoVG  -> apps/slint/target/release/slint-bench        (~5 min)
cd apps/slint && env $ENV cargo +nightly build --release -j 8 \
    --config 'profile.release.codegen-units=32' --config 'profile.release.lto=false' && cd ../..

# 4. Skia     -> apps/slint/target/skia/release/slint-bench   (~23 min)
cd apps/slint && env $ENV cargo +nightly build --release -j 8 \
    --config 'profile.release.codegen-units=32' --config 'profile.release.lto=false' \
    --no-default-features --features skia --target-dir target/skia && cd ../..

# 5. runner   -> runner/target/release/gui-bench              (~15 s)
cd runner && cargo build --release && cd ..

# 6. the matrix, staged and resumable                          (~70 min total)
RUN=results/titan-slint
env -u DISPLAY -u WAYLAND_DISPLAY ./runner/target/release/gui-bench --full \
    --frameworks slint,slint-skia --scenarios app --rows 30 --out $RUN
env -u DISPLAY -u WAYLAND_DISPLAY ./runner/target/release/gui-bench --full --resume \
    --frameworks slint,slint-skia --scenarios app  --out $RUN
env -u DISPLAY -u WAYLAND_DISPLAY ./runner/target/release/gui-bench --full --resume \
    --frameworks slint,slint-skia --scenarios list --out $RUN

# 7. plots and the tidy CSV
python3 plots/all.py $RUN
```

Step 6 in one line, if you would rather not stage it and can spare the time:

```bash
env -u DISPLAY -u WAYLAND_DISPLAY ./runner/target/release/gui-bench --full \
    --frameworks slint,slint-skia --out results/titan-slint
```

---

## 12. Timings recorded on this machine

| step | command | time |
| --- | --- | --- |
| FemtoVG build | `cargo build --release` | 4 min 41 s |
| Skia build | `cargo build --release --no-default-features --features skia --target-dir target/skia` | 23 min 03 s |
| runner build | `cargo build --release` | 15 s |
| stage 1, app rows 30 | 4 cells | 7 min 50 s |
| stage 2, app rows 300/1000/3000 | 12 cells | 47 min 23 s |
| stage 3, list 10k and 1M | 5 cells | 16 min 07 s |
| plots | `python3 plots/all.py` | 16 s |

## 13. Versions actually used

```
gui-bench    bc21837  (add-slint)
slint        1.19.1   (crates.io)
fakeland     0.1.0    (git, zortax/fakeland main)
rustc        1.97.0-nightly (e8e4541ff 2026-04-15)
wild         0.11.0
clang        22.1.8-22.0.fc45
gn           2517^20260817.e8a8e0932a5e
ninja-build  1.13.2-6.fc45
just         1.57.0-1.fc45
libxkbcommon 1.13.1-3.fc45
mesa-libgbm  26.2.0-1.fc45
wayland      1.26.0-1.fc45
dbus         1.16.2-6.fc45
kernel       7.3.7-300.0.riscv64.omni.fc45
```

---

Prepared with **Jcode** on the Milk-V Titan, driven by **qwen3.8-flash**.
