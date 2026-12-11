use super::action::available_actions;
use super::config::QLearningConfig;
use super::q_table::QTable;
use super::state::QState;
use crate::domain::traffic_light::Action;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentMode {
    Training,
    Evaluation,
}

#[derive(Debug, Clone)]
pub struct QLearningAgent {
    config: QLearningConfig,
    q_table: QTable,
    epsilon: f64,
    mode: AgentMode,
    rng: StdRng,
    completed_episodes: u64,
    learning_steps: u64,
}

impl QLearningAgent {
    // Creates an agent with an empty Q-table and a seeded random generator
    pub fn new(config: QLearningConfig) -> Self {
        config.validate();
        let epsilon = config.epsilon_start;
        let rng = StdRng::seed_from_u64(config.seed);

        Self {
            config,
            q_table: QTable::new(),
            epsilon,
            mode: AgentMode::Training,
            rng,
            completed_episodes: 0,
            learning_steps: 0,
        }
    }

    // Chooses an available action using epsilon-greedy selection during training
    pub fn select_action(&mut self, state: &QState) -> Action {
        let actions = available_actions(state);
        if actions.len() == 1 {
            return actions[0];
        }
        let explore = self.mode == AgentMode::Training && self.rng.random::<f64>() < self.epsilon;
        if explore {
            let index = self.rng.random_range(0..actions.len());
            actions[index]
        } else {
            let best_actions = self.q_table.best_actions(state);
            let index = self.rng.random_range(0..best_actions.len());
            best_actions[index]
        }
    }

    // Updates the Q-table in training mode and returns the new Q-value
    pub fn learn(
        &mut self,
        state: &QState,
        action: Action,
        reward: f64,
        next_state: &QState,
        terminal: bool,
    ) -> Option<f64> {
        if self.mode != AgentMode::Training {
            return None;
        }
        let updated_q = self.q_table.update(
            state,
            action,
            reward,
            next_state,
            self.config.alpha,
            self.config.gamma,
            terminal,
        );
        self.learning_steps += 1;
        Some(updated_q)
    }

    // Counts a completed training episode and reduces exploration
    pub fn finish_episode(&mut self) {
        if self.mode != AgentMode::Training {
            return;
        }
        self.completed_episodes += 1;
        self.epsilon = (self.epsilon * self.config.epsilon_decay).max(self.config.epsilon_min);
    }

    // Sets the agent's training or evaluation mode
    pub fn set_mode(&mut self, mode: AgentMode) {
        self.mode = mode;
    }

    // Returns the current agent mode
    pub fn mode(&self) -> AgentMode {
        self.mode
    }

    // Returns the stored exploration rate
    pub fn epsilon(&self) -> f64 {
        self.epsilon
    }

    // Returns the exploration rate, or zero in evaluation mode
    pub fn effective_epsilon(&self) -> f64 {
        match self.mode {
            AgentMode::Training => self.epsilon,
            AgentMode::Evaluation => 0.0,
        }
    }

    // Returns the number of completed training episodes
    pub fn completed_episodes(&self) -> u64 {
        self.completed_episodes
    }

    // Returns the number of Q-table updates
    pub fn learning_steps(&self) -> u64 {
        self.learning_steps
    }

    // Returns the agent configuration.
    pub fn config(&self) -> &QLearningConfig {
        &self.config
    }

    // Returns a shared reference to the Q-table
    pub fn q_table(&self) -> &QTable {
        &self.q_table
    }

    // Returns a mutable reference to the Q-table
    pub fn q_table_mut(&mut self) -> &mut QTable {
        &mut self.q_table
    }

    // Restarts the random generator with the given seed
    pub fn reseed(&mut self, seed: u64) {
        self.rng = StdRng::seed_from_u64(seed);
    }

    // Clears learned values and restores the initial training state
    pub fn reset_learning(&mut self) {
        self.q_table.clear();
        self.epsilon = self.config.epsilon_start;
        self.completed_episodes = 0;
        self.learning_steps = 0;
        self.mode = AgentMode::Training;
        self.reseed(self.config.seed);
    }

    pub fn restore(
        config: QLearningConfig,
        q_table: QTable,
        epsilon: f64,
        completed_episodes: u64,
        learning_steps: u64,
    ) -> Self {
        config.validate();
        assert!(
            (config.epsilon_min..=config.epsilon_start).contains(&epsilon),
            "Invalid restored epsilon"
        );
        let mut agent = Self::new(config);
        agent.q_table = q_table;
        agent.epsilon = epsilon;
        agent.completed_episodes = completed_episodes;
        agent.learning_steps = learning_steps;
        agent.mode = AgentMode::Evaluation;
        agent
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::q_learning::action::action_to_index;
    use crate::controller::q_learning::state::{PhaseTimeLevel, QueueLevel};
    use crate::domain::phase::Phase;

    fn make_state(phase_time: PhaseTimeLevel) -> QState {
        QState {
            queues: vec![QueueLevel::Low, QueueLevel::High],
            phase: Phase::NorthSouthGreen,
            phase_time,
        }
    }

    #[test]
    fn agent_initialization() {
        let agent = QLearningAgent::new(QLearningConfig::default());

        assert_eq!(agent.mode(), AgentMode::Training);
        assert_eq!(agent.epsilon(), 1.0);
        assert_eq!(agent.completed_episodes(), 0);
        assert_eq!(agent.learning_steps(), 0);
        assert!(agent.q_table().is_empty());
    }

    #[test]
    fn only_available_action_is_selected() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        let state = make_state(PhaseTimeLevel::BeforeMin);
        for _ in 0..100 {
            assert!(matches!(agent.select_action(&state), Action::Hold));
        }
    }

