pub mod adaptive;
pub mod fixed_time;
pub mod q_learning;

use crate::domain::{intersection::IntersectionState, traffic_light::Action};

pub trait Controller {
    // Identification of the algorithm in the experimental results
    fn name(&self) -> &str;

    // Making a management decisions
    fn decide(&mut self, state: &IntersectionState) -> Action;

    // Preparing the controller for a new experiment
    fn reset(&mut self) {}
}
