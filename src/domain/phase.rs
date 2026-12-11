use super::direction::Direction;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Red,
    Yellow,
    Green,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum Phase {
    NorthSouthGreen,
    NorthSouthYellow,
    AllRedToEastWest,

    EastWestGreen,
    EastWestYellow,
    AllRedToNorthSouth,
}

impl Phase {
    // Defines the following valid state of the state machine
    pub fn next(self) -> Self {
        match self {
            Self::NorthSouthGreen => Self::NorthSouthYellow,
            Self::NorthSouthYellow => Self::AllRedToEastWest,
            Self::AllRedToEastWest => Self::EastWestGreen,

            Self::EastWestGreen => Self::EastWestYellow,
            Self::EastWestYellow => Self::AllRedToNorthSouth,
            Self::AllRedToNorthSouth => Self::NorthSouthGreen,
        }
    }

    // Checks whether the current state is the main green phase
    pub fn is_green(self) -> bool {
        matches!(self, Self::NorthSouthGreen | Self::EastWestGreen)
    }

    // Determines the color of the signal for a specific direction of movement
    pub fn signal_for(self, direction: Direction) -> Signal {
        let is_ns = matches!(direction, Direction::North | Direction::South);

        match self {
            Self::NorthSouthGreen if is_ns => Signal::Green,
            Self::NorthSouthYellow if is_ns => Signal::Yellow,

            Self::EastWestGreen if !is_ns => Signal::Green,
            Self::EastWestYellow if !is_ns => Signal::Yellow,

            _ => Signal::Red,
        }
    }

    // Allow to link a traffic light to Lane structure
    pub fn allows_movement(self, direction: Direction) -> bool {
        self.signal_for(direction) == Signal::Green
    }
}
