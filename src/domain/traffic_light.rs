use super::{
    direction::Direction,
    phase::{Phase, Signal},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct TrafficLightConfig {
    pub min_green: u32,
    pub max_green: u32,
    pub yellow: u32,
    pub all_red: u32,
}

impl Default for TrafficLightConfig {
    fn default() -> Self {
        Self {
            min_green: 10,
            max_green: 60,
            yellow: 3,
            all_red: 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    Hold,   // Save current green phase
    Switch, // Request a transition to the next direction
}

#[derive(Debug, Clone)]
pub struct TrafficLight {
    phase: Phase, // Current traffic light phase
    elapsed: u32, // Time elapsed since the beginning of the current phase
    config: TrafficLightConfig,
}

impl TrafficLight {
    pub fn new(config: TrafficLightConfig) -> Self {
        assert!(config.min_green > 0);
        assert!(config.max_green >= config.min_green);
        assert!(config.yellow > 0);
        assert!(config.all_red > 0);

        Self {
            phase: Phase::NorthSouthGreen,
            elapsed: 0,
            config,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn elapsed(&self) -> u32 {
        self.elapsed
    }

    pub fn signal_for(&self, direction: Direction) -> Signal {
        self.phase.signal_for(direction)
    }

    pub fn allows_movement(&self, direction: Direction) -> bool {
        self.phase.allows_movement(direction)
    }

    pub fn can_switch(&self) -> bool {
        self.phase.is_green() && self.elapsed >= self.config.min_green
    }

    fn advance_phase(&mut self) {
        self.phase = self.phase.next();
        self.elapsed = 0;
    }

    // One call corresponds to the end of one second of the model time
    // first, the time spent in the current phase increases
    // then, depending on the current state, a decision is made on the transition.
    pub fn tick(&mut self, action: Action) {
        self.elapsed += 1;

        match self.phase {
            Phase::NorthSouthGreen | Phase::EastWestGreen => {
                let max_reached = self.elapsed >= self.config.max_green;
                let switch_requested = action == Action::Switch && self.can_switch();
                if max_reached || switch_requested {
                    self.advance_phase();
                }
            }

            Phase::NorthSouthYellow | Phase::EastWestYellow => {
                if self.elapsed >= self.config.yellow {
                    self.advance_phase();
                }
            }

            Phase::AllRedToEastWest | Phase::AllRedToNorthSouth => {
                if self.elapsed >= self.config.all_red {
                    self.advance_phase();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_light() -> TrafficLight {
        TrafficLight::new(TrafficLightConfig::default())
    }

    #[test]
    fn test_initial_phase() {
        let light = create_light();
        assert_eq!(light.phase(), Phase::NorthSouthGreen);
        assert_eq!(light.elapsed(), 0);
    }

    #[test]
    fn test_min_green_duration() {
        let mut light = create_light();
        for _ in 0..9 {
            light.tick(Action::Switch);
        }
        assert_eq!(light.phase(), Phase::NorthSouthGreen);
        light.tick(Action::Switch);
        assert_eq!(light.phase(), Phase::NorthSouthYellow);
        assert_eq!(light.elapsed(), 0);
    }

    #[test]
    fn test_max_green_duration() {
        let mut light = create_light();
        for _ in 0..59 {
            light.tick(Action::Hold);
        }
        assert_eq!(light.phase(), Phase::NorthSouthGreen);
        light.tick(Action::Hold);
        assert_eq!(light.phase(), Phase::NorthSouthYellow);
    }

    #[test]
    fn test_transition_phase() {
        let mut light = create_light();
        for _ in 0..10 {
            light.tick(Action::Switch);
        }
        assert_eq!(light.phase(), Phase::NorthSouthYellow);

        for _ in 0..2 {
            light.tick(Action::Switch);
        }
        assert_eq!(light.phase(), Phase::NorthSouthYellow);

        light.tick(Action::Hold);
        assert_eq!(light.phase(), Phase::AllRedToEastWest);

        light.tick(Action::Hold);
        assert_eq!(light.phase(), Phase::EastWestGreen);
    }

    #[test]
    fn test_no_conflicting_green_signals() {
        let mut light = create_light();

        for _ in 0..1000 {
            let ns_green =
                light.allows_movement(Direction::North) || light.allows_movement(Direction::South);
            let ew_green =
                light.allows_movement(Direction::East) || light.allows_movement(Direction::West);
            assert!(!(ns_green && ew_green));
            light.tick(Action::Switch)
        }
    }

    #[test]
    fn test_full_cycle() {
        let mut light = create_light();

        for _ in 0..28 {
            light.tick(Action::Switch);
        }
        assert_eq!(light.phase(), Phase::NorthSouthGreen);
        assert_eq!(light.elapsed(), 0)
    }
}
