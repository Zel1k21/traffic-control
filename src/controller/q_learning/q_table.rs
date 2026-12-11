use serde::{Deserialize, Serialize};

use crate::domain::traffic_light::Action;
use std::collections::HashMap;

use super::action::{ACTION_COUNT, action_to_index, available_actions};

use super::state::QState;

// Stores Q-values for each state and action
#[derive(Debug, Clone, Default)]
pub struct QTable {
    values: HashMap<QState, [f64; ACTION_COUNT]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QTableEntry {
    pub state: QState,
    pub values: [f64; ACTION_COUNT],
}

impl QTable {
    // Creates an empty Q-table
    pub fn new() -> Self {
        Self::default()
    }

    // Returns the number of stored states
    pub fn len(&self) -> usize {
        self.values.len()
    }

    // Checks whether the table has any states
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    // Checks whether values exist for a state
    pub fn contains_state(&self, state: &QState) -> bool {
        self.values.contains_key(state)
    }

    // Removes all stored states and values
    pub fn clear(&mut self) {
        self.values.clear();
    }

    // Returns the action values for a state, or zeros if it is absent
    pub fn get_values(&self, state: &QState) -> [f64; ACTION_COUNT] {
        self.values
            .get(state)
            .copied()
            .unwrap_or([0.0; ACTION_COUNT])
    }

    // Returns the Q-value for a state and action
    pub fn get(&self, state: &QState, action: Action) -> f64 {
        let index = action_to_index(action);
        self.get_values(state)[index]
    }

    // Stores a finite Q-value for a state and action
    pub fn set(&mut self, state: &QState, action: Action, value: f64) {
        assert!(value.is_finite(), "Q-value must be finite");
        let index = action_to_index(action);
        let values = self
            .values
            .entry(state.clone())
            .or_insert([0.0; ACTION_COUNT]);
        values[index] = value
    }

    // Returns the highest Q-value among available actions
    pub fn max_q_value(&self, state: &QState) -> f64 {
        available_actions(state)
            .iter()
            .map(|&action| self.get(state, action))
            .reduce(f64::max)
            .expect("State must have an available action")
    }

    // Returns all available actions tied for the highest Q-value
    pub fn best_actions(&self, state: &QState) -> Vec<Action> {
        let max_value = self.max_q_value(state);
        available_actions(state)
            .iter()
            .copied()
            .filter(|&action| self.get(state, action) == max_value)
            .collect()
    }

    // Updates a Q-value using the reward and next state's best value
    pub fn update(
        &mut self,
        state: &QState,
        action: Action,
        reward: f64,
        next_state: &QState,
        alpha: f64,
        gamma: f64,
        terminal: bool,
    ) -> f64 {
        assert!(
            (0.0..=1.0).contains(&alpha),
            "Learning rate must be between 0 and 1"
        );
        assert!(
            (0.0..=1.0).contains(&gamma),
            "Discount factor must be between 0 and 1"
        );
        assert!(reward.is_finite(), "Reward must be finite");
        assert!(
            available_actions(state)
                .iter()
                .any(|&available| { action_to_index(available) == action_to_index(action) }),
            "Cannot learn from an unavailable action"
        );

        let current_q = self.get(state, action);
        let next_max_q = if terminal {
            0.0
        } else {
            self.max_q_value(next_state)
        };
        let target = reward + gamma * next_max_q;
        let td_error = target - current_q;
        let new_q = current_q + alpha * td_error;
        self.set(state, action, new_q);
        new_q
    }

    pub fn to_entries(&self) -> Vec<QTableEntry> {
        self.values
            .iter()
            .map(|(state, values)| QTableEntry {
                state: state.clone(),
                values: *values,
            })
            .collect()
    }

