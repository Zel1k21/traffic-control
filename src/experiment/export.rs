use std::path::Path;

use serde::Serialize;

use super::{
    result::ExperimentResult,
    statistics::{ExperimentSummary, MetricSummary},
};

pub fn export_results(path: impl AsRef<Path>, results: &[ExperimentResult]) -> csv::Result<()> {
    let mut writer = csv::Writer::from_path(path)?;
    for result in results {
        writer.serialize(result)?;
    }
    writer.flush()?;
    Ok(())
}

#[derive(Serialize)]
struct SummaryRow<'a> {
    scenario: &'a str,
    controller: &'a str,
    metric: &'a str,

    count: usize,
    mean: f64,
    std_dev: Option<f64>,
    min: f64,
    max: f64,
}

pub fn export_summaries(
    path: impl AsRef<Path>,
    summaries: &[ExperimentSummary],
) -> csv::Result<()> {
    let mut writer = csv::Writer::from_path(path)?;

    for summary in summaries {
        let metrics: [(&str, Option<&MetricSummary>); 9] = [
            ("total_arrived", Some(&summary.total_arrived)),
            ("total_departed", Some(&summary.total_departed)),
            ("remaining_vehicles", Some(&summary.remaining_vehicles)),
            ("total_delay", Some(&summary.total_delay)),
            ("delay_per_arrival", summary.delay_per_arrival.as_ref()),
            ("average_queue", Some(&summary.average_queue)),
            ("max_queue", Some(&summary.max_queue)),
            ("throughput", Some(&summary.throughput)),
            ("completion_rate", summary.completion_rate.as_ref()),
        ];

        for (name, metric) in metrics {
            if let Some(metric) = metric {
                writer.serialize(SummaryRow {
                    scenario: &summary.scenario,
                    controller: &summary.controller,
                    metric: name,
                    count: metric.count,
                    mean: metric.mean,
                    std_dev: metric.std_dev,
                    min: metric.min,
                    max: metric.max,
                })?;
            }
        }
    }
    writer.flush()?;
    Ok(())
}
