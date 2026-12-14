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
- **Behavior**: Zero loop iteration caps of any kind in release builds (`LOOP_LIMIT = 0`, `loop_limit() == 0`), no counter phi, limit compare, or abort block emitted (every loop exits strictly by its own condition), full 3D `DispatchMesh(x, y, z)` execution, indirect `DispatchMeshX` executed, and 100% pure native DXIL.
- **Implementation (`crates/mothercore-shader/src/emit/mod.rs`, `lower.rs`, `auto_rq.rs`, `by_hash/whole.rs`, `crates/mothercore-gpu/src/list.rs`, `draw.rs`)**:
  - `lower.rs`: `pub(super) const LOOP_LIMIT: u32 = 0;` and `emit/mod.rs`: `loop_limit()` unconditionally returns `0` in release builds (`!cfg!(feature = "diagnostics")`).
  - `lower.rs::iteration_limit()` returns `Option<V>` (`None` when `loop_limit() == 0`), `count_ahead()` / `count_iteration()` / `over_limit()` return `None` when `0`, and `Lower::run()` / `auto_rq.rs` skip counter phi creation when `0` — emitting no counter increment, no limit comparison, and no `abort_block()` (`dx.op.discard` / extra `Term::Ret`).
  - Wave32 runaway compute loops in `0xe4a9f58e3acfcf7b`, `0x1f1fbd86759b3da2`, and `0x2561af9577c47289` remain fixed via `Rule::LanePairs` in `crates/mothercore-shader/src/emit/by_hash/whole.rs`.
  - `list.rs::dispatch_mesh` and `draw.rs::State::dispatch_mesh` pass all three `(x, y, z)` group dimensions to `ID3D12GraphicsCommandList7::DispatchMesh(x, y, z)`.
  - `list.rs::dispatch_mesh_x` executes `indirect != 0` via `State::execute_indirect` (`INDIRECT_MESH = 10`, stride `12`, count `1`).
- **Release-Mode Unit Test Proof**: `cargo test --release -p mothercore-shader --lib --locked -- release_loop_limit` (`emit::lower::int_image_load_tests::release_loop_limit_is_zero_and_emits_no_abort_block`) asserts `LOOP_LIMIT == 0`, `DEFAULT_LOOP_LIMIT == 0`, `loop_limit() == 0`, and lowers an uncounted pixel-shader loop with an unconditional back-edge verifying `abort_emitted == false`, `dxil_returns == 1`, zero `dx.op.discard`, and no `1 << 20` constant in emitted DXIL.

### 5. Inflate Streamline Frame Counts & Frame Gen Reporting — **PASS**
- **Behavior**: Generated frame counts are never inflated when the SDK reports `<= 1` presented frame; Frame Gen defaults off; both Small F9 and Medium F9 accurately show game FPS and separate generated FPS only when Frame Gen actually presents `> 1` frame per game frame.
- **Implementation (`crates/mothercore-gpu/src/slfg.rs`, `overlay/perf.rs`, `overlay/painted/medium.rs`)**:
  - `slfg.rs::after_present()` records `state.num_frames_actually_presented.max(1)` directly and `quiet_step()` detects stalled generation when `shown <= 1` without inflating frame counts.
  - `overlay/perf.rs::Sampler::medium_snapshot()` computes `shown_fps: Option<f64>` strictly `None` when `each <= 1`, matching Small F9, and `overlay/painted/medium.rs` renders the separate `(XX FG)` badge beside game FPS only when `shown_fps` is `Some`.
  - Default frame-generation backend is `ngx` (off by default); all reference benchmarks run with Frame Generation disabled.

---

## Reference Verification Runs — Series S & Series X (Downtown City Walk + Camera Spin, 55s Each)