    pub fn from_entries(entries: Vec<QTableEntry>) -> Result<Self, String> {
        let mut table = Self::new();
        for entry in entries {
            if !entry.values.iter().all(|v| v.is_finite()) {
                return Err("Q-table contains non-finite values".into());
            }
            if table.values.contains_key(&entry.state) {
                return Err("Q-table contains duplicate states".into());
            }
            table.values.insert(entry.state, entry.values);
        }
        Ok(table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::q_learning::state::{PhaseTimeLevel, QueueLevel};
    use crate::domain::phase::Phase;
    const EPSILON: f64 = 1e-9;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < EPSILON,
            "Expected {}, got {}",
            expected,
            actual
        );
    }

    fn make_state(phase_time: PhaseTimeLevel) -> QState {
        QState {
            queues: vec![QueueLevel::Low, QueueLevel::High],
            phase: Phase::NorthSouthGreen,
            phase_time,
        }
    }

    fn make_next_state() -> QState {
        QState {
            queues: vec![QueueLevel::High, QueueLevel::Medium],
            phase: Phase::EastWestGreen,
            phase_time: PhaseTimeLevel::SwitchAllowed,
        }
    }

    #[test]
    fn new_table_is_empty() {
        let table = QTable::new();
        assert!(table.is_empty());
        assert_eq!(table.len(), 0);
    }

    #[test]
    fn unknown_state_returns_zero() {
        let table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);

        assert_eq!(table.get_values(&state), [0.0, 0.0]);
        assert_eq!(table.get(&state, Action::Hold), 0.0);
        assert_eq!(table.get(&state, Action::Switch), 0.0);
        assert!(!table.contains_state(&state));
        assert!(table.is_empty());
    }

    #[test]
    fn set_creates_new_state() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.set(&state, Action::Hold, -10.0);

