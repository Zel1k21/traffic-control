use traffic_control::{
    controller::{adaptive::AdaptiveController, fixed_time::FixedTimeController},
    domain::{direction::Direction, intersection::IntersectionConfig},
    experiment::{
        config::{ControllerSpec, ExperimentConfig},
        runner::ExperimentRunner,
        scenario::Scenario,
        statistics::{MetricSummary, summarize},
    },
};

fn create_runner() -> ExperimentRunner {
    let scenarios = vec![
        Scenario::low_load(IntersectionConfig::four_way(), 120),
        Scenario::asymmetric_load(IntersectionConfig::four_way(), 120),
    ];
    let controllers = vec![
        ControllerSpec::new("FixedTime", |_| Box::new(FixedTimeController::default())),
        ControllerSpec::new("Adaptive", |_| Box::new(AdaptiveController::default())),
    ];
    let config = ExperimentConfig::new(scenarios, controllers, vec![1, 2, 3]);
    ExperimentRunner::new(config)
}

#[test]
fn test_total_runs() {
    let runner = create_runner();
    assert_eq!(runner.config().total_runs(), 12);
}

#[test]
fn test_result_count() {
    let runner = create_runner();
    let results = runner.run();
    assert_eq!(results.len(), 12);
}

#[test]
fn test_vehicle_conservation() {
    let runner = create_runner();
    for result in runner.run() {
        assert!(result.is_balanced());
    }
}

#[test]
fn test_paired_arrivals() {
    let runner = create_runner();
    let results = runner.run();
    for pair in results.chunks_exact(2) {
        assert_eq!(pair[0].scenario, pair[1].scenario);
        assert_eq!(pair[0].seed, pair[1].seed);
        assert_eq!(pair[0].total_arrived, pair[1].total_arrived);
    }
}

#[test]
fn test_reproducibility() {
    let runner = create_runner();
    let first = runner.run();
    let second = runner.run();

    for (a, b) in first.iter().zip(&second) {
        assert_eq!(a.scenario, b.scenario);
        assert_eq!(a.controller, b.controller);
        assert_eq!(a.seed, b.seed);
        assert_eq!(a.total_arrived, b.total_arrived);
        assert_eq!(a.total_departed, b.total_departed);
        assert_eq!(a.total_delay, b.total_delay);
    }
}

#[test]
fn test_progress_callback() {
    let runner = create_runner();
    let mut calls = 0;
    runner.run_with_progress(|completed, total, _| {
        calls += 1;
        assert_eq!(completed, calls);
        assert_eq!(total, 12);
    });
    assert_eq!(calls, 12);
}

#[test]
fn test_metric_summary() {
    let summary = MetricSummary::calculate([10.0, 20.0, 30.0, 40.0, 50.0]).unwrap();

    assert_eq!(summary.count, 5);
    assert_eq!(summary.mean, 30.0);
    assert_eq!(summary.min, 10.0);
    assert_eq!(summary.max, 50.0);

    let expected = 250.0_f64.sqrt();

    assert!((summary.std_dev.unwrap() - expected).abs() < 1e-10);
}

#[test]
fn test_empty_metric() {
    let result = MetricSummary::calculate(Vec::<f64>::new());
    assert!(result.is_none());
}

#[test]
fn test_single_metric() {
    let result = MetricSummary::calculate([10.0]).unwrap();

    assert_eq!(result.mean, 10.0);
    assert_eq!(result.count, 1);
    assert!(result.std_dev.is_none());
}

#[test]
fn test_summary_groups() {
    let runner = create_runner();
    let results = runner.run();
    let summaries = summarize(&results);
    assert_eq!(summaries.len(), 4);
    for summary in summaries {
        assert_eq!(summary.runs, 3);
        assert_eq!(summary.total_delay.count, 3);
    }
}

#[test]
fn test_t_junction_scenario() {
    let intersection = IntersectionConfig::t_junction(Direction::North);
    let scenario = Scenario::asymmetric_load(intersection, 120);
    assert_eq!(scenario.config.intersection.lanes.len(), 3);
    assert_eq!(scenario.config.profiles.len(), 3);
    let config = ExperimentConfig::new(
        vec![scenario],
        vec![ControllerSpec::new("FixedTime", |_| {
            Box::new(FixedTimeController::default())
        })],
        vec![42],
    );

    let runner = ExperimentRunner::new(config);
    let results = runner.run();
    assert_eq!(results.len(), 1);
    assert!(results[0].is_balanced());
}

#[test]
#[should_panic(expected = "Seeds must be unique")]
fn test_duplicate_seeds() {
    ExperimentConfig::new(
        vec![Scenario::low_load(IntersectionConfig::four_way(), 120)],
        vec![ControllerSpec::new("FixedTime", |_| {
            Box::new(FixedTimeController::default())
        })],
        vec![1, 1],
    );
}
