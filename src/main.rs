use std::{error::Error, fs, time::Instant};

use traffic_control::{
    controller::{
        adaptive::AdaptiveController,
        fixed_time::{FixedTimeConfig, FixedTimeController},
    },
    domain::intersection::IntersectionConfig,
    experiment::{
        config::{ControllerSpec, ExperimentConfig},
        export::{export_results, export_summaries},
        runner::ExperimentRunner,
        scenario::Scenario,
        statistics::summarize,
    },
};

fn main() -> Result<(), Box<dyn Error>> {
    let intersection = IntersectionConfig::four_way();
    let scenarios = Scenario::standard_scenarios(intersection, 3600);
    let controllers = vec![
        ControllerSpec::new("FixedTime 30/30", |_| {
            Box::new(FixedTimeController::new(FixedTimeConfig {
                north_south_green: 30,
                east_west_green: 30,
            }))
        }),
        ControllerSpec::new("FixedTime 40/20", |_| {
            Box::new(FixedTimeController::new(FixedTimeConfig {
                north_south_green: 40,
                east_west_green: 20,
            }))
        }),
        ControllerSpec::new("Adaptive", |_| Box::new(AdaptiveController::default())),
    ];
    let seeds: Vec<u64> = (1..=30).collect();
    let config = ExperimentConfig::new(scenarios, controllers, seeds);
    println!("Total experiments: {}", config.total_runs());
    let runner = ExperimentRunner::new(config);
    let start = Instant::now();
    let mut last_progress = 0;
    let results = runner.run_with_progress(|completed, total, result| {
        let progress = completed * 100 / total;
        if progress != last_progress {
            println!(
                "[{:3}%] {}/{} | {} | {}",
                progress, completed, total, result.scenario, result.controller,
            );

            last_progress = progress;
        }
    });
    println!("\nExecution time: {:.2?}", start.elapsed());
    let summaries = summarize(&results);
    println!(
        "\n{:<20} {:<20} {:>12} {:>12} {:>12}",
        "Scenario", "Controller", "Delay", "Queue", "Throughput",
    );
    println!("{}", "-".repeat(82));
    for summary in &summaries {
        println!(
            "{:<20} {:<20} {:>12.2} {:>12.2} {:>12.2}",
            summary.scenario,
            summary.controller,
            summary.total_delay.mean,
            summary.average_queue.mean,
            summary.throughput.mean,
        );
    }
    fs::create_dir_all("output")?;
    export_results("output/results.csv", &results)?;
    export_summaries("output/summary.csv", &summaries)?;
    println!("\nResults saved to output/");
    Ok(())
}