    #[test]
    fn maximum_green_forces_switch() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        let state = make_state(PhaseTimeLevel::MaxReached);
        assert!(matches!(agent.select_action(&state), Action::Switch));
    }

    #[test]
    fn greedy_selection_uses_best_action() {
        let config = QLearningConfig {
            epsilon_start: 0.0,
            epsilon_min: 0.0,
            ..Default::default()
        };

        let mut agent = QLearningAgent::new(config);
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        agent.q_table_mut().set(&state, Action::Hold, -20.0);
        agent.q_table_mut().set(&state, Action::Switch, -5.0);
        for _ in 0..100 {
            assert!(matches!(agent.select_action(&state), Action::Switch));
        }
    }

    #[test]
    fn exploration_selects_both_actions() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let mut hold_count = 0;
        let mut switch_count = 0;
        for _ in 0..1000 {
            match agent.select_action(&state) {
                Action::Hold => hold_count += 1,
                Action::Switch => switch_count += 1,
            }
        }
        assert!(hold_count > 0);
        assert!(switch_count > 0);
    }

    #[test]
    fn greedy_ties_allow_both_actions() {
        let config = QLearningConfig {
            epsilon_start: 0.0,
            epsilon_min: 0.0,
            ..Default::default()
        };
        let mut agent = QLearningAgent::new(config);
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let mut counts = [0; 2];
        for _ in 0..1000 {
            let action = agent.select_action(&state);
            counts[action_to_index(action)] += 1;
        }
        assert!(counts[0] > 0);
        assert!(counts[1] > 0);
    }

    #[test]
    fn same_seed_produces_same_actions() {
        let config = QLearningConfig::default();
        let mut first = QLearningAgent::new(config.clone());
        let mut second = QLearningAgent::new(config);
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        for _ in 0..100 {
            let first_action = first.select_action(&state);
            let second_action = second.select_action(&state);
            assert_eq!(
                action_to_index(first_action),
                action_to_index(second_action)
            );
        }
    }

    #[test]
    fn learning_updates_q_table() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let updated = agent
            .learn(&state, Action::Hold, -10.0, &state, false)
            .unwrap();

        assert!((updated - (-1.0)).abs() < 1e-9);
        assert_eq!(agent.learning_steps(), 1);
        assert_eq!(agent.q_table().len(), 1);
    }

    #[test]
    fn epsilon_decreases_after_episode() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        agent.finish_episode();
        assert!((agent.epsilon() - 0.995).abs() < 1e-9);
        assert_eq!(agent.completed_episodes(), 1);
    }

    #[test]
    fn epsilon_does_not_fall_below_minimum() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        for _ in 0..10000 {
            agent.finish_episode();
        }
        assert_eq!(agent.epsilon(), 0.05);
    }

    #[test]
    fn evaluation_disables_exploration() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        agent.q_table_mut().set(&state, Action::Hold, -10.0);
        agent.q_table_mut().set(&state, Action::Switch, -5.0);
        agent.set_mode(AgentMode::Evaluation);
        for _ in 0..100 {
            assert!(matches!(agent.select_action(&state), Action::Switch));
        }
        assert_eq!(agent.effective_epsilon(), 0.0);
        assert_eq!(agent.epsilon(), 1.0);
    }

    #[test]
    fn evaluation_does_not_update_q_table() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        agent.set_mode(AgentMode::Evaluation);
        let result = agent.learn(&state, Action::Hold, -10.0, &state, false);

        assert!(result.is_none());
        assert!(agent.q_table().is_empty());
        assert_eq!(agent.learning_steps(), 0);
    }

    #[test]
    fn evaluation_does_not_decay_epsilon() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        agent.set_mode(AgentMode::Evaluation);
        agent.finish_episode();
        assert_eq!(agent.epsilon(), 1.0);
        assert_eq!(agent.completed_episodes(), 0);
    }

    #[test]
    fn reset_learning_restores_initial_state() {
        let mut agent = QLearningAgent::new(QLearningConfig::default());
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        agent.learn(&state, Action::Hold, -10.0, &state, false);
        agent.finish_episode();
        agent.set_mode(AgentMode::Evaluation);
        agent.reset_learning();

        assert!(agent.q_table().is_empty());
        assert_eq!(agent.epsilon(), 1.0);
        assert_eq!(agent.learning_steps(), 0);
        assert_eq!(agent.completed_episodes(), 0);
        assert_eq!(agent.mode(), AgentMode::Training);
    }
}
