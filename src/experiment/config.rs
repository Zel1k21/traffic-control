use std::collections::HashSet;

use crate::controller::Controller;

use super::scenario::Scenario;

pub type ControllerFactory = Box<dyn Fn(u64) -> Box<dyn Controller>>;

pub struct ControllerSpec {
    pub name: String,
    pub factory: ControllerFactory,
}
// F is a generalized type of function or closure

// The restriction Fn(u64) -> Box<dyn Controller> means that the function
// accepts the seed and returns a new controller

// The 'static' constraint means that the closure must not contain borrowings
// with a shorter lifetime. At the same time, it can own the captured values
impl ControllerSpec {
    pub fn new<F>(name: impl Into<String>, factory: F) -> Self
    where
        F: Fn(u64) -> Box<dyn Controller> + 'static,
    {
        Self {
            name: name.into(),
            factory: Box::new(factory),
        }
    }

    pub fn create(&self, seed: u64) -> Box<dyn Controller> {
        (self.factory)(seed)
    }
}

pub struct ExperimentConfig {
    pub scenarios: Vec<Scenario>,
    pub controllers: Vec<ControllerSpec>,
    pub seeds: Vec<u64>,
}

impl ExperimentConfig {
    pub fn new(
        scenarios: Vec<Scenario>,
        controllers: Vec<ControllerSpec>,
        seeds: Vec<u64>,
    ) -> Self {
        let config = Self {
            scenarios,
            controllers,
            seeds,
        };
        config.validate();
        config
    }

    pub fn validate(&self) {
        assert!(
            !self.scenarios.is_empty(),
            "At least one scenario is required"
        );
        assert!(
            !self.controllers.is_empty(),
            "At least one controller is required"
        );
        assert!(!self.seeds.is_empty(), "At least one seed is required");

        // HashSet is a collection of unique values
        let unique_seeds: HashSet<_> = self.seeds.iter().collect();
        assert_eq!(unique_seeds.len(), self.seeds.len(), "Seeds must be unique");

        let scenario_names: HashSet<_> = self.scenarios.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            scenario_names.len(),
            self.scenarios.len(),
            "Scenario names must be unique"
        );

        let controller_names: HashSet<_> =
            self.controllers.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            controller_names.len(),
            self.controllers.len(),
            "Controller names must be unique"
        );

        for scenario in &self.scenarios {
            scenario.config.validate();
        }
    }

    pub fn total_runs(&self) -> usize {
        self.scenarios.len() * self.controllers.len() * self.seeds.len()
    }
}
