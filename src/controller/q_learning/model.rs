use super::config::QLearningConfig;
use super::q_table::QTableEntry;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;

pub const MODEL_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QLearningModel {
    pub version: u32,
    pub config: QLearningConfig,
    pub min_green: u32,
    pub max_green: u32,
    pub epsilon: f64,
    pub completed_episodes: u64,
    pub learning_steps: u64,
    pub q_table: Vec<QTableEntry>,
}

impl QLearningModel {
    // Validates and saves the model as formatted JSON
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        self.validate()?;
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        serde_json::to_writer_pretty(&mut writer, self)?;
        writer.flush()
    }

    // Loads a model from JSON and validates its contents
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let model: Self = serde_json::from_reader(reader)?;
        model.validate()?;
        Ok(model)
    }

    // Checks the model version, configuration, and stored Q-values
    pub fn validate(&self) -> io::Result<()> {
        if self.version != MODEL_VERSION {
            return Err(Self::invalid_data("Unsupported model version"));
        }
        if self.min_green == 0 || self.max_green < self.min_green {
            return Err(Self::invalid_data("Invalid green phase durations"));
        }
        let config = &self.config;
        if !(0.0..=1.0).contains(&config.alpha)
            || !(0.0..=1.0).contains(&config.gamma)
            || !(0.0..=1.0).contains(&config.epsilon_start)
            || !(0.0..=config.epsilon_start).contains(&config.epsilon_min)
            || !(config.epsilon_decay > 0.0 && config.epsilon_decay <= 1.0)
        {
            return Err(Self::invalid_data("Invalid Q-learning configuration"));
        }
        if !(config.epsilon_min..=config.epsilon_start).contains(&self.epsilon) {
            return Err(Self::invalid_data("Invalid epsilon value"));
        }
        if self
            .q_table
            .iter()
            .any(|entry| entry.values.iter().any(|v| !v.is_finite()))
        {
            return Err(Self::invalid_data("Invalid Q-table values"));
        }
        Ok(())
    }

    // Creates an InvalidData error for a model validation failure
    fn invalid_data(message: &str) -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::q_learning::agent::AgentMode;
    use crate::controller::q_learning::controller::QLearningController;
    use crate::controller::q_learning::state::{PhaseTimeLevel, QState, QueueLevel};
    use crate::domain::phase::Phase;
    use crate::domain::traffic_light::Action;

    fn make_controller() -> QLearningController {
        QLearningController::new(QLearningConfig::default(), 10, 60)
    }

    fn make_state() -> QState {
        QState {
            queues: vec![QueueLevel::Low, QueueLevel::High],
            phase: Phase::NorthSouthGreen,
            phase_time: PhaseTimeLevel::SwitchAllowed,
        }
    }

    #[test]
    fn model_preserves_q_values() {
        let mut controller = make_controller();
        let state = make_state();
        controller
            .agent_mut()
            .q_table_mut()
            .set(&state, Action::Hold, -15.0);
        controller
            .agent_mut()
            .q_table_mut()
            .set(&state, Action::Switch, -8.0);
        let restored = QLearningController::from_model(controller.to_model()).unwrap();

        assert_eq!(restored.agent().q_table().get(&state, Action::Hold), -15.0,);
        assert_eq!(restored.agent().q_table().get(&state, Action::Switch), -8.0,);
    }

    #[test]
    fn model_preserves_training_progress() {
        let mut controller = make_controller();
        let state = make_state();
        controller
            .agent_mut()
            .learn(&state, Action::Hold, -10.0, &state, false);
        for _ in 0..100 {
            controller.finish_episode();
        }
        let restored = QLearningController::from_model(controller.to_model()).unwrap();

        assert_eq!(restored.agent().completed_episodes(), 100,);
        assert_eq!(restored.agent().learning_steps(), 1,);
        assert_eq!(restored.agent().epsilon(), controller.agent().epsilon(),);
    }

    #[test]
    fn restored_controller_uses_evaluation_mode() {
        let controller = make_controller();
        let restored = QLearningController::from_model(controller.to_model()).unwrap();
        assert_eq!(restored.mode(), AgentMode::Evaluation,);
    }

    #[test]
    fn model_supports_json_round_trip() {
        let controller = make_controller();
        let json = serde_json::to_string(&controller.to_model()).unwrap();
        let model: QLearningModel = serde_json::from_str(&json).unwrap();
        let restored = QLearningController::from_model(model).unwrap();

        assert_eq!(restored.encoder().min_green(), 10);
        assert_eq!(restored.encoder().max_green(), 60);
        assert_eq!(restored.agent().epsilon(), 1.0);
    }

    #[test]
    fn unsupported_version_is_rejected() {
        let mut model = make_controller().to_model();
        model.version = 999;
        assert!(model.validate().is_err());
    }

    #[test]
    fn invalid_epsilon_is_rejected() {
        let mut model = make_controller().to_model();
        model.epsilon = 2.0;
        assert!(model.validate().is_err());
    }

    #[test]
    fn invalid_phase_duration_is_rejected() {
        let mut model = make_controller().to_model();
        model.min_green = 100;
        model.max_green = 10;
        assert!(model.validate().is_err());
    }

    #[test]
    fn duplicate_states_are_rejected() {
        let mut controller = make_controller();
        controller
            .agent_mut()
            .q_table_mut()
            .set(&make_state(), Action::Hold, -10.0);
        let mut model = controller.to_model();
        model.q_table.push(model.q_table[0].clone());
        assert!(QLearningController::from_model(model).is_err());
    }

    #[test]
    fn model_can_be_saved_and_loaded() {
        let mut controller = make_controller();
        let state = make_state();
        controller
            .agent_mut()
            .q_table_mut()
            .set(&state, Action::Switch, -25.0);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("model.json");
        controller.save_model(&path).unwrap();
        let restored = QLearningController::load_model(&path).unwrap();
        assert_eq!(
            restored.agent().q_table().get(&state, Action::Switch),
            -25.0,
        );
        assert_eq!(restored.mode(), AgentMode::Evaluation,);
    }
}
