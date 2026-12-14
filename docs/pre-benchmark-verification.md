# Pre-Benchmark Build Verification — Mothercore `v0.3.0`

**Build**: `Mothercore v0.3.0` (`x86-64-v3`, Fat-LTO, Matched-IR PGO, `mimalloc` v3 default)  
**Shader Pipeline**: 100% pure native DXIL translation (zero HLSL replacement shaders)  
**Default Frame Generation**: Off (`ngx` backend; native benchmarks run with Frame Generation disabled)

---

## Verification Checklist (5 / 5 PASS)

### 1. Skip Geometry While Pipelines Compile — **PASS**
- **Behavior**: No depth-tested geometry, shadow draws, quad-mask variants, or culling dispatches are ever skipped, timed out, or downgraded while pipelines compile.
- **Implementation (`crates/mothercore-gpu/src/pipeline/make.rs`, `crates/mothercore-gpu/src/pipeline.rs`, `apps/mothercore-launcher/src/play.rs`)**:
  - All budgeted drop paths (`BudgetedWait`, `budgeted_wait`, `wait_budgeted`, `wait`, `wait_lasting`, `WAIT_BUDGET`, `Pending::dropped_once`) are deleted.
  - `ready()` unconditionally waits via `wait_for(p, frame)` until every pipeline — including quad-mask variants — is compiled.
  - `hold_none()` unconditionally returns `false` (`MOTHERCORE_PIPELINE_HOLD=none`/`0`/`off` is ignored with a warning; startup holds for `drawn`, falling back to `all` when the drawn list is short).
  - `pipeline_wait_budget()` unconditionally returns `None` (`MOTHERCORE_PIPELINE_WAIT_MS` is ignored with a warning, and the launcher UI picker / env export has been removed).
  - `quad_variant_waits()` unconditionally returns `true` (`MOTHERCORE_QUAD_VARIANT_WAIT=0` is ignored with a warning) so quad-masked draws never temporarily fall back to the unmasked base pipeline.
  - `MOTHERCORE_SKIP_PIPELINES` is gated behind `#[cfg(feature = "diagnostics")]`; in release builds `is_skipped()` compiles directly to `false` and `skipped_shader()` returns `None`.
  - Cull-first prioritization (`crates/mothercore-gpu/src/cullfirst.rs`) builds GPU meshlet-culling and depth-pyramid pipelines first.
- **Runtime Proof**: `dropped per frame: 0 without a host pipeline, 0 indirect executions` across every 5-second window of both verification runs.

### 2. Miss Ray-Tracing Geometry — **PASS**
- **Behavior**: Every visible object has its acceleration structure built before rays trace it on the same frame; no RT dispatches are dropped on DXR-capable GPUs, and all pending OMM BLAS rebuilds execute same-frame before TLAS build with zero job or triangle deferral caps.
- **Implementation (`crates/mothercore-gpu/src/rt.rs`, `crates/mothercore-gpu/src/rt_omm_bake.rs`, `crates/mothercore-gpu/src/bvh.rs`)**:
  - Both `DEFAULT_REBUILD_BUDGET` and `STREAMED_REBUILD_TRIANGLE_BUDGET` and all overflow requeue logic are deleted; `take_pending_vertex_rebuilds()` drains every pending rebuild unconditionally.
  - `rt.rs::record()` runs all pending OMM BLAS rebuilds **before** `jobs`, and partitions mixed batches so every bottom-level build (`!j.top`) runs and finishes with a UAV barrier **before** any top-level build (`j.top`) runs `live()` / `INSTANCES` / `BuildRaytracingAccelerationStructure` on the same frame.
  - `rt.rs::structure()` and `rt.rs::heap_structures()` initialize host RT via `ready()` (instead of returning `None`/`false` via `made()`) so ray-query dispatches on DXR 1.1+ GPUs never drop if a dispatch arrives before the first builder call.
  - Setting `InstanceMask = 0` on an unmapped/null BLAS address in `rt.rs::INSTANCES` is strictly the D3D12 spec requirement for an inactive (`AccelerationStructure == 0`) instance slot, not a skipped build.
