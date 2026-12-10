use serde::{Deserialize, Serialize};

use crate::domain::intersection::IntersectionStats;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentResult {
    pub scenario: String,
    pub controller: String,
    pub seed: u64,

    pub elapsed_time: u64,
    pub total_arrived: u64,
    pub total_departed: u64,
    pub remaining_vehicles: u64,
    pub total_delay: f64,
    pub delay_per_arrival: Option<f64>,
    pub average_queue: f64,
    pub max_queue: u64,
    pub throughput: f64,
    pub completion_rate: Option<f64>,
}

impl ExperimentResult {
    pub fn new(
        scenario: impl Into<String>,
        controller: impl Into<String>,
        seed: u64,
        stats: IntersectionStats,
    ) -> Self {
        let delay_per_arrival = if stats.total_arrived > 0 {
            Some(stats.total_delay / stats.total_arrived as f64)
        } else {
            None
        };

        let completion_rate = if stats.total_arrived > 0 {
            Some(stats.total_departed as f64 / stats.total_arrived as f64 * 100.0)
        } else {
            None
        };

        Self {
            scenario: scenario.into(),
            controller: controller.into(),
            seed,

            elapsed_time: stats.elapsed_time,
            total_arrived: stats.total_arrived,
            total_departed: stats.total_departed,
            remaining_vehicles: stats.remaining_vehicles,
            total_delay: stats.total_delay,
            delay_per_arrival,
            average_queue: stats.average_queue,
            max_queue: stats.max_queue,
            throughput: stats.throughput,
            completion_rate,
        }
    }

    pub fn is_balanced(&self) -> bool {
        self.total_arrived == self.total_departed + self.remaining_vehicles
    }
}
