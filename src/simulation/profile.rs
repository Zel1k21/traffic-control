#[derive(Debug, Clone, Copy)]
pub struct TrafficInterval {
    pub start: u64,
    pub end: u64,
    pub multiplier: f64,
}

impl TrafficInterval {
    pub fn new(start: u64, end: u64, multiplier: f64) -> Self {
        assert!(start < end, "Interval start must be less than end");
        assert!(
            multiplier.is_finite() && multiplier >= 0.0,
            "Multiplier must be finite and non-negative"
        );

        Self {
            start,
            end,
            multiplier,
        }
    }

    pub fn contains(&self, time: u64) -> bool {
        time >= self.start && time < self.end
    }
}

#[derive(Debug, Clone)]
pub struct TrafficProfile {
    base_rate: f64,
    intervals: Vec<TrafficInterval>,
}

impl TrafficProfile {
    pub fn new(base_rate: f64, mut intervals: Vec<TrafficInterval>) -> Self {
        assert!(
            base_rate.is_finite() && base_rate >= 0.0,
            "Base rate must be finite and non-negative"
        );

        for interval in &intervals {
            assert!(interval.start < interval.end);
            assert!(interval.multiplier.is_finite() && interval.multiplier >= 0.0);
        }

        // Sorting intervals by start time
        intervals.sort_by_key(|interval| interval.start);

        // Checking for the absence of intersections
        for pair in intervals.windows(2) {
            assert!(
                pair[0].end <= pair[1].start,
                "Traffic intervals must not overlap"
            );
        }

        Self {
            base_rate,
            intervals,
        }
    }

    // Profile with constant intensity
    pub fn constant(base_rate: f64) -> Self {
        Self::new(base_rate, Vec::new())
    }

    pub fn base_rate(&self) -> f64 {
        self.base_rate
    }

    pub fn multiplier_at(&self, time: u64) -> f64 {
        self.intervals
            .iter()
            .find(|interval| interval.contains(time))
            .map(|interval| interval.multiplier)
            .unwrap_or(1.0)
    }

    pub fn rate_at(&self, time: u64) -> f64 {
        self.base_rate * self.multiplier_at(time)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constant_profile() {
        let profile = TrafficProfile::constant(0.2);
        assert_eq!(profile.rate_at(0), 0.2);
        assert_eq!(profile.rate_at(1000), 0.2);
    }

    #[test]
    fn test_interval_boundaries() {
        let interval = TrafficInterval::new(100, 200, 0.2);
        assert!(!interval.contains(99));
        assert!(interval.contains(100));
        assert!(interval.contains(199));
        assert!(!interval.contains(200));
    }

    #[test]
    fn test_variable_profiles() {
        let profile = TrafficProfile::new(
            0.2,
            vec![
                TrafficInterval::new(100, 200, 2.0),
                TrafficInterval::new(300, 400, 0.5),
            ],
        );
        assert_eq!(profile.rate_at(0), 0.2);
        assert_eq!(profile.rate_at(150), 0.4);
        assert_eq!(profile.rate_at(250), 0.2);
        assert_eq!(profile.rate_at(350), 0.1);
        assert_eq!(profile.rate_at(400), 0.2);
    }

    #[test]
    fn test_unsorted_intervals() {
        let profile = TrafficProfile::new(
            0.2,
            vec![
                TrafficInterval::new(300, 400, 0.5),
                TrafficInterval::new(100, 200, 2.0),
            ],
        );
        assert_eq!(profile.rate_at(150), 0.4);
        assert_eq!(profile.rate_at(350), 0.1);
    }

    #[test]
    fn test_adjacent_intervals() {
        let profile = TrafficProfile::new(
            0.2,
            vec![
                TrafficInterval::new(100, 200, 2.0),
                TrafficInterval::new(200, 300, 0.5),
            ],
        );
        assert_eq!(profile.rate_at(199), 0.4);
        assert_eq!(profile.rate_at(200), 0.1);
    }

    #[test]
    #[should_panic(expected = "Traffic intervals must not overlap")]
    fn test_overlapping_intervals() {
        TrafficProfile::new(
            0.2,
            vec![
                TrafficInterval::new(100, 300, 2.0),
                TrafficInterval::new(200, 400, 0.5),
            ],
        );
    }

    #[test]
    #[should_panic(expected = "Interval start must be less than end")]
    fn test_invalid_interval() {
        TrafficInterval::new(200, 100, 1.0);
    }

    #[test]
    #[should_panic(expected = "Multiplier must be finite and non-negative")]
    fn test_negative_multiplier() {
        TrafficInterval::new(100, 200, -1.0);
    }
}
