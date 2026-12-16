//! The ten-second lines every build writes to its log, so a run can be checked from its log
//! alone: `10 s: ...` (the frames, and the draws and dispatches skipped for want of a host
//! pipeline, `not_ready_skips`), then ray tracing's `RT: 10 s: ...` and `RT: memory: ...`
//! (`crate::rt::log_ten_seconds`).

use std::collections::VecDeque;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// How often the lines are written.
const EVERY: Duration = Duration::from_secs(10);

/// What the frame meter has counted since the last lines, and the skips since the start.
#[derive(Default)]
pub(crate) struct TenSeconds {
    time: Duration,
    frames: u64,
    draws: u64,
    skipped: u64,
    skipped_ever: u64,
}

impl TenSeconds {
    /// Counts one of the meter's seconds (`time` long, of `frames` frames with `draws` draws
    /// and `skipped` skips in all); the frame line once ten seconds have passed. `making`:
    /// the pipelines being made now.
    pub(crate) fn second(
        &mut self,
        time: Duration,
        frames: u32,
        draws: u64,
        skipped: u64,
        making: u64,
    ) -> Option<String> {
        self.time += time;
        self.frames += u64::from(frames);
        self.draws += draws;
        self.skipped += skipped;
        self.skipped_ever += skipped;
        if self.time < EVERY {
            return None;
        }
        let secs = self.time.as_secs_f64();
        let line = format!(
            "10 s: {secs:.1} s, {} frames, {:.1} fps, {:.0} draws/frame; not_ready_skips={} (since start {}), {making} \
             pipelines being made",
            self.frames,
            self.frames as f64 / secs,
            self.draws as f64 / self.frames.max(1) as f64,
            self.skipped,
            self.skipped_ever,
        );
        *self = TenSeconds {
            skipped_ever: self.skipped_ever,
            ..TenSeconds::default()
        };
        Some(line)
    }
}

/// Frames longer than this (ms) get an immediate spike line
/// ([`spike_line`]): at 60 fps a frame budget is 16.7 ms, so 44 ms is a
/// frame that visibly stalled, not ordinary jitter.
const SPIKE_MS: f64 = 44.0;

/// The rolling window the ten-second summary is taken over.
const DIAG_WINDOW: Duration = Duration::from_secs(10);

pub(crate) fn diag_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("ENGINE_PERF_DIAG").as_deref() == Ok("1"))
}

#[derive(Clone, Copy)]
pub(crate) enum Stage {
    DrawRec,
    Binds,
    PsoWait,
    FenceWait,
}

impl Stage {
    fn index(self) -> usize {
        match self {
            Stage::DrawRec => 0,
            Stage::Binds => 1,
            Stage::PsoWait => 2,
            Stage::FenceWait => 3,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Stage::DrawRec => "draw_rec",
            Stage::Binds => "binds",
            Stage::PsoWait => "pso_wait",
            Stage::FenceWait => "fence_wait",
        }
    }
}

static STAGE_US: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static STAGE_CALLS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Times one hot-path stage when `ENGINE_PERF_DIAG=1`; when off, `since` is
/// `None` and dropping it costs only that branch.
pub(crate) struct StageTimer {
    stage: Stage,
    since: Option<Instant>,
}

impl StageTimer {
    pub(crate) fn start(stage: Stage) -> Self {
        StageTimer { stage, since: diag_enabled().then(Instant::now) }
    }
}

impl Drop for StageTimer {
    fn drop(&mut self) {
        let Some(since) = self.since else { return };
        let i = self.stage.index();
        STAGE_US[i].fetch_add(since.elapsed().as_micros() as u64, Ordering::Relaxed);
        STAGE_CALLS[i].fetch_add(1, Ordering::Relaxed);
    }
}

/// The stage time accumulated since the last call, in ms per stage.
pub(crate) fn take_stages() -> [f64; 4] {
    STAGE_US.each_ref().map(|us| us.swap(0, Ordering::Relaxed) as f64 / 1000.0)
}

fn pct(sorted: &[f64], share: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * share).round() as usize]
}

/// Per-frame stage totals over a rolling ten seconds: every 10 s a summary
/// line (avg/p95/p99/max per stage), and an immediate spike line for any
/// frame over [`SPIKE_MS`].
pub(crate) struct FrameDiag {
    samples: VecDeque<(Instant, f64, [f64; 4])>,
    summary_at: Instant,
}

impl FrameDiag {
    pub(crate) fn new(now: Instant) -> Self {
        FrameDiag { samples: VecDeque::new(), summary_at: now }
    }