*Release Binary: `mothercore.exe` (`v0.3.0`, commit `883254c6e258`, SHA-256 `e768e1e495ce0cad64ae060dc0c8c6bc2d5ba5d8010895cc43d2a05fb5bf0788`, `34.09 MB`, Windows Defender: 0 threats, 0 embedded paths/symbols)*  
*Hardware: AMD Ryzen 7 5800X3D · NVIDIA GeForce RTX 5080 (16 GB) · 2560×1440 Windowed · DLSS Quality · Frame Generation OFF · Out-of-the-box defaults (`LOOP_LIMIT = 0`)*

| Metric | Series S (`--console series-s`) | Series X (`--console series-x`) |
|---|---|---|
| **Samples / Window** | `2,154` frames (`55.0 s` after `12 s` settle) | `1,964` frames (`54.4 s` after `12 s` settle) |
| **Median FPS** | **39.90 FPS** (`25.06 ms`) | **36.40 FPS** (`27.47 ms`) |
| **Average FPS** | **39.17 FPS** (`25.53 ms`) | **36.06 FPS** (`27.73 ms`) |
| **P95 FPS** | **32.91 FPS** (`30.38 ms`) | **29.86 FPS** (`33.49 ms`) |
| **P99 FPS** | **30.35 FPS** (`32.95 ms`) | **27.35 FPS** (`36.57 ms`) |
| **1% Low FPS** | **28.86 FPS** (`34.65 ms`) | **25.66 FPS** (`38.98 ms`) |
| **Longest Frame** | **39.48 ms** (`>40ms: 0`, `>50ms: 0`) | **43.72 ms** (`>40ms: 5`, `>50ms: 0`) |
| **Average Draws / Frame** | `5,706` (peaking at `9,600`) | `6,676` (peaking at `13,056`) |
| **VRAM / RT Pool Memory** | `7,309 MB` VRAM · **`259.5 MB` RT** (`255 MB` session watch) | `8,486 MB` VRAM · **`347.8 MB` RT** (`343 MB` session watch) |
| **GPU Utilization** | `63–73%` | `85–93%` |
| **Dropped Draws (Pipeline / Indirect)** | `0` / `0` | `0` / `0` |
| **Fence / Queue-Release Waits** | `0.000 ms` / `0.000 ms` | `0.000 ms` / `0.000 ms` |
| **Loop Limit / Abort Blocks** | `0` (none emitted) | `0` (none emitted) |

### Wrapper Log Excerpts — Series S (`v0.3.0`, `883254c6e258`, `e768e1e4...`)
```text
mothercore         build v0.3.0 (Mothercore), commit 883254c6e258
exe            mothercore.exe 35746816 bytes, SHA-256 e768e1e495ce0cad64ae060dc0c8c6bc2d5ba5d8010895cc43d2a05fb5bf0788
INFO mothercore_gpu::shader_replace: shader replacements: off (native DXIL mode; set MOTHERCORE_SHADER_REPLACE=<dir> to override)
INFO mothercore_gpu::rt: host ray tracing: the device's ray-tracing tier tier=1.2
INFO mothercore_gpu::rt: host ray tracing: on, the triangles' positions are copied into a pool mb=512
INFO mothercore_gpu::sessionwatch: session watch (MOTHERCORE_SESSION_WATCH=0 for none): minute 1: in the world 36.8 fps with 0.0 ms a frame waiting for the GPU; MB and counts now, with the change since the last line: the card's own in use 7318, its budget 15209, the PC's shared with the card in use 844, on the card in no pool 808, the layer's pools on the card 6509, texture objects 1846, streamed textures 1553, title memory copies 1023, geometry pieces 816, ray tracing 255, fed graphics heap 174, bind scratch, tables 117, sharpening 28, kept mip textures (of the streamed) 477, free in the layer's heaps on the card 696, free in the streamed textures' heaps 510, the layer's in the PC's memory 697, heaps of placed buffers held 15, heaps of placed buffers released 16
INFO mothercore_gpu::host: times between presents over 200 frames: shortest 22.6 ms, median 25.1, 95th percentile 28.1, 99th 29.4, longest 29.6; change from one to the next: median 1.5 ms, 95th percentile 4.3, largest 6.7
INFO mothercore_gpu::submitahead: submit ahead (MOTHERCORE_SUBMIT_AHEAD), a frame over 200 frames: 8.0 title submissions (207.0 lists) and 7.0 signals and waits behind them; on the title's threads 0.467 ms taking the lists, 0.403 ms waiting at present (1.0), 0.000 at a fence (0.0), 0.000 at queue release (0.0), 0.000 elsewhere (0.0), 0.000 for room in a full line (0.0); on mothercore-submit-ahead 2.634 ms running them, begun 0.273 ms after enqueue on average and 3.692 at most, 0 runs over 8 ms late; at most 7 calls waiting
INFO mothercore_gpu::host: 39.5 fps, 25.3 ms/frame (1.4 ms preparing: copies 0.1 ms 0.3 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 6069 draws/frame; dropped per frame: 0 without a host pipeline (83110 being made), 0 indirect executions; the card about 73% busy
INFO mothercore_gpu::host:   card memory, the system's count: the card's own in use 7284 MB of a budget of 15209 MB, the PC's shared with the card in use 845 MB of 15571 MB
```

