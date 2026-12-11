use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::{
    controller::q_learning::{agent::AgentMode, controller::QLearningController},
    simulation::{
        engine::SimulationEngine,
        training::{
            config::TrainingConfig,
            episode::run_episode,
            result::{EvaluationResult, TrainingResult},
        },
    },
};

// Coordinates training episodes and periodic policy evaluations
#[derive(Debug)]
pub struct TrainingRunner {
    config: TrainingConfig,
}

impl TrainingRunner {
    // Validates and stores the training configuration
    pub fn new(config: TrainingConfig) -> Self {
        config.validate();
        Self { config }
    }

    // Trains the controller and records evaluations before and during training
    pub fn run(
        &self,
        engine: &mut SimulationEngine,
        controller: &mut QLearningController,
    ) -> TrainingResult {
        let mut result = TrainingResult::new();
        let mut rng = StdRng::seed_from_u64(self.config.training_seed);
        // Reuse the same evaluation scenarios to compare policy checkpoints
        let evaluation_seeds = self.generate_evaluation_seeds();
        controller.set_mode(AgentMode::Training);
        // Evaluate the current policy before any new training episodes
        let initial_episode = controller.agent().completed_episodes();
        let initial_evaluation =
            self.evaluate(engine, controller, initial_episode, &evaluation_seeds);
        Self::log_evaluation(&initial_evaluation);
        result.evaluations.push(initial_evaluation);

        // Give each training episode its own reproducible traffic seed
        for index in 1..=self.config.episodes {
            let episode = initial_episode + index;
            let seed = rng.random::<u64>();
            let episode_result = run_episode(engine, controller, episode, seed);
            assert!(
                episode_result.steps > 0 && engine.is_finished(),
                "Training episode did not complete"
            );
            if index % self.config.log_interval == 0 || index == self.config.episodes {
                println!(
                    "Episode: {:5} | Reward: {:10.2} | \
                         Epsilon: {:.4} | States: {}",
                    episode,
                    episode_result.average_reward,
                    episode_result.epsilon_end,
                    episode_result.q_table_size,
                );
            }
            result.training.push(episode_result);
            // Evaluate on schedule and always after the final episode
            if index % self.config.evaluation_interval == 0 || index == self.config.episodes {
                let evaluation = self.evaluate(engine, controller, episode, &evaluation_seeds);
                Self::log_evaluation(&evaluation);
                result.evaluations.push(evaluation);
            }
        }
        result
    }

    // Generates a fixed set of seeds for comparable evaluations
    fn generate_evaluation_seeds(&self) -> Vec<u64> {
        let mut rng = StdRng::seed_from_u64(self.config.evaluation_seed);
        (0..self.config.evaluation_episodes)
            .map(|_| rng.random::<u64>())
            .collect()
    }

    // Measures the current policy across the supplied evaluation scenarios
    fn evaluate(
        &self,
        engine: &mut SimulationEngine,
        controller: &mut QLearningController,
        after_episode: u64,
        seeds: &[u64],
    ) -> EvaluationResult {
        assert!(!seeds.is_empty());
        // Evaluate a copy so training mode and learned values stay unchanged
        let mut evaluation_controller = controller.clone();
        evaluation_controller.set_mode(AgentMode::Evaluation);
        let mut total_rewards = Vec::new();
        let mut step_rewards = Vec::new();
        for (index, &seed) in seeds.iter().enumerate() {
            // Separate action tie-breaking randomness from the traffic seed
            evaluation_controller
                .agent_mut()
                .reseed(seed ^ 0x9E3779B97F4A7C15);
            let result = run_episode(engine, &mut evaluation_controller, index as u64 + 1, seed);
            assert!(
                result.steps > 0 && engine.is_finished(),
                "Evaluation episode did not complete"
            );
            total_rewards.push(result.total_reward);
            step_rewards.push(result.average_reward);
        }
        // Summarize total and per-step rewards over all evaluation episodes
        let mean_total_reward = Self::mean(&total_rewards);
        let mean_step_reward = Self::mean(&step_rewards);
        let std_step_reward = Self::std_dev(&step_rewards, mean_step_reward);
        EvaluationResult {
            after_episode,
            episodes: seeds.len() as u64,
            mean_total_reward,
            mean_step_reward,
            std_step_reward,
            min_step_reward: step_rewards.iter().copied().reduce(f64::min).unwrap(),
            max_step_reward: step_rewards.iter().copied().reduce(f64::max).unwrap(),
            q_table_size: controller.agent().q_table().len(),
        }
    }

    // Calculates the arithmetic mean of a nonempty slice
    fn mean(values: &[f64]) -> f64 {
        assert!(!values.is_empty());
        values.iter().sum::<f64>() / values.len() as f64
    }

    // Calculates population standard deviation for a nonempty slice
    fn std_dev(values: &[f64], mean: f64) -> f64 {
        assert!(!values.is_empty());
        let variance = values
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / values.len() as f64;
        variance.sqrt()
    }

    // Prints a short summary of an evaluation checkpoint
    fn log_evaluation(result: &EvaluationResult) {
        println!(
            "[Evaluation] Episode: {:5} | \
                 Mean reward: {:10.2} | \
                 Std: {:8.2} | States: {}",
            result.after_episode,
            result.mean_step_reward,
            result.std_step_reward,
            result.q_table_size,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_is_calculated_correctly() {
        let values = [-10.0, -20.0, -30.0];
        assert_eq!(TrainingRunner::mean(&values), -20.0,);
    }

    #[test]
    fn standard_deviation_is_correct() {
        let values = [-10.0, -20.0, -30.0];
        let mean = TrainingRunner::mean(&values);
        let std = TrainingRunner::std_dev(&values, mean);

        assert!((std - 8.164965809).abs() < 1e-8);
    }

    #[test]
    fn identical_rewards_have_zero_deviation() {
        let values = [-10.0, -10.0, -10.0];
        assert_eq!(TrainingRunner::std_dev(&values, -10.0), 0.0,);
    }

    #[test]
    fn evaluation_seeds_are_reproducible() {
        let runner = TrainingRunner::new(TrainingConfig::default());
        assert_eq!(
            runner.generate_evaluation_seeds(),
            runner.generate_evaluation_seeds(),
        );
    }

    #[test]
    fn evaluation_seed_count_is_correct() {
        let runner = TrainingRunner::new(TrainingConfig {
            evaluation_episodes: 15,
            ..Default::default()
        });
        assert_eq!(runner.generate_evaluation_seeds().len(), 15,);
    }
}
