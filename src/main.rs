use std::env;
use std::error::Error;
use std::fs;

use traffic_control::{
    controller::{
        adaptive::{AdaptiveConfig, AdaptiveController},
        fixed_time::{FixedTimeConfig, FixedTimeController},
        q_learning::{agent::AgentMode, config::QLearningConfig, controller::QLearningController},
    },
    domain::intersection::IntersectionConfig,
    experiment::{
        comparison::q_learning_spec,
        config::{ControllerSpec, ExperimentConfig},
        export::{export_results, export_summaries},
        runner::ExperimentRunner,
        scenario::Scenario,
        statistics::summarize,
    },
    simulation::{
        config::SimulationConfig,
        engine::SimulationEngine,
        training::{config::TrainingConfig, episode::run_episode, runner::TrainingRunner},
    },
};

const MIN_GREEN: u32 = 10;
const MAX_GREEN: u32 = 60;
const SIMULATION_DURATION: u64 = 3600;
const SIMULATION_SEED: u64 = 42;
const TRAINING_EPISODES: u64 = 1000;
const RESUME_EPISODES: u64 = 500;
const EVALUATION_INTERVAL: u64 = 50;
const EVALUATION_EPISODES: u64 = 10;
const COMPARISON_REPETITIONS: u64 = 30;
const MODEL_PATH: &str = "models/q_learning.json";

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("help");
    match mode {
        "train" => train_model()?,
        "evaluate" => evaluate_model()?,
        "resume" => resume_training()?,
        "compare" => compare_controllers()?,
        "help" | "--help" | "-h" => print_usage(),
        _ => {
            eprintln!("Unknown command: {}", mode);
            print_usage();
        }
    }
    Ok(())
}

fn create_engine() -> SimulationEngine {
    let intersection_config = IntersectionConfig::four_way();
    let mut simulation_config =
        SimulationConfig::rush_hour(intersection_config, SIMULATION_SEED, SIMULATION_DURATION);
    simulation_config.history_interval = Some(10);
    let controller = FixedTimeController::new(FixedTimeConfig {
        north_south_green: 30,
        east_west_green: 30,
    });
    SimulationEngine::new(simulation_config, Box::new(controller))
}

fn train_model() -> Result<(), Box<dyn Error>> {
    println!("Starting Q-learning training");
    let mut engine = create_engine();
    let mut controller = QLearningController::new(QLearningConfig::default(), MIN_GREEN, MAX_GREEN);

    let training_config = TrainingConfig {
        episodes: TRAINING_EPISODES,
        training_seed: 42,
        evaluation_seed: 100_000,
        evaluation_interval: EVALUATION_INTERVAL,
        evaluation_episodes: EVALUATION_EPISODES,
        log_interval: 10,
    };
    let runner = TrainingRunner::new(training_config);
    let result = runner.run(&mut engine, &mut controller);
    result.export_csv("output/training")?;
    fs::create_dir_all("models")?;
    controller.save_model(MODEL_PATH)?;
    println!("\nTraining completed");
    print_model_info(&controller);
    if let Some(evaluation) = result.final_evaluation() {
        println!("\nFinal evaluation:");
        println!("{:#?}", evaluation);
    }
    if let Some(evaluation) = result.best_evaluation() {
        println!("\nBest evaluation:");
        println!("{:#?}", evaluation);
    }
    println!("\nModel saved to: {}", MODEL_PATH);
    println!("Results saved to: output/training");
    Ok(())
}

fn evaluate_model() -> Result<(), Box<dyn Error>> {
    println!("Loading trained model");
    let mut controller = QLearningController::load_model(MODEL_PATH)?;
    controller.validate_compatibility(MIN_GREEN, MAX_GREEN, 4)?;
    controller.set_mode(AgentMode::Evaluation);
    let mut engine = create_engine();
    let evaluation_seed = 5000;
    controller
        .agent_mut()
        .reseed(evaluation_seed ^ 0x9E3779B97F4A7C15);
    let result = run_episode(&mut engine, &mut controller, 1, evaluation_seed);
    println!("\nEvaluation completed");
    println!("{:#?}", result);
    println!("\nSimulation statistics:");
    println!("{:#?}", engine.stats());
    Ok(())
}

fn resume_training() -> Result<(), Box<dyn Error>> {
    println!("Resuming Q-learning training");
    let mut controller = QLearningController::load_model(MODEL_PATH)?;
    controller.validate_compatibility(MIN_GREEN, MAX_GREEN, 4)?;
    let mut engine = create_engine();
    let completed_episodes = controller.agent().completed_episodes();
    let training_config = TrainingConfig {
        episodes: RESUME_EPISODES,
        training_seed: 42_u64.wrapping_add(completed_episodes),
        evaluation_seed: 100_000,
        evaluation_interval: EVALUATION_INTERVAL,
        evaluation_episodes: EVALUATION_EPISODES,
        log_interval: 10,
    };
    let runner = TrainingRunner::new(training_config);
    let result = runner.run(&mut engine, &mut controller);
    let output_directory = format!("output/resume_{}", completed_episodes);
    result.export_csv(&output_directory)?;
    controller.save_model(MODEL_PATH)?;
    println!("\nAdditional training completed");
    print_model_info(&controller);
    if let Some(evaluation) = result.final_evaluation() {
        println!("\nFinal evaluation:");
        println!("{:#?}", evaluation);
    }
    println!("\nModel updated: {}", MODEL_PATH);
    println!("Results saved to: {}", output_directory,);
    Ok(())
}

fn compare_controllers() -> Result<(), Box<dyn Error>> {
    println!("Starting controller comparison");
    let intersection_config = IntersectionConfig::four_way();
    let scenarios = Scenario::standard_scenarios(intersection_config, SIMULATION_DURATION);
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
        ControllerSpec::new("Adaptive", |_| {
            Box::new(AdaptiveController::new(AdaptiveConfig::default()))
        }),
        q_learning_spec(MODEL_PATH, MIN_GREEN, MAX_GREEN, 4)?,
    ];

    let config = ExperimentConfig::new(
        scenarios,
        controllers,
        (1..=COMPARISON_REPETITIONS).collect(),
    );
    println!("Controllers: {}", config.controllers.len());
    println!("Scenarios: {}", config.scenarios.len());
    println!("Repetitions: {}", COMPARISON_REPETITIONS);
    println!("Total simulations: {}", config.total_runs());
    let runner = ExperimentRunner::new(config);
    let results = runner.run();
    let summaries = summarize(&results);
    fs::create_dir_all("output/comparison")?;
    export_results("output/comparison/results.csv", &results)?;
    export_summaries("output/comparison/summaries.csv", &summaries)?;
    println!("\nComparison completed");
    println!("Results saved to: output/comparison");
    Ok(())
}

fn print_model_info(controller: &QLearningController) {
    let agent = controller.agent();
    println!("Completed episodes: {}", agent.completed_episodes(),);
    println!("Learning steps: {}", agent.learning_steps(),);
    println!("Q-table size: {}", agent.q_table().len(),);
    println!("Epsilon: {:.4}", agent.epsilon(),);
    println!("Agent mode: {:?}", agent.mode(),);
}

fn print_usage() {
    println!("Intelligent Traffic Control System");
    println!("\nAvailable commands:");
    println!("  train     - Train a new Q-learning model");
    println!("  evaluate  - Evaluate a trained model");
    println!("  resume    - Continue model training");
    println!("  compare   - Compare traffic controllers");
    println!("  help      - Display available commands");
    println!("\nUsage:");
    println!("  cargo run --release -- <command>");
}