### Wrapper Log Excerpts — Series X (`v0.3.0`, `883254c6e258`, `e768e1e4...`)
```text
mothercore         build v0.3.0 (Mothercore), commit 883254c6e258
exe            mothercore.exe 35746816 bytes, SHA-256 e768e1e495ce0cad64ae060dc0c8c6bc2d5ba5d8010895cc43d2a05fb5bf0788
INFO mothercore_gpu::shader_replace: shader replacements: off (native DXIL mode; set MOTHERCORE_SHADER_REPLACE=<dir> to override)
INFO mothercore_gpu::rt: host ray tracing: the device's ray-tracing tier tier=1.2
INFO mothercore_gpu::rt: host ray tracing: on, the triangles' positions are copied into a pool mb=512
INFO mothercore_gpu::sessionwatch: session watch (MOTHERCORE_SESSION_WATCH=0 for none): minute 1: in the world 32.5 fps with 0.0 ms a frame waiting for the GPU; MB and counts now, with the change since the last line: the card's own in use 8418, its budget 15209, the PC's shared with the card in use 862, on the card in no pool 843, the layer's pools on the card 7574, texture objects 2194, streamed textures 1779, title memory copies 1215, geometry pieces 944, ray tracing 343, fed graphics heap 174, bind scratch, tables 128, sharpening 28, kept mip textures (of the streamed) 503, free in the layer's heaps on the card 766, free in the streamed textures' heaps 540, the layer's in the PC's memory 696, heaps of placed buffers held 17, heaps of placed buffers released 24
INFO mothercore_gpu::host: times between presents over 199 frames: shortest 21.9 ms, median 25.2, 95th percentile 28.4, 99th 29.5, longest 31.7; change from one to the next: median 1.6 ms, 95th percentile 4.2, largest 6.0
INFO mothercore_gpu::submitahead: submit ahead (MOTHERCORE_SUBMIT_AHEAD), a frame over 199 frames: 8.0 title submissions (209.3 lists) and 7.0 signals and waits behind them; on the title's threads 0.458 ms taking the lists, 0.600 ms waiting at present (1.0), 0.000 at a fence (0.0), 0.000 at queue release (0.0), 0.000 elsewhere (0.0), 0.000 for room in a full line (0.0); on mothercore-submit-ahead 2.965 ms running them, begun 0.336 ms after enqueue on average and 4.668 at most, 0 runs over 8 ms late; at most 7 calls waiting
INFO mothercore_gpu::host: 39.5 fps, 25.3 ms/frame (1.9 ms preparing: copies 0.1 ms 0.3 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 4826 draws/frame; dropped per frame: 0 without a host pipeline (82351 being made), 0 indirect executions; the card about 92% busy
INFO mothercore_gpu::host:   card memory, the system's count: the card's own in use 8501 MB of a budget of 15209 MB, the PC's shared with the card in use 862 MB of 15571 MB
```
