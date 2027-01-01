use std::time::Duration;

/// Counts one turn per pulse from a single wheel magnet.
#[derive(Debug, Default)]
pub struct WheelCounter {
    turns: u64,
    last_pulse: Option<Duration>,
    period: Option<Duration>,
}

impl WheelCounter {
    /// Records a pulse using elapsed time from the same clock for every call.
    /// Returns false for duplicate or out-of-order timestamps without changing the counter.
    pub fn record(&mut self, timestamp: Duration) -> bool {
        if let Some(last) = self.last_pulse {
            if timestamp <= last {
                return false;
            }
            self.period = Some(timestamp - last);
        }

        self.last_pulse = Some(timestamp);
        self.turns += 1;
        true
    }

    /// Number of accepted pulses since the counter was created.
    pub fn turns(&self) -> u64 {
        self.turns
    }

    /// Time between the two most recent accepted pulses.
    pub fn period(&self) -> Option<Duration> {
        self.period
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_turn_counts_without_a_period() {
        let mut wheel = WheelCounter::default();
        assert_eq!(wheel.turns(), 0);
        assert!(wheel.record(Duration::ZERO));
        assert_eq!(wheel.turns(), 1);
        assert_eq!(wheel.period(), None);
    }

    #[test]
    fn period_tracks_the_latest_pair_of_turns() {
        let mut wheel = WheelCounter::default();
        for ms in [100, 600, 900] {
            assert!(wheel.record(Duration::from_millis(ms)));
        }
        assert_eq!(wheel.turns(), 3);
        assert_eq!(wheel.period(), Some(Duration::from_millis(300)));
    }

    #[test]
    fn stale_pulses_do_not_move_the_baseline() {
        let mut wheel = WheelCounter::default();
        assert!(wheel.record(Duration::ZERO));
        assert!(wheel.record(Duration::from_secs(2)));
        assert!(!wheel.record(Duration::from_secs(2)));
        assert!(!wheel.record(Duration::from_secs(1)));
        assert_eq!(wheel.turns(), 2);
        assert_eq!(wheel.period(), Some(Duration::from_secs(2)));

        assert!(wheel.record(Duration::from_secs(3)));
        assert_eq!(wheel.turns(), 3);
        assert_eq!(wheel.period(), Some(Duration::from_secs(1)));
    }
}
