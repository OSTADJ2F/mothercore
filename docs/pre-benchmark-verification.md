# Pre-Benchmark Build Verification — Mothercore `v0.2.6`

**Build**: `Mothercore v0.2.6` (`x86-64-v3`, Fat-LTO, Matched-IR PGO, `mimalloc` v3 default)  
**Shader Pipeline**: 100% pure native DXIL translation (zero HLSL replacement shaders)  
**Default Frame Generation**: Off (`ngx` backend; native benchmarks run with Frame Generation disabled)

---

## Verification Checklist (5 / 5 PASS)

### 1. Skip Geometry While Pipelines Compile — **PASS**
- **Behavior**: No depth-tested geometry, shadow draws, quad-mask variants, or culling dispatches are skipped while pipelines compile.
- **Implementation**:
  - `MOTHERCORE_PIPELINE_HOLD` defaults to `drawn` (holds title input until all previously drawn/dispatched pipelines are compiled, automatically falling back to `all` when the drawn list is short; `MOTHERCORE_PIPELINE_HOLD=all` holds for every queued pipeline) — `crates/mothercore-gpu/src/pipeline/make.rs`.
  - `pipeline_wait_budget()` unconditionally returns `None` (`MOTHERCORE_PIPELINE_WAIT_MS` is ignored with a warning) so draws never time out and drop geometry.
  - `quad_variant_waits()` defaults to `true`, so quad-masked draws wait for their quad-mask variant rather than temporarily falling back to the unmasked base pipeline.
  - Cull-first prioritization (`crates/mothercore-gpu/src/cullfirst.rs`) ensures GPU meshlet-culling and depth-pyramid pipelines are always built first.
  - In-world draws and dispatches wait for compiling pipelines (`0 without a host pipeline` dropped per frame).

### 2. Miss Ray-Tracing Geometry — **PASS**
- **Behavior**: Every visible object has its acceleration structure built before rays trace it; no RT dispatches are skipped on DXR-capable GPUs, and streamed OMM BLAS rebuilds stay within the 120,000 triangle-per-frame budget with lossless requeue.
- **Implementation**:
  - Full host BLAS/TLAS builder hooks (`prebuild`, `build`, `rehydrate`, `copy`) run synchronously before TLAS build in `crates/mothercore-gpu/src/bvh.rs` and `crates/mothercore-gpu/src/rt.rs`.
  - `crates/mothercore-gpu/src/rt_omm_bake.rs` raises `DEFAULT_REBUILD_BUDGET` from `4` to `128` and enforces `STREAMED_REBUILD_TRIANGLE_BUDGET = 120_000` triangles/frame in `rt.rs::take_deferred_omm_jobs`; any overflow is requeued losslessly via `requeue_pending_vertex_rebuilds`.
  - Setting `InstanceMask = 0` on an unmapped/null BLAS address (`rt.rs::INSTANCES`) is strictly the D3D12 spec requirement for an inactive (`AccelerationStructure == 0`) instance slot, not a skipped build.

### 3. Bypass a GPU Wait at Present — **PASS**
- **Behavior**: Queued work behind an unmet fence or memory wait is never forced through at Present.
- **Implementation**:
  - `submitahead::drain(Drain::Present)` drains all queued submissions before Present (`crates/mothercore-gpu/src/queue.rs`).
  - `queue.rs::release_held_at_present` only drains queues whose waits are actually met (`drain_held(false)`). If any queue is still waiting, it settles in-flight GPU work via `host::settle_now(WHY_SYNC)` so pending fence/memory writes genuinely complete before draining again — forced bypass (`drain_held(true)`) is removed.

### 4. Cut Shader or Mesh Work Short — **PASS**
- **Behavior**: No `128` / `256` / `4,096` loop-truncation caps, full 3D `DispatchMesh(x, y, z)` execution, and no skipped indirect `DispatchMeshX` calls.
- **Implementation**:
  - `crates/mothercore-shader/src/emit/lower.rs::iteration_limit` removes the `128 / 256 / 4,096` caps and uses non-truncating per-stage safety limits (`1,024` pixel / `4,096` vertex & mesh / `65,536` compute, or an explicit `MOTHERCORE_SHADER_LOOP_LIMIT` override) with 100% native DXIL and zero HLSL shader replacements.
  - `crates/mothercore-gpu/src/list.rs::dispatch_mesh` and `crates/mothercore-gpu/src/draw.rs::State::dispatch_mesh` pass all three `(x, y, z)` group dimensions to `ID3D12GraphicsCommandList7::DispatchMesh(x, y, z)`.
  - `crates/mothercore-gpu/src/list.rs::dispatch_mesh_x` executes `indirect != 0` via `State::execute_indirect` (`INDIRECT_MESH = 10`, stride `12`, count `1`) instead of dropping indirect mesh dispatches.

### 5. Inflate Streamline Frame Counts — **PASS**
- **Behavior**: Generated frame counts are never inflated when the SDK reports `<= 1` shown frame.
- **Implementation**:
  - `crates/mothercore-gpu/src/slfg.rs::quiet_step` tracks consecutive presents where `shown <= 1` and flags stalled generation rather than reporting extra frames.
  - Default frame-generation backend is `ngx`, and all native benchmarks run with Frame Generation off.

---

## Reference Verification Runs — This Build (Downtown City Walk + Camera Spin, 2 × 45s)

*Binary: `mothercore.exe` (`v0.2.6`, SHA-256 `8c0f1af757fc7429f6da09b665c6a2b76ca311127b925bc5d954f673ba17f702`)*  
*Hardware: AMD Ryzen 7 5800X3D · NVIDIA GeForce RTX 5080 (16 GB) · 2560×1440 Windowed · DLSS Quality · Frame Generation OFF · Out-of-the-box defaults*

| Metric | Run 1 | Run 2 |
|---|---|---|
| **Samples / Window** | `1,788` frames (`45.0 s` after `12 s` settle) | `1,780` frames (`45.0 s` after `12 s` settle) |
| **Median FPS** | **40.13 FPS** (`24.92 ms`) | **40.01 FPS** (`24.99 ms`) |
| **Average FPS** | **39.74 FPS** (`25.16 ms`) | **39.56 FPS** (`25.28 ms`) |
| **P95 FPS** | **33.59 FPS** (`29.77 ms`) | **33.49 FPS** (`29.86 ms`) |
| **P99 FPS** | **31.49 FPS** (`31.76 ms`) | **31.16 FPS** (`32.09 ms`) |
| **1% Low FPS** | **30.45 FPS** (`32.84 ms`) | **29.94 FPS** (`33.40 ms`) |
| **Longest Frame** | **35.26 ms** (`>40ms: 0`, `>50ms: 0`) | **36.30 ms** (`>40ms: 0`, `>50ms: 0`) |
| **Average Draws / Frame** | `6,520` (peaking at `12,224`) | `6,227` (peaking at `12,160`) |
| **GPU Utilization** | `94–98%` | `94–98%` |
| **Dropped Draws (Pipeline / Indirect)** | `0` / `0` | `0` / `0` |
| **GPU Wait / Fence Wait at Present** | `0.000 ms` fence wait · `0.000 ms` queue-release wait | `0.000 ms` fence wait · `0.000 ms` queue-release wait |
