use crate::{
    controller::{Controller, q_learning::controller::QLearningController},
    simulation::engine::SimulationEngine,
};

#[derive(Debug, Clone)]
pub struct EpisodeResult {
    pub episode: u64,
    pub seed: u64,
    pub steps: u64,
    pub total_reward: f64,
    pub average_reward: f64,
    pub epsilon_start: f64,
    pub epsilon_end: f64,
    pub q_table_size: usize,
    pub learning_updates: u64,
}

pub fn run_episode(
    engine: &mut SimulationEngine,
    controller: &mut QLearningController,
    episode: u64,
    seed: u64,
) -> EpisodeResult {
    engine.reset_with_seed(seed);
    controller.reset();
    let epsilon_start = controller.agent().effective_epsilon();
    let initial_learning_steps = controller.agent().learning_steps();
    let mut steps = 0;
    let mut total_reward = 0.0;

    while !engine.is_finished() {
        let state = engine.state();
        let action = controller.decide(&state);
        let Some(step) = engine.step_with_action(action) else {
            break;
        };
        let terminal = engine.is_finished();
        let reward = controller.calculate_reward(&step.state_after);
        controller.observe_transition(&step.state_before, step.action, &step.state_after, terminal);
        total_reward += reward;
        steps += 1;
    }
    if steps > 0 && engine.is_finished() {
        controller.finish_episode();
    }
    let average_reward = if steps > 0 {
        total_reward / steps as f64
    } else {
        0.0
    };

    EpisodeResult {
        episode,
        seed,
        steps,
        total_reward,
        average_reward,
        epsilon_start,
        epsilon_end: controller.agent().effective_epsilon(),
        q_table_size: controller.agent().q_table().len(),
        learning_updates: controller.agent().learning_steps() - initial_learning_steps,
    }
}
