use crate::domain::{
    direction::Direction, intersection::IntersectionState, phase::Phase, traffic_light::Action,
};

use super::Controller;

// Adaptive controller configuration
#[derive(Debug, Clone, Copy)]
pub struct AdaptiveConfig {
    pub min_green: u32,
    pub max_green: u32,
    pub queue_threshold: u64,
}

impl Default for AdaptiveConfig {
    fn default() -> Self {
        Self {
            min_green: 10,
            max_green: 60,
            queue_threshold: 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuePressure {
    pub north_south: u64,
    pub east_west: u64,
}

// Load of groups of transport directions
impl QueuePressure {
    pub fn from_state(state: &IntersectionState) -> Self {
        let mut pressure = Self {
            north_south: 0,
            east_west: 0,
        };

        for lane in &state.lanes {
            match lane.direction {
                Direction::North | Direction::South => pressure.north_south += lane.queue,
                Direction::East | Direction::West => pressure.east_west += lane.queue,
            }
        }
        pressure
    }

    // Returns active and pending queues
    pub fn active_and_waiting(&self, phase: Phase) -> Option<(u64, u64)> {
        match phase {
            Phase::NorthSouthGreen => Some((self.north_south, self.east_west)),
            Phase::EastWestGreen => Some((self.east_west, self.north_south)),
            _ => None,
        }
    }
}

// Adaptive controlle
#[derive(Debug, Clone)]
pub struct AdaptiveController {
    config: AdaptiveConfig,
}

impl AdaptiveController {
    pub fn new(config: AdaptiveConfig) -> Self {
        assert!(
            config.min_green > 0,
            "Minimum green duration must be positive"
        );
        assert!(
            config.max_green >= config.min_green,
            "Maximum green duration must not be less than minimum"
        );
        assert!(
            config.queue_threshold > 0,
            "Queue threshold must be positive"
        );
        Self { config }
    }

    pub fn config(&self) -> &AdaptiveConfig {
        &self.config
    }
}

impl Default for AdaptiveController {
    fn default() -> Self {
        Self::new(AdaptiveConfig::default())
    }
}

impl Controller for AdaptiveController {
    fn name(&self) -> &str {
        "Adaptive controller"
    }

    fn decide(&mut self, state: &IntersectionState) -> Action {
        // 1. Do not interfere in the transition phases
        if !state.phase.is_green() {
            return Action::Hold;
        }

        // The duration of the phase after the current step
        let elapsed = state.phase_elapsed.saturating_add(1);

        // 2. Check the maximum duration
        if elapsed >= self.config().max_green {
            return Action::Switch;
        }

        // 3. Check the minimum duration
        if elapsed < self.config().min_green {
            return Action::Hold;
        }

        // 4. Determining the transport load
        let pressure = QueuePressure::from_state(state);
        let Some((active, waiting)) = pressure.active_and_waiting(state.phase) else {
            return Action::Hold;
        };

        // 5. If the waiting queue is empty, switching is not advisable
        if waiting == 0 {
            return Action::Hold;
        }

        // If the active queue is empty, we serve another direction
        if active == 0 {
            return Action::Switch;
        }

        // 7. Check the difference in transport queues
        let difference = waiting.saturating_sub(active);
        if difference >= self.config.queue_threshold {
            Action::Switch
        } else {
            Action::Hold
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::domain::intersection::LaneState;

    fn create_state(phase: Phase, elapsed: u32, queues: [u64; 4]) -> IntersectionState {
        let lanes = Direction::ALL
            .iter()
            .zip(queues.iter())
            .map(|(&direction, &queue)| LaneState { direction, queue })
            .collect();

        IntersectionState {
            time: elapsed as u64,
            lanes,
            phase,
            phase_elapsed: elapsed,
        }
    }

    #[test]
    fn test_queue_pressure() {
        let state = create_state(Phase::NorthSouthGreen, 20, [5, 7, 2, 3]);
        let pressure = QueuePressure::from_state(&state);
        assert_eq!(pressure.north_south, 12);
        assert_eq!(pressure.east_west, 5);
    }

    #[test]
    fn test_minimum_green() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::NorthSouthGreen, 8, [0, 0, 50, 50]);
        assert_eq!(controller.decide(&state), Action::Hold);
    }

    #[test]
    fn test_minimum_green_boundary() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::NorthSouthGreen, 9, [0, 0, 10, 10]);
        assert_eq!(controller.decide(&state), Action::Switch);
    }

    #[test]
    fn test_maximum_green() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::NorthSouthGreen, 59, [100, 100, 0, 0]);
        assert_eq!(controller.decide(&state), Action::Switch);
    }

    #[test]
    fn test_empty_waiting_queue() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::NorthSouthGreen, 20, [10, 10, 0, 0]);
        assert_eq!(controller.decide(&state), Action::Hold);
    }

    #[test]
    fn test_empty_active_queue() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::NorthSouthGreen, 20, [0, 0, 1, 0]);
        assert_eq!(controller.decide(&state), Action::Switch);
    }

    #[test]
    fn test_queue_threshold() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::NorthSouthGreen, 20, [3, 2, 4, 4]);
        // Active queue: 5.
        // Waiting queue: 8.
        // Difference: 3.
        assert_eq!(controller.decide(&state), Action::Switch);
    }

    #[test]
    fn test_insufficient_queue_difference() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::NorthSouthGreen, 20, [3, 2, 3, 4]);
        assert_eq!(controller.decide(&state), Action::Hold);
    }

    #[test]
    fn test_east_west_green() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::EastWestGreen, 20, [10, 10, 1, 1]);
        assert_eq!(controller.decide(&state), Action::Switch);
    }

    #[test]
    fn test_transition_phase() {
        let mut controller = AdaptiveController::default();
        let state = create_state(Phase::NorthSouthYellow, 2, [0, 0, 100, 100]);
        assert_eq!(controller.decide(&state), Action::Hold);
    }

    #[test]
    fn test_t_junction() {
        let mut controller = AdaptiveController::default();
        let mut state = create_state(Phase::NorthSouthGreen, 20, [0, 2, 5, 5]);
        state
            .lanes
            .retain(|lane| lane.direction != Direction::North);
        let pressure = QueuePressure::from_state(&state);
        assert_eq!(pressure.north_south, 2);
        assert_eq!(pressure.east_west, 10);
        assert_eq!(controller.decide(&state), Action::Switch);
    }

    #[test]
    fn test_multiple_lanes_per_direction() {
        let mut state = create_state(Phase::NorthSouthGreen, 20, [3, 2, 5, 5]);
        state.lanes.push(LaneState {
            direction: Direction::North,
            queue: 7,
        });
        let pressure = QueuePressure::from_state(&state);
        assert_eq!(pressure.north_south, 12);
        assert_eq!(pressure.east_west, 10);
    }

    #[test]
    #[should_panic(expected = "Queue threshold must be positive")]
    fn test_invalid_threshold() {
        AdaptiveController::new(AdaptiveConfig {
            min_green: 10,
            max_green: 60,
            queue_threshold: 0,
        });
    }
}
