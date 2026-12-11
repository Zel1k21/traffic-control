use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QLearningConfig {
    pub alpha: f64,
    pub gamma: f64,
    pub epsilon_start: f64,
    pub epsilon_min: f64,
    pub epsilon_decay: f64,
    pub seed: u64,
}

impl Default for QLearningConfig {
    fn default() -> Self {
        Self {
            alpha: 0.1,
            gamma: 0.95,
            epsilon_start: 1.0,
            epsilon_min: 0.05,
            epsilon_decay: 0.995,
            seed: 42,
        }
    }
}

impl QLearningConfig {
    pub fn validate(&self) {
        assert!((0.0..=1.0).contains(&self.alpha), "Invalid learning rate");
        assert!((0.0..=1.0).contains(&self.gamma), "Invalid discount factor");
        assert!(
            (0.0..=1.0).contains(&self.epsilon_start),
            "Invalid initial epsilon"
        );
        assert!(
            (0.0..=self.epsilon_start).contains(&self.epsilon_min),
            "Invalid minimum epsilon"
        );
        assert!(
            self.epsilon_decay > 0.0 && self.epsilon_decay <= 1.0,
            "Invalid epsilon decay"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        QLearningConfig::default().validate();
    }

    #[test]
    #[should_panic(expected = "Invalid learning rate")]
    fn invalid_alpha() {
        QLearningConfig {
            alpha: 1.5,
            ..Default::default()
        }
        .validate();
    }

    #[test]
    #[should_panic(expected = "Invalid minimum epsilon")]
    fn invalid_epsilon_min() {
        QLearningConfig {
            epsilon_start: 0.1,
            epsilon_min: 0.5,
            ..Default::default()
        }
        .validate();
    }

    #[test]
    #[should_panic(expected = "Invalid epsilon decay")]
    fn invalid_epsilon_decay() {
        QLearningConfig {
            epsilon_decay: 1.5,
            ..Default::default()
        }
        .validate();
    }
}