    /// Records one presented frame; true when it spiked.
    pub(crate) fn frame(&mut self, now: Instant, frame_ms: f64, stages: [f64; 4]) -> bool {
        let spike = frame_ms > SPIKE_MS;
        self.samples.push_back((now, frame_ms, stages));
        while self.samples.front().is_some_and(|(t, ..)| now.duration_since(*t) > DIAG_WINDOW) {
            self.samples.pop_front();
        }
        spike
    }

    /// The ten-second summary, once ten seconds have passed since the last.
    pub(crate) fn summary(&mut self, now: Instant) -> Option<String> {
        if now.duration_since(self.summary_at) < DIAG_WINDOW {
            return None;
        }
        self.summary_at = now;
        if self.samples.is_empty() {
            return None;
        }
        let mut series: [Vec<f64>; 5] = Default::default();
        for (_, frame_ms, stages) in &self.samples {
            series[0].push(*frame_ms);
            for (slot, value) in series[1..].iter_mut().zip(stages.iter()) {
                slot.push(*value);
            }
        }
        let names = ["frame", Stage::DrawRec.name(), Stage::Binds.name(), Stage::PsoWait.name(), Stage::FenceWait.name()];
        let mut line = format!("perf diag 10 s: {} frames", self.samples.len());
        for (name, values) in names.into_iter().zip(series.iter_mut()) {
            let sorted = values;
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let avg = sorted.iter().sum::<f64>() / sorted.len().max(1) as f64;
            line.push_str(&format!(
                "; {name} avg {avg:.2} p95 {:.2} p99 {:.2} max {:.2} ms",
                pct(sorted, 0.95),
                pct(sorted, 0.99),
                pct(sorted, 1.0)
            ));
        }
        Some(line)
    }
}

/// The line written at once for a frame over [`SPIKE_MS`]: what the frame's
/// stages cost, and the contention the pager and the deferred retirements
/// were showing then.
pub(crate) fn spike_line(frame_ms: f64, stages: [f64; 4]) -> String {
    let (yields, streak_max, elastic) = crate::pager::diag_counts();
    format!(
        "perf diag spike: frame {frame_ms:.2} ms (>{SPIKE_MS:.1}); stages draw_rec {:.3} binds {:.3} pso_wait {:.3} \
         fence_wait {:.3} ms; pager yield_now total={yields} longest streak={streak_max} elastic_raise={elastic}; \
         deferred heap retirement depth={}; SlotHolds stripe waits={}",
        stages[0],
        stages[1],
        stages[2],
        stages[3],
        crate::host::retired_waiting(),
        crate::descriptor::host::slot_stripe_waits(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_comes_every_ten_seconds_and_keeps_the_skips_since_the_start() {
        let second = Duration::from_secs(1);
        let mut ten = TenSeconds::default();
        for _ in 0..9 {
            assert_eq!(ten.second(second, 60, 600, 0, 0), None);
        }
        let line = ten.second(second, 60, 600, 3, 5).expect("the tenth second");
        assert_eq!(
            line,
            "10 s: 10.0 s, 600 frames, 60.0 fps, 10 draws/frame; not_ready_skips=3 (since start 3), 5 pipelines being made"
        );
        for _ in 0..9 {
            assert_eq!(ten.second(second, 30, 0, 0, 0), None);
        }
        let line = ten
            .second(second, 30, 0, 0, 0)
            .expect("the twentieth second");
        assert!(line.contains("300 frames, 30.0 fps"), "{line}");
        assert!(line.contains("not_ready_skips=0 (since start 3)"), "{line}");
    }

    #[test]
    fn diag_spikes_only_past_44_ms_and_summarizes_at_ten_seconds() {
        let start = Instant::now();
        let mut diag = FrameDiag::new(start);
        assert!(!diag.frame(start, 44.0, [0.0; 4]), "44.0 ms exactly does not spike");
        assert!(diag.frame(start, 44.1, [1.0, 2.0, 3.0, 4.0]), "44.1 ms spikes");
        assert_eq!(diag.summary(start), None);
        let later = start + Duration::from_secs(10);
        let line = diag.summary(later).expect("a summary after ten seconds");
        assert!(line.contains("2 frames"), "{line}");
        assert!(line.contains("frame avg"), "{line}");
        assert!(line.contains("draw_rec avg"), "{line}");
        assert!(line.contains("pso_wait"), "{line}");
        assert!(line.contains("fence_wait"), "{line}");
        assert_eq!(diag.summary(later), None, "not again until the next ten seconds");
    }

    #[test]
    fn diag_percentiles_read_the_sorted_series() {
        let mut series: Vec<f64> = (1..=100).map(f64::from).collect();
        series.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(pct(&series, 0.0), 1.0);
        assert_eq!(pct(&series, 0.5), 51.0);
        assert_eq!(pct(&series, 1.0), 100.0);
        assert_eq!(pct(&[], 0.95), 0.0);
    }
}
