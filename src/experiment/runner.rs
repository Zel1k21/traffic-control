use crate::simulation::engine::SimulationEngine;

use super::{config::ExperimentConfig, result::ExperimentResult};

pub struct ExperimentRunner {
    config: ExperimentConfig,
}

impl ExperimentRunner {
    pub fn new(config: ExperimentConfig) -> Self {
        config.validate();
        Self { config }
    }

    pub fn config(&self) -> &ExperimentConfig {
        &self.config
    }

    pub fn run(&self) -> Vec<ExperimentResult> {
        self.run_with_progress(|_, _, _| {})
    }

    pub fn run_with_progress<F>(&self, mut on_progress: F) -> Vec<ExperimentResult>
    where
        F: FnMut(usize, usize, &ExperimentResult),
    {
        let total = self.config.total_runs();
        let mut results = Vec::with_capacity(total);
        let mut completed = 0;
        for scenario in &self.config.scenarios {
            for &seed in &self.config.seeds {
                let mut expected_arrivals = None;
                for controller in &self.config().controllers {
                    let mut simulation_config = scenario.config.clone();
                    simulation_config.seed = seed;
                    simulation_config.history_interval = None;
                    let controller_instance = controller.create(seed);
                    let mut engine = SimulationEngine::new(simulation_config, controller_instance);
                    let stats = engine.run();
                    let result = ExperimentResult::new(
                        scenario.name.clone(),
                        controller.name.clone(),
                        seed,
                        stats,
                    );

                    assert!(result.is_balanced(), "Vehicle conservation violated");

                    match expected_arrivals {
                        Some(expected) => {
                            assert_eq!(result.total_arrived, expected, "Traffic inputs differ");
                        }
                        None => expected_arrivals = Some(result.total_arrived),
                    }
                    completed += 1;
                    on_progress(completed, total, &result);
                    results.push(result);
                }
            }
        }
        results
    }
}
