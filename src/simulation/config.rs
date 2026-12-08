use crate::domain::{
    direction::Direction,
    intersection::{Intersection, IntersectionConfig},
};

use super::profile::{TrafficInterval, TrafficProfile};

#[derive(Debug, Clone)]
pub struct SimulationConfig {
    pub intersection: IntersectionConfig,
    pub profiles: Vec<TrafficProfile>,
    pub seed: u64,
    pub duration: u64,
    pub history_interval: Option<u64>, // Frequency of history preservation
}

impl SimulationConfig {
    pub fn new(
        intersection: IntersectionConfig,
        profiles: Vec<TrafficProfile>,
        seed: u64,
        duration: u64,
        history_interval: Option<u64>,
    ) -> Self {
        let config = Self {
            intersection,
            profiles,
            seed,
            duration,
            history_interval,
        };
        config.validate();
        config
    }

    pub fn validate(&self) {
        assert!(self.duration > 0, "Simulation duration must be positive");
        assert_eq!(
            self.profiles.len(),
            self.intersection.lanes.len(),
            "Each lane must have a traffic profile"
        );
        if let Some(interval) = self.history_interval {
            assert!(interval > 0, "History interval must be positive");
        }
    }

    // A standard scenario with constant load
    pub fn constant(intersection: IntersectionConfig, seed: u64, duration: u64) -> Self {
        let model = Intersection::new(intersection.clone());
        let profiles = model
            .lanes()
            .iter()
            .map(|lane| TrafficProfile::new(lane.arrival_rate(), vec![]))
            .collect();

        Self::new(intersection, profiles, seed, duration, Some(1))
    }

    // Scenario with increased load intervals
    pub fn rush_hour(intersection: IntersectionConfig, seed: u64, duration: u64) -> Self {
        let model = Intersection::new(intersection.clone());
        let profiles = model
            .lanes()
            .iter()
            .map(|lane| {
                let intervals = match lane.direction {
                    Direction::North | Direction::South => {
                        vec![TrafficInterval::new(600, 1800, 1.5)]
                    }

                    Direction::East | Direction::West => {
                        vec![TrafficInterval::new(2400, 3000, 2.0)]
                    }
                };

                TrafficProfile::new(lane.arrival_rate(), intervals)
            })
            .collect();

        Self::new(intersection, profiles, seed, duration, Some(1))
    }
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self::constant(IntersectionConfig::four_way(), 42, 3600)
    }
}
