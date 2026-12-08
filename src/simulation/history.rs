use serde::{Deserialize, Serialize};

use crate::domain::{
    intersection::{IntersectionState, StepResult},
    traffic_light::Action,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationStep {
    pub state_before: IntersectionState,
    pub action: Action,
    pub result: StepResult,
    pub state_after: IntersectionState,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SimulationHistory {
    steps: Vec<SimulationStep>,
}

impl SimulationHistory {
    pub fn new() -> Self {
        Self { steps: Vec::new() }
    }

    pub fn push(&mut self, step: SimulationStep) {
        self.steps.push(step);
    }

    pub fn steps(&self) -> &[SimulationStep] {
        &self.steps
    }

    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn first(&self) -> Option<&SimulationStep> {
        self.steps.first()
    }

    pub fn last(&self) -> Option<&SimulationStep> {
        self.steps.last()
    }

    pub fn clear(&mut self) {
        self.steps.clear();
    }
}
