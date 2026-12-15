//! Small, deterministic change detector. Inputs are equally sized RGB thumbnails.
//! Minor changes (a cursor, clock, or caret) do not count as a new slide.
const MIN_GAP_MS: u64 = 10_000;
const SETTLE_MS: u64 = 1_000;

fn changed_fraction(a: &[u8], b: &[u8]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 1.0;
    }
    let changed = a
        .chunks_exact(3)
        .zip(b.chunks_exact(3))
        .filter(|(a, b)| {
            a.iter()
                .zip(b.iter())
                .map(|(a, b)| a.abs_diff(*b) as u32)
                .sum::<u32>()
                > 72
        })
        .count();
    changed as f64 / (a.len() / 3) as f64
}

#[derive(Default)]
pub struct ChangeDetector {
    saved: Option<Vec<u8>>,
    candidate: Vec<u8>,
    stable_since: u64,
    last_saved: u64,
}

impl ChangeDetector {
    /// Returns true only for the initial frame or a settled, meaningful change.
    pub fn observe(&mut self, frame: &[u8], now: u64) -> bool {
        if self.saved.is_none() {
            self.accept(frame, now);
            return true;
        }
        if changed_fraction(&self.candidate, frame) > 0.015 {
            self.candidate = frame.to_vec();
            self.stable_since = now;
        }
        if now.saturating_sub(self.last_saved) < MIN_GAP_MS
            || now.saturating_sub(self.stable_since) < SETTLE_MS
            || changed_fraction(self.saved.as_ref().unwrap(), frame) < 0.03
        {
            return false;
        }
        self.accept(frame, now);
        true
    }

    fn accept(&mut self, frame: &[u8], now: u64) {
        self.saved = Some(frame.to_vec());
        self.candidate = frame.to_vec();
        self.stable_since = now;
        self.last_saved = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(value: u8) -> Vec<u8> {
        vec![value; 3000]
    }

    #[test]
    fn initial_frame_and_no_duplicates() {
        let mut d = ChangeDetector::default();
        assert!(d.observe(&frame(0), 0));
        assert!(!d.observe(&frame(0), 20_000));
    }

    #[test]
    fn ignores_cursor_and_small_noise() {
        let mut d = ChangeDetector::default();
        d.observe(&frame(0), 0);
        let mut cursor = frame(0);
        cursor[..30].fill(255);
        assert!(!d.observe(&cursor, 20_000));
        assert!(!d.observe(&cursor, 21_000));
        assert!(!d.observe(&frame(8), 30_000));
    }

    #[test]
    fn waits_for_settle_and_minimum_gap() {
        let mut d = ChangeDetector::default();
        d.observe(&frame(0), 0);
        assert!(!d.observe(&frame(255), 8_000));
        assert!(!d.observe(&frame(255), 9_000));
        assert!(d.observe(&frame(255), 10_000));
        assert!(!d.observe(&frame(100), 10_500));
        assert!(!d.observe(&frame(180), 11_000));
        assert!(!d.observe(&frame(180), 19_999));
        assert!(d.observe(&frame(180), 20_000));
    }

    #[test]
    fn transient_change_that_returns_is_not_saved() {
        let mut d = ChangeDetector::default();
        d.observe(&frame(0), 0);
        assert!(!d.observe(&frame(255), 20_000));
        assert!(!d.observe(&frame(0), 20_500));
        assert!(!d.observe(&frame(0), 22_000));
    }

    #[test]
    fn newest_settled_change_wins_during_cooldown() {
        let mut d = ChangeDetector::default();
        d.observe(&frame(0), 0);
        d.observe(&frame(90), 2_000);
        d.observe(&frame(180), 8_000);
        assert!(d.observe(&frame(180), 10_000));
        assert!(!d.observe(&frame(180), 30_000));
    }
}