        assert!(table.contains_state(&state));
        assert_eq!(table.len(), 1);
        assert_eq!(table.get_values(&state), [-10.0, 0.0]);
    }

    #[test]
    fn set_preserves_other_action() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.set(&state, Action::Hold, -10.0);
        table.set(&state, Action::Switch, -5.0);
        table.set(&state, Action::Hold, -12.0);

        assert_eq!(table.get_values(&state), [-12.0, -5.0]);
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn different_states_are_independent() {
        let mut table = QTable::new();
        let first = make_state(PhaseTimeLevel::SwitchAllowed);
        let second = make_next_state();
        table.set(&first, Action::Hold, -10.0);
        table.set(&second, Action::Hold, -20.0);

        assert_eq!(table.get(&first, Action::Hold), -10.0);
        assert_eq!(table.get(&second, Action::Hold), -20.0);
        assert_eq!(table.len(), 2);
    }

    #[test]
    fn clear_removes_all_states() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.set(&state, Action::Hold, -10.0);
        table.clear();

        assert!(table.is_empty());
        assert!(!table.contains_state(&state));
    }

    #[test]
    fn max_q_value_handles_negative_values() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.set(&state, Action::Hold, -10.0);
        table.set(&state, Action::Switch, -5.0);

        assert_eq!(table.max_q_value(&state), -5.0);
    }

    #[test]
    fn best_action_is_selected() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.set(&state, Action::Hold, -10.0);
        table.set(&state, Action::Switch, -5.0);
        let actions = table.best_actions(&state);

        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Switch));
    }

    #[test]
    fn equal_values_return_both_actions() {
        let table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let actions = table.best_actions(&state);

        assert_eq!(actions.len(), 2);
        assert!(matches!(actions[0], Action::Hold));
        assert!(matches!(actions[1], Action::Switch));
    }

    #[test]
    fn unavailable_switch_is_ignored() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::BeforeMin);
        table.set(&state, Action::Hold, -15.0);
        table.set(&state, Action::Switch, -3.0);
        assert_eq!(table.max_q_value(&state), -15.0);
        let actions = table.best_actions(&state);

        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Hold));
    }

    #[test]
    fn switch_is_selected_at_maximum_green() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::MaxReached);
        table.set(&state, Action::Hold, -1.0);
        table.set(&state, Action::Switch, -20.0);
        assert_eq!(table.max_q_value(&state), -20.0);
        let actions = table.best_actions(&state);

        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Switch));
    }

    #[test]
    fn q_learning_update_is_correct() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let next_state = make_next_state();
        table.set(&state, Action::Switch, -10.0);
        table.set(&next_state, Action::Hold, -8.0);
        table.set(&next_state, Action::Switch, -12.0);
        let updated = table.update(&state, Action::Switch, -5.0, &next_state, 0.1, 0.95, false);

        assert_close(updated, -10.26);
        assert_close(table.get(&state, Action::Switch), -10.26);
    }

    #[test]
    fn terminal_update_ignores_future_reward() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let next_state = make_next_state();
        table.set(&state, Action::Hold, -10.0);
        table.set(&next_state, Action::Hold, -100.0);
        table.set(&next_state, Action::Switch, -100.0);
        let updated = table.update(&state, Action::Hold, -5.0, &next_state, 0.1, 0.95, true);

        assert_close(updated, -9.5);
    }

    #[test]
    fn update_respects_next_state_action_mask() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let next_state = make_state(PhaseTimeLevel::BeforeMin);
        table.set(&next_state, Action::Hold, -10.0);
        table.set(&next_state, Action::Switch, -1.0);
        let updated = table.update(&state, Action::Hold, -5.0, &next_state, 1.0, 0.9, false);

        assert_close(updated, -14.0);
    }

    #[test]
    fn zero_learning_rate_preserves_value() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let next_state = make_next_state();
        table.set(&state, Action::Hold, -10.0);
        let updated = table.update(&state, Action::Hold, -20.0, &next_state, 0.0, 0.95, false);

        assert_close(updated, -10.0);
    }

    #[test]
    fn unit_learning_rate_uses_target() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let next_state = make_next_state();
        table.set(&state, Action::Hold, -10.0);
        let updated = table.update(&state, Action::Hold, -5.0, &next_state, 1.0, 0.95, false);

        assert_close(updated, -5.0);
    }

    #[test]
    fn zero_discount_ignores_future_reward() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        let next_state = make_next_state();
        table.set(&next_state, Action::Hold, -100.0);
        table.set(&next_state, Action::Switch, -100.0);
        let updated = table.update(&state, Action::Hold, -10.0, &next_state, 0.5, 0.0, false);

        assert_close(updated, -5.0);
    }

    #[test]
    #[should_panic(expected = "Learning rate")]
    fn invalid_learning_rate() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.update(&state, Action::Hold, -5.0, &state, 1.5, 0.95, false);
    }

    #[test]
    #[should_panic(expected = "Discount factor")]
    fn invalid_discount_factor() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.update(&state, Action::Hold, -5.0, &state, 0.1, -0.5, false);
    }

    #[test]
    #[should_panic(expected = "Q-value must be finite")]
    fn invalid_q_value() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.set(&state, Action::Hold, f64::NAN);
    }

    #[test]
    #[should_panic(expected = "Reward must be finite")]
    fn invalid_reward() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::SwitchAllowed);
        table.update(
            &state,
            Action::Hold,
            f64::INFINITY,
            &state,
            0.1,
            0.95,
            false,
        );
    }

    #[test]
    #[should_panic(expected = "unavailable action")]
    fn update_rejects_unavailable_action() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::BeforeMin);
        table.update(&state, Action::Switch, -5.0, &state, 0.1, 0.95, false);
    }

    #[test]
    fn q_value_converges_to_expected_value() {
        let mut table = QTable::new();
        let state = make_state(PhaseTimeLevel::BeforeMin);
        let alpha = 0.1;
        let gamma = 0.9;
        let reward = -10.0;
        for _ in 0..2000 {
            table.update(&state, Action::Hold, reward, &state, alpha, gamma, false);
        }
        let expected = reward / (1.0 - gamma);
        let actual = table.get(&state, Action::Hold);

        assert!(
            (actual - expected).abs() < 1e-5,
            "Expected {}, got {}",
            expected,
            actual
        );
    }
}
