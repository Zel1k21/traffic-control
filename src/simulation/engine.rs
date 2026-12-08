use crate::{
    controller::Controller,
    domain::{
        intersection::{Intersection, IntersectionState, IntersectionStats},
        traffic_light::Action,
    },
};

use super::{
    config::SimulationConfig,
    generator::TrafficGenerator,
    history::{SimulationHistory, SimulationStep},
};

pub struct SimulationEngine {
    config: SimulationConfig,        // Initial configuration
    intersection: Intersection,      // Current state of environment
    generator: TrafficGenerator,     // Incoming traffic generator
    controller: Box<dyn Controller>, // Current control algorithm
    history: SimulationHistory,      // History of completed steps
}

impl SimulationEngine {
    pub fn new(config: SimulationConfig, mut controller: Box<dyn Controller>) -> Self {
        config.validate();
        let intersection = Intersection::new(config.intersection.clone());
        let generator = TrafficGenerator::new(config.seed);
        controller.reset();
        Self {
            config,
            intersection,
            generator,
            controller,
            history: SimulationHistory::new(),
        }
    }

    // Getter for configuraiton
    pub fn config(&self) -> &SimulationConfig {
        &self.config
    }

    // Getter for simulation time
    pub fn time(&self) -> u64 {
        self.intersection.time()
    }

    // Getter for experiment duration
    pub fn duration(&self) -> u64 {
        self.config().duration
    }

    // Getter for intersection state
    pub fn state(&self) -> IntersectionState {
        self.intersection.state()
    }

    // Getter for current stats
    pub fn stats(&self) -> IntersectionStats {
        self.intersection.stats()
    }

    // Getter for simulation history
    pub fn history(&self) -> &SimulationHistory {
        &self.history
    }

    // Gettet for algorithm name
    pub fn controller_name(&self) -> &str {
        self.controller.name()
    }

    // Check if experiment finished
    pub fn is_finished(&self) -> bool {
        self.time() >= self.config.duration
    }

    // Amount of steps left
    pub fn remaining_steps(&self) -> u64 {
        self.config.duration.saturating_sub(self.time())
    }

    // Simulation progress from 0.0 to 1.0
    pub fn progress(&self) -> f64 {
        self.time() as f64 / self.config.duration as f64
    }

    // Performing a step using a controller
    pub fn step(&mut self) -> Option<SimulationStep> {
        if self.is_finished() {
            return None;
        }
        let state_before = self.intersection.state();
        let action = self.controller.decide(&state_before);
        Some(self.execute_step(state_before, action))
    }

    // Performing a step with an external action
    pub fn step_with_action(&mut self, action: Action) -> Option<SimulationStep> {
        if self.is_finished() {
            return None;
        }
        let state_before = self.intersection.state();

        Some(self.execute_step(state_before, action))
    }

    // General logic of the step execution
    fn execute_step(&mut self, state_before: IntersectionState, action: Action) -> SimulationStep {
        // Generating incoming traffic flows
        let arrvals =
            self.generator
                .generate_at(&self.config.profiles, state_before.time, Intersection::DT);
        let result = self.intersection.step(&arrvals, action);
        let state_after = self.intersection.state();

        // Receiving new state
        let step = SimulationStep {
            state_before,
            action,
            result,
            state_after,
        };

        // Save history if necessary
        if self.should_record_history() {
            self.history.push(step.clone());
        }

        step
    }

    // Checking if the history needs to be recorded
    fn should_record_history(&self) -> bool {
        match self.config.history_interval {
            Some(intervals) => self.time() % intervals == 0 || self.is_finished(),
            None => false,
        }
    }

    // Completing a set number of steps
    pub fn run_for(&mut self, steps: u64) -> u64 {
        let steps_to_run = steps.min(self.remaining_steps());
        for _ in 0..steps_to_run {
            self.step();
        }
        steps_to_run
    }

    // Running the simulation to completion
    pub fn run(&mut self) -> IntersectionStats {
        while self.step().is_some() {}
        self.stats()
    }

    // Reset while preserving the original seed
    pub fn reset(&mut self) {
        self.intersection = Intersection::new(self.config.intersection.clone());
        self.generator = TrafficGenerator::new(self.config.seed);
        self.controller.reset();
        self.history.clear();
    }

    // Reset with new seed
    pub fn reset_with_seed(&mut self, seed: u64) {
        self.config.seed = seed;
        self.reset();
    }
}
