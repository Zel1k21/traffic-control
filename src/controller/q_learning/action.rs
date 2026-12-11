use crate::domain::traffic_light::Action;

use super::state::{PhaseTimeLevel, QState};

pub const ACTION_COUNT: usize = 2;

pub const ALL_ACTIONS: [Action; ACTION_COUNT] = [Action::Hold, Action::Switch];

pub fn action_to_index(action: Action) -> usize {
    match action {
        Action::Hold => 0,
        Action::Switch => 1,
    }
}

pub fn index_to_action(index: usize) -> Option<Action> {
    match index {
        0 => Some(Action::Hold),
        1 => Some(Action::Switch),
        _ => None,
    }
}

pub fn available_actions(state: &QState) -> &'static [Action] {
    match state.phase_time {
        PhaseTimeLevel::BeforeMin => &[Action::Hold],
        PhaseTimeLevel::SwitchAllowed => &ALL_ACTIONS,
        PhaseTimeLevel::MaxReached => &[Action::Switch],
        PhaseTimeLevel::Transition(_) => &[Action::Hold],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::q_learning::state::QueueLevel;
    use crate::domain::phase::Phase;
    fn make_state(phase: Phase, phase_time: PhaseTimeLevel) -> QState {
        QState {
            queues: vec![QueueLevel::Low, QueueLevel::Medium],
            phase,
            phase_time,
        }
    }

    #[test]
    fn action_index_conversion() {
        assert_eq!(action_to_index(Action::Hold), 0);
        assert_eq!(action_to_index(Action::Switch), 1);
        assert!(matches!(index_to_action(0), Some(Action::Hold)));
        assert!(matches!(index_to_action(1), Some(Action::Switch)));
        assert!(index_to_action(2).is_none());
    }

    #[test]
    fn actions_before_minimum_green() {
        let state = make_state(Phase::NorthSouthGreen, PhaseTimeLevel::BeforeMin);
        let actions = available_actions(&state);
        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Hold));
    }

    #[test]
    fn actions_when_switch_allowed() {
        let state = make_state(Phase::NorthSouthGreen, PhaseTimeLevel::SwitchAllowed);
        let actions = available_actions(&state);
        assert_eq!(actions.len(), 2);
        assert!(matches!(actions[0], Action::Hold));
        assert!(matches!(actions[1], Action::Switch));
    }

    #[test]
    fn actions_at_maximum_green() {
        let state = make_state(Phase::EastWestGreen, PhaseTimeLevel::MaxReached);
        let actions = available_actions(&state);
        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Switch));
    }

    #[test]
    fn actions_during_transition() {
        let state = make_state(Phase::NorthSouthYellow, PhaseTimeLevel::Transition(1));
        let actions = available_actions(&state);
        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Hold));
    }
}
