use traffic_control::{
    controller::{adaptive::AdaptiveController, fixed_time::FixedTimeController},
    domain::{intersection::IntersectionConfig, phase::Phase, traffic_light::Action},
    simulation::{config::SimulationConfig, engine::SimulationEngine},
};

fn create_engine(duration: u64, seed: u64, history_interval: Option<u64>) -> SimulationEngine {
    let mut config = SimulationConfig::constant(IntersectionConfig::four_way(), seed, duration);
    config.history_interval = history_interval;
    SimulationEngine::new(config, Box::new(FixedTimeController::default()))
}

// 1. Initial state of the engine
#[test]
fn test_initial_state() {
    let engine = create_engine(100, 42, Some(1));

    assert_eq!(engine.time(), 0);
    assert_eq!(engine.duration(), 100);
    assert_eq!(engine.remaining_steps(), 100);
    assert_eq!(engine.progress(), 0.0);

    assert!(!engine.is_finished());
    assert!(engine.history().is_empty());

    assert_eq!(engine.stats().total_arrived, 0);
    assert_eq!(engine.stats().total_departed, 0);
}

// 2. Performing a single step
#[test]
fn test_single_step() {
    let mut engine = create_engine(100, 42, Some(1));
    let step = engine.step().unwrap();
    assert_eq!(step.state_before.time, 0);
    assert_eq!(step.state_after.time, 1);
    assert_eq!(step.result.time, 1);

    assert_eq!(engine.time(), 1);
    assert_eq!(engine.history().len(), 1);
}

// 3. Completion of the simulation
#[test]
fn test_simulation_completion() {
    let mut engine = create_engine(100, 42, Some(1));
    let stats = engine.run();

    assert_eq!(stats.elapsed_time, 100);
    assert_eq!(engine.time(), 100);
    assert_eq!(engine.progress(), 1.0);

    assert!(engine.is_finished());
    assert!(engine.step().is_none());

    assert_eq!(engine.history().len(), 100);
}

// 4. Performing a limited number of steps
#[test]
fn test_run_for() {
    let mut engine = create_engine(100, 42, Some(1));

    assert_eq!(engine.run_for(30), 30);
    assert_eq!(engine.time(), 30);

    assert_eq!(engine.run_for(100), 70);
    assert_eq!(engine.time(), 100);

    assert_eq!(engine.run_for(10), 0);
}

// 5. History saving interval
#[test]
fn test_history_interval() {
    let mut engine = create_engine(100, 42, Some(10));
    engine.run();
    assert_eq!(engine.history().len(), 10);

    for (index, step) in engine.history().steps().iter().enumerate() {
        assert_eq!(step.state_after.time, (index as u64 + 1) * 10);
    }
}

// 6. Saving the last step
#[test]
fn test_final_history_record() {
    let mut engine = create_engine(105, 42, Some(10));
    engine.run();
    assert_eq!(engine.history().len(), 11);
    let last = engine.history().last().unwrap();
    assert_eq!(last.state_after.time, 105);
}

// 7. Disabling History
#[test]
fn test_disabled_history() {
    let mut engine = create_engine(100, 42, None);
    let stats = engine.run();
    assert_eq!(stats.elapsed_time, 100);
    assert!(engine.history().is_empty());
}

// 8. Reset simulation
#[test]
fn test_reset() {
    let mut engine = create_engine(100, 42, Some(1));
    engine.run();
    engine.reset();

    assert_eq!(engine.time(), 0);
    assert_eq!(engine.progress(), 0.0);
    assert!(!engine.is_finished());
    assert!(engine.history().is_empty());

    let stats = engine.stats();

    assert_eq!(stats.total_arrived, 0);
    assert_eq!(stats.total_departed, 0);
    assert_eq!(stats.remaining_vehicles, 0);
    assert_eq!(stats.total_delay, 0.0);
    assert_eq!(engine.state().phase, Phase::NorthSouthGreen);
}

// 9. Reproducibility of the experiment
#[test]
fn test_reproducibility() {
    let mut engine = create_engine(1000, 42, Some(1));
    let first = engine.run();
    let first_arrival: Vec<_> = engine
        .history()
        .steps()
        .iter()
        .map(|step| step.result.arrived.clone())
        .collect();
    engine.reset();
    let second = engine.run();
    let second_arrivals: Vec<_> = engine
        .history()
        .steps()
        .iter()
        .map(|step| step.result.arrived.clone())
        .collect();
    assert_eq!(first_arrival, second_arrivals);
    assert_eq!(first.total_arrived, second.total_arrived);
    assert_eq!(first.total_departed, second.total_departed);
    assert_eq!(first.total_delay, second.total_delay);
}

// 10. The same streams for different controllers
#[test]
fn test_identical_traffic_for_controllers() {
    let config = SimulationConfig::constant(IntersectionConfig::four_way(), 42, 1000);
    let mut fixed = SimulationEngine::new(config.clone(), Box::new(FixedTimeController::default()));
    let mut adaptive = SimulationEngine::new(config, Box::new(AdaptiveController::default()));

    while let Some(fixed_step) = fixed.step() {
        let adaptive_step = adaptive.step().unwrap();
        assert_eq!(fixed_step.result.arrived, adaptive_step.result.arrived);
    }
    assert!(adaptive.is_finished());
    assert_eq!(fixed.stats().total_arrived, adaptive.stats().total_arrived);
}

// 11. Car balance
#[test]
fn test_vehicle_conservation() {
    let mut engine = create_engine(3600, 42, None);
    let stats = engine.run();
    assert_eq!(
        stats.total_arrived,
        stats.total_departed + stats.remaining_vehicles
    );
}

// 12. Managing external actions
#[test]
fn test_external_action() {
    let mut engine = create_engine(100, 42, Some(1));
    for _ in 0..9 {
        engine.step_with_action(Action::Switch).unwrap();
    }
    assert_eq!(engine.state().phase, Phase::NorthSouthGreen);
    let step = engine.step_with_action(Action::Switch).unwrap();
    assert_eq!(step.action, Action::Switch);
    assert_eq!(step.state_after.phase, Phase::NorthSouthYellow);
}

// 13. Reset with new seed
#[test]
fn test_reset_with_seed() {
    let mut engine = create_engine(100, 42, Some(1));
    engine.run();
    engine.reset_with_seed(123);

    assert_eq!(engine.config().seed, 123);
    assert_eq!(engine.time(), 0);
    assert!(engine.history().is_empty());

    let mut reference = create_engine(100, 123, Some(1));
    while let Some(step) = engine.step() {
        let expected = reference.step().unwrap();
        assert_eq!(step.result.arrived, expected.result.arrived);
    }
}
