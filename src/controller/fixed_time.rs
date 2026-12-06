use crate::domain::{intersection::IntersectionState, phase::Phase, traffic_light::Action};

use super::Controller;

// Controlle configuration
#[derive(Debug, Clone, Copy)]
pub struct FixedTimeConfig {
    pub north_south_green: u32,
    pub east_west_green: u32,
}

impl Default for FixedTimeConfig {
    fn default() -> Self {
        Self {
            north_south_green: 30,
            east_west_green: 30,
        }
    }
}

// Controller with fixed phases
#[derive(Debug, Clone)]
pub struct FixedTimeController {
    config: FixedTimeConfig,
}

impl FixedTimeController {
    pub fn new(config: FixedTimeConfig) -> Self {
        assert!(
            config.north_south_green > 0,
            "North-south green duration must be positive"
        );
        assert!(
            config.east_west_green > 0,
            "East-west green duration must be positive"
        );
        Self { config }
    }

    pub fn config(&self) -> &FixedTimeConfig {
        &self.config
    }

    // Returns the set duration of the green phase
    pub fn target_duration(&self, phase: Phase) -> Option<u32> {
        match phase {
            Phase::NorthSouthGreen => Some(self.config.north_south_green),
            Phase::EastWestGreen => Some(self.config.east_west_green),
            _ => None,
        }
    }
}

impl Default for FixedTimeController {
    fn default() -> Self {
        Self::new(FixedTimeConfig::default())
    }
}

impl Controller for FixedTimeController {
    fn name(&self) -> &str {
        "FixedTimeController"
    }

    fn decide(&mut self, state: &IntersectionState) -> Action {
        match self.target_duration(state.phase) {
            Some(duration) if state.phase_elapsed >= duration.saturating_sub(1) => Action::Switch,
            _ => Action::Hold,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_state(phase: Phase, elapsed: u32) -> IntersectionState {
        IntersectionState {
            time: elapsed as u64,
            lanes: vec![],
            phase,
            phase_elapsed: elapsed,
        }
    }

    #[test]
    fn test_hold_before_target_duration() {
        let mut controller = FixedTimeController::default();
        let state = create_state(Phase::NorthSouthGreen, 28);
        assert_eq!(controller.decide(&state), Action::Hold);
    }

    #[test]
    fn test_switch_at_target_duration() {
        let mut controller = FixedTimeController::default();
        let state = create_state(Phase::NorthSouthGreen, 29);
        assert_eq!(controller.decide(&state), Action::Switch);
    }

    #[test]
    fn test_asymmetric_green_durations() {
        let mut controller = FixedTimeController::new(FixedTimeConfig {
            north_south_green: 40,
            east_west_green: 20,
        });
        let ns = create_state(Phase::NorthSouthGreen, 39);
        let ew = create_state(Phase::EastWestGreen, 19);

        assert_eq!(controller.decide(&ns), Action::Switch);
        assert_eq!(controller.decide(&ew), Action::Switch);
    }

    #[test]
    fn test_transition_phases() {
        let mut controller = FixedTimeController::default();
        let phases = [
            Phase::NorthSouthYellow,
            Phase::AllRedToEastWest,
            Phase::EastWestYellow,
            Phase::AllRedToNorthSouth,
        ];

        for phase in phases {
            let state = create_state(phase, 100);
            assert_eq!(controller.decide(&state), Action::Hold);
        }
    }

    #[test]
    fn test_target_duration() {
        let controller = FixedTimeController::default();
        assert_eq!(controller.target_duration(Phase::NorthSouthGreen), Some(30));
        assert_eq!(controller.target_duration(Phase::NorthSouthYellow), None);
    }

    #[test]
    #[should_panic(expected = "North-south green duration must be positive")]
    fn test_invalid_duration() {
        FixedTimeController::new(FixedTimeConfig {
            north_south_green: 0,
            east_west_green: 30,
        });
    }
}
