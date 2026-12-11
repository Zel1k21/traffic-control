use traffic_control::{
    controller::{
        fixed_time::FixedTimeController,
        q_learning::{agent::AgentMode, config::QLearningConfig, controller::QLearningController},
    },
    domain::intersection::IntersectionConfig,
    simulation::{
        config::SimulationConfig,
        engine::SimulationEngine,
        training::{config::TrainingConfig, episode::run_episode, runner::TrainingRunner},
    },
};

fn make_test_engine() -> SimulationEngine {
    let config = SimulationConfig::constant(IntersectionConfig::four_way(), 42, 100);
    SimulationEngine::new(config, Box::new(FixedTimeController::default()))
}

#[test]
fn training_episode_updates_q_table() {
    let mut engine = make_test_engine();
    let mut controller = QLearningController::new(QLearningConfig::default(), 10, 60);
    let result = run_episode(&mut engine, &mut controller, 1, 42);

    assert!(result.steps > 0);
    assert!(result.q_table_size > 0);
    assert_eq!(result.learning_updates, result.steps,);
    assert_eq!(controller.agent().completed_episodes(), 1,);
    assert!(result.epsilon_end < result.epsilon_start);
    assert!(result.total_reward <= 0.0);
    assert!(engine.is_finished());
}

#[test]
fn consecutive_episodes_preserve_learning() {
    let mut engine = make_test_engine();
    let mut controller = QLearningController::new(QLearningConfig::default(), 10, 60);
    let first = run_episode(&mut engine, &mut controller, 1, 42);
    let second = run_episode(&mut engine, &mut controller, 2, 43);
    assert!(second.q_table_size >= first.q_table_size);
    assert!(second.epsilon_end < first.epsilon_end);
    assert_eq!(controller.agent().completed_episodes(), 2,);
    assert_eq!(
        controller.agent().learning_steps(),
        first.steps + second.steps,
    );
}

#[test]
fn evaluation_episode_preserves_learning() {
    let mut engine = make_test_engine();
    let mut controller = QLearningController::new(QLearningConfig::default(), 10, 60);
    run_episode(&mut engine, &mut controller, 1, 42);
    let table_size = controller.agent().q_table().len();
    let epsilon = controller.agent().epsilon();
    let learning_steps = controller.agent().learning_steps();
    let episodes = controller.agent().completed_episodes();
    controller.set_mode(AgentMode::Evaluation);
    let result = run_episode(&mut engine, &mut controller, 2, 100);

    assert!(result.steps > 0);
    assert_eq!(result.learning_updates, 0);
    assert_eq!(result.q_table_size, table_size);
    assert_eq!(result.epsilon_start, 0.0);
    assert_eq!(result.epsilon_end, 0.0);
    assert_eq!(controller.agent().epsilon(), epsilon,);
    assert_eq!(controller.agent().learning_steps(), learning_steps,);
    assert_eq!(controller.agent().completed_episodes(), episodes,);
}

#[test]
fn training_runner_completes_experiment() {
    let mut engine = make_test_engine();
    let mut controller = QLearningController::new(QLearningConfig::default(), 10, 60);
    let runner = TrainingRunner::new(TrainingConfig {
        episodes: 5,
        evaluation_interval: 2,
        evaluation_episodes: 3,
        log_interval: 1,
        ..Default::default()
    });
    let result = runner.run(&mut engine, &mut controller);

    assert_eq!(result.training.len(), 5);
    assert_eq!(result.evaluations.len(), 4);
    let checkpoints: Vec<u64> = result
        .evaluations
        .iter()
        .map(|evaluation| evaluation.after_episode)
        .collect();
    assert_eq!(checkpoints, vec![0, 2, 4, 5]);
    assert_eq!(controller.agent().completed_episodes(), 5,);
    assert_eq!(
        controller.agent().learning_steps(),
        result.total_learning_updates(),
    );
    assert_eq!(controller.mode(), AgentMode::Training,);
    assert!(!controller.agent().q_table().is_empty());
    assert!(result.best_evaluation().is_some());
    assert!(result.final_evaluation().is_some());
}
