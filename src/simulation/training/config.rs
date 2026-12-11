#[derive(Debug, Clone)]
pub struct TrainingConfig {
    pub episodes: u64,
    pub training_seed: u64,
    pub evaluation_seed: u64,
    pub evaluation_interval: u64,
    pub evaluation_episodes: u64,
    pub log_interval: u64,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            episodes: 1000,
            training_seed: 42,
            evaluation_seed: 100_000,
            evaluation_interval: 50,
            evaluation_episodes: 10,
            log_interval: 10,
        }
    }
}

impl TrainingConfig {
    pub fn validate(&self) {
        assert!(self.episodes > 0);
        assert!(self.evaluation_interval > 0);
        assert!(self.evaluation_episodes > 0);
        assert!(self.log_interval > 0);
    }
}
