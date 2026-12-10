use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::result::ExperimentResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSummary {
    pub count: usize,
    pub mean: f64,
    pub std_dev: Option<f64>,
    pub min: f64,
    pub max: f64,
}

impl MetricSummary {
    pub fn calculate(values: impl IntoIterator<Item = f64>) -> Option<Self> {
        let mut count = 0usize;
        let mut mean = 0.0;
        let mut m2 = 0.0;
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;

        for value in values {
            assert!(value.is_finite(), "Metric must be finite");
            count += 1;
            let delta = value - mean;
            mean += delta / count as f64;
            let delta2 = value - mean;
            m2 += delta * delta2;
            min = min.min(value);
            max = max.max(value);
        }

        if count == 0 {
            return None;
        }

        let std_dev = if count > 1 {
            Some((m2 / (count - 1) as f64).max(0.0).sqrt())
        } else {
            None
        };

        Some(Self {
            count,
            mean,
            std_dev,
            min,
            max,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentSummary {
    pub scenario: String,
    pub controller: String,
    pub runs: usize,
    pub total_arrived: MetricSummary,
    pub total_departed: MetricSummary,
    pub remaining_vehicles: MetricSummary,
    pub total_delay: MetricSummary,
    pub delay_per_arrival: Option<MetricSummary>,
    pub average_queue: MetricSummary,
    pub max_queue: MetricSummary,
    pub throughput: MetricSummary,
    pub completion_rate: Option<MetricSummary>,
}

impl ExperimentSummary {
    pub fn from_results(scenario: &str, controller: &str, results: &[&ExperimentResult]) -> Self {
        assert!(!results.is_empty());
        let metric = |extract: fn(&ExperimentResult) -> f64| {
            MetricSummary::calculate(results.iter().map(|r| extract(r))).unwrap()
        };

        Self {
            scenario: scenario.to_string(),
            controller: controller.to_string(),
            runs: results.len(),
            total_arrived: metric(|r| r.total_arrived as f64),
            total_departed: metric(|r| r.total_departed as f64),
            remaining_vehicles: metric(|r| r.remaining_vehicles as f64),
            total_delay: metric(|r| r.total_delay),
            delay_per_arrival: MetricSummary::calculate(
                results.iter().filter_map(|r| r.delay_per_arrival),
            ),
            average_queue: metric(|r| r.average_queue),
            max_queue: metric(|r| r.max_queue as f64),
            throughput: metric(|r| r.throughput),
            completion_rate: MetricSummary::calculate(
                results.iter().filter_map(|r| r.completion_rate),
            ),
        }
    }
}

pub fn summarize(results: &[ExperimentResult]) -> Vec<ExperimentSummary> {
    let mut groups: BTreeMap<(&str, &str), Vec<&ExperimentResult>> = BTreeMap::new();
    for result in results {
        let key = (result.scenario.as_str(), result.controller.as_str());
        groups.entry(key).or_default().push(result);
    }
    groups
        .into_iter()
        .map(|((scenario, controller), group)| {
            ExperimentSummary::from_results(scenario, controller, &group)
        })
        .collect()
}
