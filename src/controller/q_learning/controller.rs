use std::io;
use std::path::Path;

use crate::controller::Controller;
use crate::domain::intersection::IntersectionState;
use crate::domain::traffic_light::Action;

use super::agent::{AgentMode, QLearningAgent};
use super::config::QLearningConfig;
use super::reward::RewardCalculator;
use super::state::StateEncoder;

use super::model::{MODEL_VERSION, QLearningModel};
use super::q_table::QTable;

// Connects state encoding, action selection, and Q-learning updates
#[derive(Debug, Clone)]
pub struct QLearningController {
    encoder: StateEncoder,
    agent: QLearningAgent,
    reward_calculator: RewardCalculator,
}

impl QLearningController {
    // Creates a controller with the given learning and green-phase settings
    pub fn new(config: QLearningConfig, min_green: u32, max_green: u32) -> Self {
        Self {
            encoder: StateEncoder::new(min_green, max_green),
            agent: QLearningAgent::new(config),
            reward_calculator: RewardCalculator::new(),
        }
    }

    // Learns from a transition using the reward calculated from the next state
    pub fn observe_transition(
        &mut self,
        state: &IntersectionState,
        action: Action,
        next_state: &IntersectionState,
        terminal: bool,
    ) -> Option<f64> {
        let encoded_state = self.encoder.encode(state);
        let encoded_next_state = self.encoder.encode(next_state);
        let reward = self.reward_calculator.calculate(next_state);
        self.agent.learn(
            &encoded_state,
            action,
            reward,
            &encoded_next_state,
            terminal,
        )
    }

    // Calculates the reward for an intersection state
    pub fn calculate_reward(&self, state: &IntersectionState) -> f64 {
        self.reward_calculator.calculate(state)
    }

    // Records the end of a training episode and updates exploration
    pub fn finish_episode(&mut self) {
        self.agent.finish_episode();
    }

    // Sets the agent's training or evaluation mode
    pub fn set_mode(&mut self, mode: AgentMode) {
        self.agent.set_mode(mode);
    }

    // Returns the current agent mode
    pub fn mode(&self) -> AgentMode {
        self.agent.mode()
    }

    // Returns a shared reference to the agent
    pub fn agent(&self) -> &QLearningAgent {
        &self.agent
    }

    // Returns a mutable reference to the agent
    pub fn agent_mut(&mut self) -> &mut QLearningAgent {
        &mut self.agent
    }

    // Returns the state encoder
    pub fn encoder(&self) -> &StateEncoder {
        &self.encoder
    }

    // Clears learned values and restores the agent's initial training state
    pub fn reset_learning(&mut self) {
        self.agent.reset_learning();
    }

    pub fn to_model(&self) -> QLearningModel {
        QLearningModel {
            version: MODEL_VERSION,
            config: self.agent.config().clone(),
            min_green: self.encoder.min_green(),
            max_green: self.encoder.max_green(),
            epsilon: self.agent.epsilon(),
            completed_episodes: self.agent.completed_episodes(),
            learning_steps: self.agent.learning_steps(),
            q_table: self.agent.q_table().to_entries(),
        }
    }

    pub fn from_model(model: QLearningModel) -> io::Result<Self> {
        model.validate()?;
        let q_table = QTable::from_entries(model.q_table)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let encoder = StateEncoder::new(model.min_green, model.max_green);
        let agent = QLearningAgent::restore(
            model.config,
            q_table,
            model.epsilon,
            model.completed_episodes,
            model.learning_steps,
        );
        Ok(Self {
            encoder,
            agent,
            reward_calculator: RewardCalculator::new(),
        })
    }

    pub fn save_model(&self, path: impl AsRef<Path>) -> io::Result<()> {
        self.to_model().save(path)
    }

    pub fn load_model(path: impl AsRef<Path>) -> io::Result<Self> {
        let model = QLearningModel::load(path)?;
        Self::from_model(model)
    }

