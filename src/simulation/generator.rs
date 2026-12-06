use super::profile::TrafficProfile;
use rand::{SeedableRng, rngs::StdRng};
use rand_distr::{Distribution, Poisson};

#[derive(Debug, Clone)]
pub struct TrafficGenerator {
    rng: StdRng,
    seed: u64,
}

impl TrafficGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            // The StdRng stores the internal state of the pseudorandom number generator.
            // Each time sample() is called, this state changes
            rng: StdRng::seed_from_u64(seed),
            seed,
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn reset(&mut self) {
        self.rng = StdRng::seed_from_u64(self.seed);
    }

    // Generation of arrivals on one lane
    pub fn generate_lane(&mut self, arrival_rate: f64, dt: f64) -> u64 {
        assert!(
            arrival_rate.is_finite() && arrival_rate >= 0.0,
            "Arrival rate must be finite and non-negative"
        );
        assert!(
            dt.is_finite() && dt > 0.0,
            "Time step must be finite and positive"
        );

        let lambda = arrival_rate * dt;
        if lambda == 0.0 {
            return 0;
        };

        let distribution = Poisson::new(lambda).expect("Invalid Poisson distribution parameter");
        // .sample generate a random value of T, using rng as the source of randomness
        distribution.sample(&mut self.rng) as u64
    }

    // Generation of arrivals on all lanes
    pub fn generate(&mut self, arrival_rates: &[f64], dt: f64) -> Vec<u64> {
        arrival_rates
            .iter()
            .map(|&rate| self.generate_lane(rate, dt))
            .collect()
    }

    pub fn generate_at(&mut self, profiles: &[TrafficProfile], time: u64, dt: f64) -> Vec<u64> {
        profiles
            .iter()
            .map(|profile| {
                let rate = profile.rate_at(time);
                self.generate_lane(rate, dt)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulation::profile::TrafficInterval;

    #[test]
    fn test_seed() {
        let generator = TrafficGenerator::new(42);
        assert_eq!(generator.seed, 42);
    }

    #[test]
    fn test_zero_arrival_rate() {
        let mut generator = TrafficGenerator::new(42);
        for _ in 0..100 {
            assert_eq!(generator.generate_lane(0.0, 0.1), 0);
        }
    }

    #[test]
    fn test_same_seed() {
        let mut first = TrafficGenerator::new(42);
        let mut second = TrafficGenerator::new(42);

        let rates = [0.2, 0.2, 0.1, 0.1];
        for _ in 0..1000 {
            assert_eq!(first.generate(&rates, 1.0), second.generate(&rates, 1.0))
        }
    }

    #[test]
    fn test_reset() {
        let mut generator = TrafficGenerator::new(42);
        let first: Vec<u64> = (0..100)
            .map(|_| generator.generate_lane(0.5, 1.0))
            .collect();
        generator.reset();
        let second: Vec<u64> = (0..100)
            .map(|_| generator.generate_lane(0.5, 1.0))
            .collect();
        assert_eq!(first, second);
    }

    #[test]
    fn test_dynamic_lane_count() {
        let mut generator = TrafficGenerator::new(42);
        assert_eq!(generator.generate(&[0.2; 3], 1.0).len(), 3);
        assert_eq!(generator.generate(&[0.2; 4], 1.0).len(), 4);
        assert_eq!(generator.generate(&[0.2; 5], 1.0).len(), 5);
    }

    #[test]
    fn test_empty_rates() {
        let mut generator = TrafficGenerator::new(42);
        assert!(generator.generate(&[], 1.0).is_empty());
    }

    #[test]
    fn test_mean_arrival_rate() {
        let mut generator = TrafficGenerator::new(42);
        let steps = 100_000;
        let rate = 0.2;
        let total: u64 = (0..steps).map(|_| generator.generate_lane(rate, 1.0)).sum();
        let actual_rate = total as f64 / steps as f64;
        assert!(
            (actual_rate - rate).abs() < 0.01,
            "Unexpected mean arrival rate: {}",
            actual_rate
        )
    }

    #[test]
    fn test_generate_at() {
        let mut generator = TrafficGenerator::new(42);
        let profiles = vec![
            TrafficProfile::new(0.2, vec![TrafficInterval::new(0, 100, 0.0)]),
            TrafficProfile::constant(0.0),
        ];
        assert_eq!(generator.generate_at(&profiles, 50, 1.0), vec![0, 0]);
    }

    #[test]
    #[should_panic(expected = "Arrival rate must be finite and non-negative")]
    fn test_negative_arrival_rate() {
        let mut generator = TrafficGenerator::new(42);

        generator.generate_lane(-0.2, 1.0);
    }

    #[test]
    #[should_panic(expected = "Time step must be finite and positive")]
    fn test_invalid_time_step() {
        let mut generator = TrafficGenerator::new(42);

        generator.generate_lane(0.2, 0.0);
    }
}