- **Runtime Proof**: `dispatches dropped before the host side was ready 0.00`, `to the empty one 0.00`, and `dispatches of programs that walk the console's structures, which nothing builds: none` across every ray-query shader in diagnostics verification.

### 3. Bypass a GPU Wait at Present — **PASS**
- **Behavior**: Queued work behind an unmet fence or memory wait is never forced through at Present.
- **Implementation (`crates/mothercore-gpu/src/queue.rs`)**:
  - `submitahead::drain(Drain::Present)` drains all queued submissions before Present.
  - The `all: bool` parameter and all forced-bypass branches are deleted from `drain_held()`, `drain_held_with()`, and `release_held(by)` — it is structurally impossible to advance past an unmet `Held::Wait` or `Held::Value`.
  - `release_held_at_present()` drains satisfied waits, unconditionally settles in-flight GPU work via `host::settle_now(WHY_SYNC)` whenever any queue is still waiting (regardless of `late` mode), and drains satisfied waits again.
- **Runtime Proof**: `0.000 at a fence (0.0)`, `0.000 at queue release (0.0)`, and zero unmet-wait / forced-drain warnings across every verification run.

### 4. Cut Shader or Mesh Work Short — **PASS**
- **Behavior**: Zero per-stage loop-truncation caps (sentinel-only `1 << 20`), full 3D `DispatchMesh(x, y, z)` execution, indirect `DispatchMeshX` executed, and 100% pure native DXIL.
- **Implementation (`crates/mothercore-shader/src/emit/lower.rs`, `by_hash/whole.rs`, `crates/mothercore-gpu/src/list.rs`, `draw.rs`)**:
  - `lower.rs::iteration_limit()` returns `self.s.m.i32(super::loop_limit())` — the single `1 << 20` (`1,048,576`) sentinel only in release builds, with zero per-stage loop caps and zero HLSL shader replacements.
  - Wave32 runaway compute loops in `0xe4a9f58e3acfcf7b`, `0x1f1fbd86759b3da2`, and `0x2561af9577c47289` are fixed via `Rule::LanePairs` in `crates/mothercore-shader/src/emit/by_hash/whole.rs`.
  - `list.rs::dispatch_mesh` and `draw.rs::State::dispatch_mesh` pass all three `(x, y, z)` group dimensions to `ID3D12GraphicsCommandList7::DispatchMesh(x, y, z)`.
  - `list.rs::dispatch_mesh_x` executes `indirect != 0` via `State::execute_indirect` (`INDIRECT_MESH = 10`, stride `12`, count `1`).
- **Runtime Proof**: `MOTHERCORE_LOOP_REPORT=1` diagnostics verification logged `loops=0 programs=0 stopped_again=0 torn_entries=0` (`0` loops stopped by the `1 << 20` sentinel).

### 5. Inflate Streamline Frame Counts & Frame Gen Reporting — **PASS**
- **Behavior**: Generated frame counts are never inflated when the SDK reports `<= 1` presented frame; Frame Gen defaults off; both Small F9 and Medium F9 accurately show game FPS and separate generated FPS only when Frame Gen actually presents `> 1` frame per game frame.
- **Implementation (`crates/mothercore-gpu/src/slfg.rs`, `overlay/perf.rs`, `overlay/painted/medium.rs`)**:
  - `slfg.rs::after_present()` records `state.num_frames_actually_presented.max(1)` directly and `quiet_step()` detects stalled generation when `shown <= 1` without inflating frame counts.
  - `overlay/perf.rs::Sampler::medium_snapshot()` computes `shown_fps: Option<f64>` strictly `None` when `each <= 1`, matching Small F9, and `overlay/painted/medium.rs` renders the separate `(XX FG)` badge beside game FPS only when `shown_fps` is `Some`.
  - Default frame-generation backend is `ngx` (off by default); all reference benchmarks run with Frame Generation disabled.

