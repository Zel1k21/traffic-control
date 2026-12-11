use serde::{Deserialize, Serialize};

use crate::domain::intersection::IntersectionState;
use crate::domain::phase::Phase;

// Discrete queue size used in the Q-learning state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QueueLevel {
    Empty,
    Low,
    Medium,
    High,
}

impl QueueLevel {
    // Groups a vehicle count into a queue level
    pub fn from_queue(queue: u64) -> Self {
        match queue {
            0 => Self::Empty,
            1..=3 => Self::Low,
            4..=8 => Self::Medium,
            _ => Self::High,
        }
    }
}

// Green-phase timing category or elapsed transition time
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PhaseTimeLevel {
    BeforeMin,
    SwitchAllowed,
    MaxReached,
    Transition(u32),
}

// Discrete intersection state used by the Q-learning controller
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct QState {
    pub queues: Vec<QueueLevel>,
    pub phase: Phase,
    pub phase_time: PhaseTimeLevel,
}

// Converts intersection states into discrete Q-learning states
#[derive(Debug, Clone)]
pub struct StateEncoder {
    min_green: u32,
    max_green: u32,
}

impl StateEncoder {
    // Creates an encoder with the given green-phase duration limits
    pub fn new(min_green: u32, max_green: u32) -> Self {
        assert!(min_green > 0, "Minimum green duration must be positive");
        assert!(
            max_green >= min_green,
            "Maximum green duration must not be less than minimum"
        );
        Self {
            min_green,
            max_green,
        }
    }

    pub fn min_green(&self) -> u32 {
        self.min_green
    }

    pub fn max_green(&self) -> u32 {
        self.max_green
    }

    // Encodes lane queues, the current phase, and its elapsed time
    pub fn encode(&self, state: &IntersectionState) -> QState {
        let queues = state
            .lanes
            .iter()
            .map(|lane| QueueLevel::from_queue(lane.queue))
            .collect();
        QState {
            queues,
            phase: state.phase,
            phase_time: self.encode_phase_time(state.phase, state.phase_elapsed),
        }
    }

    // Classifies elapsed time for a green or transition phase
    fn encode_phase_time(&self, phase: Phase, elapsed: u32) -> PhaseTimeLevel {
        match phase {
            Phase::NorthSouthGreen | Phase::EastWestGreen => {
                if elapsed < self.min_green {
                    PhaseTimeLevel::BeforeMin
                } else if elapsed >= self.max_green {
                    PhaseTimeLevel::MaxReached
                } else {
                    PhaseTimeLevel::SwitchAllowed
                }
            }
            _ => PhaseTimeLevel::Transition(elapsed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_level_boundaries() {
        assert_eq!(QueueLevel::from_queue(0), QueueLevel::Empty);
        assert_eq!(QueueLevel::from_queue(1), QueueLevel::Low);
        assert_eq!(QueueLevel::from_queue(3), QueueLevel::Low);
        assert_eq!(QueueLevel::from_queue(4), QueueLevel::Medium);
        assert_eq!(QueueLevel::from_queue(8), QueueLevel::Medium);
        assert_eq!(QueueLevel::from_queue(9), QueueLevel::High);
        assert_eq!(QueueLevel::from_queue(100), QueueLevel::High);
    }

    #[test]
    fn green_phase_time_boundaries() {
        let encoder = StateEncoder::new(10, 60);
        let phase = Phase::NorthSouthGreen;
        assert_eq!(
            encoder.encode_phase_time(phase, 0),
            PhaseTimeLevel::BeforeMin
        );
        assert_eq!(
            encoder.encode_phase_time(phase, 9),
            PhaseTimeLevel::BeforeMin
        );
        assert_eq!(
            encoder.encode_phase_time(phase, 10),
            PhaseTimeLevel::SwitchAllowed
        );
        assert_eq!(
            encoder.encode_phase_time(phase, 59),
            PhaseTimeLevel::SwitchAllowed
        );
        assert_eq!(
            encoder.encode_phase_time(phase, 60),
            PhaseTimeLevel::MaxReached
        );
    }

    #[test]
    fn east_west_green_phase() {
        let encoder = StateEncoder::new(10, 60);
        assert_eq!(
            encoder.encode_phase_time(Phase::EastWestGreen, 15,),
            PhaseTimeLevel::SwitchAllowed
        );
    }

    #[test]
    fn transition_phase_time() {
        let encoder = StateEncoder::new(10, 60);
        assert_eq!(
            encoder.encode_phase_time(Phase::NorthSouthYellow, 2,),
            PhaseTimeLevel::Transition(2)
        );
        assert_eq!(
            encoder.encode_phase_time(Phase::AllRedToEastWest, 0,),
            PhaseTimeLevel::Transition(0)
        );
    }

    #[test]
    fn custom_green_duration() {
        let encoder = StateEncoder::new(5, 30);
        assert_eq!(
            encoder.encode_phase_time(Phase::NorthSouthGreen, 5,),
            PhaseTimeLevel::SwitchAllowed
        );
        assert_eq!(
            encoder.encode_phase_time(Phase::NorthSouthGreen, 30,),
            PhaseTimeLevel::MaxReached
        );
    }

    #[test]
    #[should_panic]
    fn invalid_green_duration() {
        StateEncoder::new(60, 10);
    }

    #[test]
    #[should_panic]
    fn zero_minimum_green_duration() {
        StateEncoder::new(0, 60);
    }

    #[test]
    fn equivalent_states_have_same_key() {
        use std::collections::HashMap;
        let first = QState {
            queues: vec![QueueLevel::from_queue(12), QueueLevel::from_queue(7)],
            phase: Phase::NorthSouthGreen,
            phase_time: PhaseTimeLevel::SwitchAllowed,
        };
        let second = QState {
            queues: vec![QueueLevel::from_queue(15), QueueLevel::from_queue(5)],
            phase: Phase::NorthSouthGreen,
            phase_time: PhaseTimeLevel::SwitchAllowed,
        };
        let mut table = HashMap::new();
        table.insert(first, 10.0);
        assert_eq!(table.get(&second), Some(&10.0));
    }
}
