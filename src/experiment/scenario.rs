use crate::{
    domain::{direction::Direction, intersection::IntersectionConfig},
    simulation::config::SimulationConfig,
};

#[derive(Debug, Clone)]
pub struct Scenario {
    pub name: String,
    pub config: SimulationConfig,
}

impl Scenario {
    pub fn new(name: impl Into<String>, config: SimulationConfig) -> Self {
        Self {
            name: name.into(),
            config,
        }
    }

    pub fn constant(
        name: impl Into<String>,
        mut intersection: IntersectionConfig,
        ns_rate: f64,
        ew_rate: f64,
        duration: u64,
    ) -> Self {
        for lane in &mut intersection.lanes {
            lane.arrival_rate = match lane.direction {
                Direction::North | Direction::South => ns_rate,
                Direction::East | Direction::West => ew_rate,
            };
        }
        let mut config = SimulationConfig::constant(intersection, 0, duration);
        config.history_interval = None;
        Self::new(name, config)
    }

    pub fn low_load(intersection: IntersectionConfig, duration: u64) -> Self {
        Self::constant("Low load", intersection, 0.05, 0.05, duration)
    }

    pub fn balanced_load(intersection: IntersectionConfig, duration: u64) -> Self {
        Self::constant("Balanced load", intersection, 0.15, 0.15, duration)
    }

    pub fn asymmetric_load(intersection: IntersectionConfig, duration: u64) -> Self {
        Self::constant("Asymmetric load", intersection, 0.2, 0.1, duration)
    }

    pub fn high_load(intersection: IntersectionConfig, duration: u64) -> Self {
        Self::constant("High load", intersection, 0.25, 0.25, duration)
    }

    pub fn rush_hour(mut intersection: IntersectionConfig, duration: u64) -> Self {
        for lane in &mut intersection.lanes {
            lane.arrival_rate = match lane.direction {
                Direction::North | Direction::South => 0.2,
                Direction::East | Direction::West => 0.1,
            };
        }
        let mut config = SimulationConfig::rush_hour(intersection, 0, duration);
        config.history_interval = None;
        Self::new("Rush hour", config)
    }

    pub fn standard_scenarios(intersection: IntersectionConfig, duration: u64) -> Vec<Self> {
        vec![
            Self::low_load(intersection.clone(), duration),
            Self::balanced_load(intersection.clone(), duration),
            Self::asymmetric_load(intersection.clone(), duration),
            Self::high_load(intersection.clone(), duration),
            Self::rush_hour(intersection, duration),
        ]
    }
}
