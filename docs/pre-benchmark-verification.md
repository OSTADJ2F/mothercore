# Pre-Benchmark Build Verification — Mothercore `v0.2.3`

**Build**: `Mothercore v0.2.3` (`f1e98c2`, `x86-64-v3`, Fat-LTO, Matched-IR PGO)  
**Shader Pipeline**: 100% pure native DXIL translation (zero HLSL replacement shaders)  
**Default Frame Generation**: Off (`ngx` backend; native benchmarks run with Frame Generation disabled)

---

## Verification Checklist (5 / 5 PASS)

### 1. Skip Geometry While Pipelines Compile — **PASS**
- **Behavior**: No depth-tested geometry, shadow draws, or culling dispatches are skipped while pipelines compile.
- **Implementation**:
  - `MOTHERCORE_PIPELINE_HOLD` defaults to `drawn` (holds title input until all previously drawn/dispatched pipelines are compiled, automatically falling back to `all` when the drawn list is short; `MOTHERCORE_PIPELINE_HOLD=all` holds for every queued pipeline) — `crates/mothercore-gpu/src/pipeline/make.rs`.
  - Cull-first prioritization (`crates/mothercore-gpu/src/cullfirst.rs`) ensures GPU meshlet-culling and depth-pyramid pipelines are always built first.
  - In-world draws and dispatches wait for compiling pipelines (`0 without a host pipeline` dropped per frame).

### 2. Miss Ray-Tracing Geometry — **PASS**
- **Behavior**: Every visible object has its acceleration structure built before rays trace it; no RT dispatches are skipped and no reduced triangle-budget shortcut is used.
- **Implementation**:
  - Full host BLAS/TLAS builder hooks (`prebuild`, `build`, `rehydrate`, `copy`) run in `crates/mothercore-gpu/src/bvh.rs` and `crates/mothercore-gpu/src/rt.rs`.
  - No triangle-count truncation or skipped RT dispatches.

### 3. Bypass a GPU Wait at Present — **PASS**
- **Behavior**: Queued work behind an unmet fence or memory wait is never forced through at Present.
- **Implementation**:
  - `submitahead::drain(Drain::Present)` drains all queued submissions before Present (`crates/mothercore-gpu/src/queue.rs`).
  - `queue.rs::release_held_at_present` only drains queues whose waits are actually met (`drain_held(false)`). If any queue is still waiting, it settles in-flight GPU work via `host::settle_now(WHY_SYNC)` so pending fence/memory writes genuinely complete before draining again — forced bypass (`drain_held(true)`) is removed.

### 4. Cut Shader or Mesh Work Short — **PASS**
- **Behavior**: No artificial loop-truncation caps (`128` / `256` / `4,096`) and no skipped indirect `DispatchMeshX` calls.
- **Implementation**:
  - `crates/mothercore-shader` translates GFX10 shaders directly to native DXIL with no loop-truncation caps and no HLSL shader replacements.
  - `crates/mothercore-gpu/src/list.rs::dispatch_mesh_x` executes `indirect != 0` via `State::execute_indirect` (`INDIRECT_MESH = 10`, stride `12`, count `1`) instead of dropping indirect mesh dispatches.

### 5. Inflate Streamline Frame Counts — **PASS**
- **Behavior**: Generated frame counts are never inflated when the SDK reports `<= 1` shown frame.
- **Implementation**:
  - `crates/mothercore-gpu/src/slfg.rs::quiet_step` tracks consecutive presents where `shown <= 1` and flags stalled generation rather than reporting extra frames.
  - Default frame-generation backend is `ngx`, and all native benchmarks run with Frame Generation off.

---

## Reference Verification Run (Downtown City Walk + Camera Spin, 45s)

*Hardware: AMD Ryzen 7 5800X3D · NVIDIA GeForce RTX 5080 (16 GB) · 2560×1440 Windowed · DLSS Quality · Frame Generation OFF*

| Metric | Measured Result |
|---|---|
| **Average FPS** | **41.36 FPS** (`24.18 ms`) |
| **Median FPS** | **42.66 FPS** (`23.44 ms`) |
| **P95 FPS** | **33.16 FPS** (`30.15 ms`) |
| **P99 FPS** | **31.30 FPS** (`31.95 ms`) |
| **1% Low FPS** | **29.79 FPS** (`33.57 ms`) |
| **Longest Frame** | **35.78 ms** (`>40 ms: 0`, `>50 ms: 0`) |
| **Average Draws / Frame** | `6,965` (peaking at `12,000+` draws/frame) |
| **Dropped Draws (Pipeline / Indirect)** | `0` / `0` |