    pub fn validate_compatibility(
        &self,
        min_green: u32,
        max_green: u32,
        lane_count: usize,
    ) -> io::Result<()> {
        if self.encoder.min_green() != min_green || self.encoder.max_green() != max_green {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Model phase durations do not match simulation",
            ));
        }
        let entries = self.agent.q_table().to_entries();
        if entries.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Model Q-table is empty",
            ));
        }
        if entries
            .iter()
            .any(|entry| entry.state.queues.len() != lane_count)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Model lane count does not match intersection",
            ));
        }
        Ok(())
    }
}

impl Controller for QLearningController {
    // Returns the controller name
    fn name(&self) -> &str {
        "Q-learning"
    }

    // Encodes the intersection state and selects an available action
    fn decide(&mut self, state: &IntersectionState) -> Action {
        let encoded_state = self.encoder.encode(state);
        self.agent.select_action(&encoded_state)
    }

    // Preserves learned values when the simulation is reset
    fn reset(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::q_learning::state::{PhaseTimeLevel, QState, QueueLevel};
    use crate::domain::phase::Phase;

    fn make_controller() -> QLearningController {
        QLearningController::new(QLearningConfig::default(), 10, 60)
    }

    fn make_state() -> QState {
        QState {
            queues: vec![QueueLevel::Low, QueueLevel::High],
            phase: Phase::NorthSouthGreen,
            phase_time: PhaseTimeLevel::SwitchAllowed,
        }
    }

    #[test]
    fn controller_initialization() {
        let controller = make_controller();
        assert_eq!(controller.name(), "Q-learning");
        assert_eq!(controller.mode(), AgentMode::Training);
        assert!(controller.agent().q_table().is_empty());
        assert_eq!(controller.agent().epsilon(), 1.0);
    }

    #[test]
    fn controller_supports_mode_switching() {
        let mut controller = make_controller();
        controller.set_mode(AgentMode::Evaluation);

        assert_eq!(controller.mode(), AgentMode::Evaluation);
        assert_eq!(controller.agent().effective_epsilon(), 0.0);

        controller.set_mode(AgentMode::Training);

        assert_eq!(controller.mode(), AgentMode::Training);
    }

    #[test]
    fn finish_episode_updates_epsilon() {
        let mut controller = make_controller();
        controller.finish_episode();

        assert_eq!(controller.agent().completed_episodes(), 1);
        assert!((controller.agent().epsilon() - 0.995).abs() < 1e-9);
    }

    #[test]
    fn reset_preserves_q_table() {
        let mut controller = make_controller();
        let state = make_state();
        controller
            .agent_mut()
            .q_table_mut()
            .set(&state, Action::Hold, -10.0);
        controller.reset();

        assert_eq!(
            controller.agent().q_table().get(&state, Action::Hold),
            -10.0
        );
    }

    #[test]
    fn reset_preserves_training_progress() {
        let mut controller = make_controller();
        controller.finish_episode();
        let epsilon = controller.agent().epsilon();
        controller.reset();

        assert_eq!(controller.agent().completed_episodes(), 1);
        assert_eq!(controller.agent().epsilon(), epsilon);
    }

    #[test]
    fn reset_learning_clears_q_table() {
        let mut controller = make_controller();
        let state = make_state();
        controller
            .agent_mut()
            .q_table_mut()
            .set(&state, Action::Hold, -10.0);
        controller.finish_episode();
        controller.reset_learning();

        assert!(controller.agent().q_table().is_empty());
        assert_eq!(controller.agent().completed_episodes(), 0);
        assert_eq!(controller.agent().epsilon(), 1.0);
    }

    #[test]
    fn implements_controller_trait() {
        let mut controller = make_controller();
        let generic_controller: &mut dyn Controller = &mut controller;
        assert_eq!(generic_controller.name(), "Q-learning");
        generic_controller.reset();
    }

    #[test]
    fn evaluation_does_not_modify_q_values() {
        let mut controller = make_controller();
        let state = make_state();
        controller
            .agent_mut()
            .q_table_mut()
            .set(&state, Action::Hold, -15.0);
        controller.set_mode(AgentMode::Evaluation);
        let result = controller
            .agent_mut()
            .learn(&state, Action::Hold, -100.0, &state, false);

        assert!(result.is_none());
        assert_eq!(
            controller.agent().q_table().get(&state, Action::Hold),
            -15.0,
        );
    }
}