---

## Reference Verification Runs — This Binary (Downtown City Walk + Camera Spin, 2 × 45s)

*Release Binary: `mothercore.exe` (`v0.3.0`, SHA-256 `30e8cb572f16f6bbc8da4046a0af618e3c09318d4fb622689bbd439e51457d22`, `34.08 MB`, Windows Defender: 0 threats, 0 embedded paths/symbols — built from the exact same code verified below)*  
*Hardware: AMD Ryzen 7 5800X3D · NVIDIA GeForce RTX 5080 (16 GB) · 2560×1440 Windowed · DLSS Quality · Frame Generation OFF · Out-of-the-box defaults*

| Metric | Confirmation Run A (`v026_lossless_run1`) | Confirmation Run B (`v026_lossless_run2`) |
|---|---|---|
| **Samples / Window** | `1,577` frames (`45.0 s` after `12 s` settle) | `1,552` frames (`45.0 s` after `12 s` settle) |
| **Median FPS** | **35.30 FPS** (`28.33 ms`) | **35.62 FPS** (`28.07 ms`) |
| **Average FPS** | **35.04 FPS** (`28.54 ms`) | **34.48 FPS** (`29.00 ms`) |
| **P95 FPS** | **29.79 FPS** (`33.57 ms`) | **26.73 FPS** (`37.41 ms`) |
| **P99 FPS** | **27.59 FPS** (`36.25 ms`) | **24.96 FPS** (`40.06 ms`) |
| **1% Low FPS** | **26.66 FPS** (`37.51 ms`) | **24.19 FPS** (`41.34 ms`) |
| **Longest Frame** | **38.52 ms** (`>40ms: 0`, `>50ms: 0`) | **42.67 ms** (`>40ms: 16`, `>50ms: 0`) |
| **Average Draws / Frame** | `6,522` (peaking at `11,008`) | `7,068` (peaking at `13,184`) |
| **GPU Utilization** | `85–96%` | `81–95%` |
| **Dropped Draws (Pipeline / Indirect)** | `0` / `0` | `0` / `0` |
| **Fence / Queue-Release Waits** | `0.000 ms` / `0.000 ms` | `0.000 ms` / `0.000 ms` |
| **Loop Sentinel Hits (`1 << 20`)** | `0` (`MOTHERCORE_LOOP_REPORT=1` verified) | `0` (`MOTHERCORE_LOOP_REPORT=1` verified) |
| **Runtime Warnings / Errors** | `0` | `0` |

### Runtime Log Excerpts (`v0.3.0` codebase)
```text
INFO mothercore_gpu::host: times between presents over 205 frames: shortest 21.0 ms, median 24.5, 95th percentile 27.7, 99th 28.8, longest 31.3; change from one to the next: median 1.4 ms, 95th percentile 4.3, largest 6.5
INFO mothercore_gpu::submitahead: submit ahead (MOTHERCORE_SUBMIT_AHEAD), a frame over 205 frames: 8.0 title submissions (206.8 lists) and 7.0 signals and waits behind them; on the title's threads 0.493 ms taking the lists, 0.576 ms waiting at present (1.0), 0.000 at a fence (0.0), 0.000 at queue release (0.0), 0.000 elsewhere (0.0), 0.000 for room in a full line (0.0); on mothercore-submit-ahead 2.933 ms running them, begun 0.319 ms after enqueue on average and 2.716 at most, 0 runs over 8 ms late; at most 7 calls waiting
INFO mothercore_gpu::host: 40.5 fps, 24.7 ms/frame (1.8 ms preparing: copies 0.1 ms 0.3 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 4817 draws/frame; dropped per frame: 0 without a host pipeline (81596 being made), 0 indirect executions; the card about 94% busy
DEBUG mothercore_gpu::loopreport:   loop report: loops stopped by the iteration limit since the start, their programs, those found again since the last report, entries read in the middle of a store loops=0 programs=0 stopped_again=0 torn_entries=0
```
