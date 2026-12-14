//! The ten-second lines every build writes to its log, so a run can be checked from its log
//! alone: `10 s: ...` (the frames, and the draws and dispatches skipped for want of a host
//! pipeline, `not_ready_skips`), then ray tracing's `RT: 10 s: ...` and `RT: memory: ...`
//! (`crate::rt::log_ten_seconds`).

use std::time::Duration;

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
}
