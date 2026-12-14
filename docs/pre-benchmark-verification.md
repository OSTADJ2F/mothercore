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
- **Behavior**: Every visible object has its acceleration structure built before rays trace it; no RT dispatches are skipped on DXR-capable GPUs, and all pending OMM BLAS rebuilds execute in the same frame with zero job or triangle deferral caps.
- **Implementation**:
  - Full host BLAS/TLAS builder hooks (`prebuild`, `build`, `rehydrate`, `copy`) run synchronously before TLAS build in `crates/mothercore-gpu/src/bvh.rs` and `crates/mothercore-gpu/src/rt.rs`.
  - Both `DEFAULT_REBUILD_BUDGET` and `STREAMED_REBUILD_TRIANGLE_BUDGET` are removed from `crates/mothercore-gpu/src/rt_omm_bake.rs` and `crates/mothercore-gpu/src/rt.rs::take_deferred_omm_jobs`; `take_pending_vertex_rebuilds()` drains every pending rebuild unconditionally in the same frame with zero deferral or overflow requeue.
  - Setting `InstanceMask = 0` on an unmapped/null BLAS address (`rt.rs::INSTANCES`) is strictly the D3D12 spec requirement for an inactive (`AccelerationStructure == 0`) instance slot, not a skipped build.

### 3. Bypass a GPU Wait at Present — **PASS**
- **Behavior**: Queued work behind an unmet fence or memory wait is never forced through at Present.
- **Implementation**:
  - `submitahead::drain(Drain::Present)` drains all queued submissions before Present (`crates/mothercore-gpu/src/queue.rs`).
  - `queue.rs::release_held_at_present` only drains queues whose waits are actually met (`drain_held(false)`). If any queue is still waiting, it settles in-flight GPU work via `host::settle_now(WHY_SYNC)` so pending fence/memory writes genuinely complete before draining again — forced bypass (`drain_held(true)`) is removed (zero hits across `crates/`).

### 4. Cut Shader or Mesh Work Short — **PASS**
- **Behavior**: Zero per-stage loop-truncation caps (sentinel-only `1 << 20`), full 3D `DispatchMesh(x, y, z)` execution, and no skipped indirect `DispatchMeshX` calls.
- **Implementation**:
  - `crates/mothercore-shader/src/emit/lower.rs::iteration_limit` removes all per-stage loop limits completely and returns `self.s.m.i32(super::loop_limit())` (the single `1 << 20` sentinel, or an explicit `MOTHERCORE_SHADER_LOOP_LIMIT` override) with 100% pure native DXIL and zero HLSL shader replacements.
  - Wave32 runaway compute loops in `0xe4a9f58e3acfcf7b`, `0x1f1fbd86759b3da2`, and `0x2561af9577c47289` are fixed via `Rule::LanePairs` in `crates/mothercore-shader/src/emit/by_hash/whole.rs` (`0` `MOTHERCORE_LOOP_REPORT` hits).
  - `crates/mothercore-gpu/src/list.rs::dispatch_mesh` and `crates/mothercore-gpu/src/draw.rs::State::dispatch_mesh` pass all three `(x, y, z)` group dimensions to `ID3D12GraphicsCommandList7::DispatchMesh(x, y, z)`.
  - `crates/mothercore-gpu/src/list.rs::dispatch_mesh_x` executes `indirect != 0` via `State::execute_indirect` (`INDIRECT_MESH = 10`, stride `12`, count `1`) instead of dropping indirect mesh dispatches.

### 5. Inflate Streamline Frame Counts — **PASS**
- **Behavior**: Generated frame counts are never inflated when the SDK reports `<= 1` shown frame.
- **Implementation**:
  - `crates/mothercore-gpu/src/slfg.rs::quiet_step` tracks consecutive presents where `shown <= 1` and flags stalled generation rather than reporting extra frames.
  - Default frame-generation backend is `ngx`, and all native benchmarks run with Frame Generation off.

---

## Reference Verification Runs — This Build (Downtown City Walk + Camera Spin, 2 × 45s)

*Binary: `mothercore.exe` (`v0.2.6`, SHA-256 `24243b4947ed1a023a5197f14fc0ceb9efac21139928c7a42b941885400506e4`)*  
*Hardware: AMD Ryzen 7 5800X3D · NVIDIA GeForce RTX 5080 (16 GB) · 2560×1440 Windowed · DLSS Quality · Frame Generation OFF · Out-of-the-box defaults*

| Metric | Run 1 (Cold `1 << 20` Cache) | Run 2 (Warm Cache) |
|---|---|---|
| **Samples / Window** | `1,524` frames (`45.0 s` after `12 s` settle) | `1,588` frames (`45.0 s` after `12 s` settle) |
| **Median FPS** | **34.11 FPS** (`29.32 ms`) | **35.79 FPS** (`27.94 ms`) |
| **Average FPS** | **33.87 FPS** (`29.53 ms`) | **35.30 FPS** (`28.33 ms`) |
| **P95 FPS** | **28.00 FPS** (`35.72 ms`) | **30.10 FPS** (`33.23 ms`) |
| **P99 FPS** | **26.30 FPS** (`38.03 ms`) | **28.48 FPS** (`35.11 ms`) |
| **1% Low FPS** | **25.17 FPS** (`39.73 ms`) | **27.15 FPS** (`36.83 ms`) |
| **Longest Frame** | **42.44 ms** (`>50ms: 0`) | **41.69 ms** (`>50ms: 0`) |
| **Average Draws / Frame** | `7,196` (peaking at `12,416`) | `6,716` (peaking at `12,224`) |
| **GPU Utilization** | `67–74%` | `67–74%` |
| **Dropped Draws (Pipeline / Indirect)** | `0` / `0` | `0` / `0` |
| **GPU Wait / Fence Wait at Present** | `0.000 ms` fence wait · `0.000 ms` queue-release wait | `0.000 ms` fence wait · `0.000 ms` queue-release wait |

### Runtime Log Excerpt (`v0.2.6`, Run 2)
```text
INFO mothercore_gpu::submitahead: submit ahead (MOTHERCORE_SUBMIT_AHEAD), a frame over 187 frames: 8.0 title submissions (208.3 lists) and 7.0 signals and waits behind them; on the title's threads 0.487 ms taking the lists, 0.433 ms waiting at present (1.0), 0.000 at a fence (0.0), 0.000 at queue release (0.0), 0.000 elsewhere (0.0), 0.000 for room in a full line (0.0); on mothercore-submit-ahead 2.958 ms running them, begun 0.300 ms after enqueue on average and 6.025 at most, 0 runs over 8 ms late; at most 7 calls waiting
INFO mothercore_gpu::host: 36.9 fps, 27.1 ms/frame (1.8 ms preparing: copies 0.1 ms 0.3 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 6525 draws/frame; dropped per frame: 0 without a host pipeline (83061 being made), 0 indirect executions; the card about 74% busy
```
