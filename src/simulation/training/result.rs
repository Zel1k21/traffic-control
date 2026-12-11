use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::simulation::training::episode::EpisodeResult;

#[derive(Debug, Clone)]
pub struct EvaluationResult {
    pub after_episode: u64,
    pub episodes: u64,
    pub mean_total_reward: f64,
    pub mean_step_reward: f64,
    pub std_step_reward: f64,
    pub min_step_reward: f64,
    pub max_step_reward: f64,
    pub q_table_size: usize,
}

#[derive(Debug, Clone, Default)]
pub struct TrainingResult {
    pub training: Vec<EpisodeResult>,
    pub evaluations: Vec<EvaluationResult>,
}

impl TrainingResult {
    // Creates an empty training result
    pub fn new() -> Self {
        Self::default()
    }

    // Returns the evaluation with the highest mean reward per step
    pub fn best_evaluation(&self) -> Option<&EvaluationResult> {
        self.evaluations
            .iter()
            .max_by(|a, b| a.mean_step_reward.total_cmp(&b.mean_step_reward))
    }

    // Returns the most recent evaluation result
    pub fn final_evaluation(&self) -> Option<&EvaluationResult> {
        self.evaluations.last()
    }

    // Sums Q-table updates across all training episodes
    pub fn total_learning_updates(&self) -> u64 {
        self.training
            .iter()
            .map(|episode| episode.learning_updates)
            .sum()
    }

    // Exports training and evaluation results to separate CSV files
    pub fn export_csv(&self, directory: impl AsRef<Path>) -> io::Result<()> {
        let directory = directory.as_ref();
        fs::create_dir_all(directory)?;
        self.export_training_csv(&directory.join("training.csv"))?;
        self.export_evaluation_csv(&directory.join("evaluations.csv"))
    }

    fn export_training_csv(&self, path: &Path) -> io::Result<()> {
        let mut writer = BufWriter::new(File::create(path)?);
        writeln!(
            writer,
            "episode,seed,steps,total_reward,\
                 average_reward,epsilon_start,epsilon_end,\
                 q_table_size,learning_updates"
        )?;
        for result in &self.training {
            writeln!(
                writer,
                "{},{},{},{:.6},{:.6},{:.6},{:.6},{},{}",
                result.episode,
                result.seed,
                result.steps,
                result.total_reward,
                result.average_reward,
                result.epsilon_start,
                result.epsilon_end,
                result.q_table_size,
                result.learning_updates,
            )?;
        }
        writer.flush()
    }

    fn export_evaluation_csv(&self, path: &Path) -> io::Result<()> {
        let mut writer = BufWriter::new(File::create(path)?);
        writeln!(
            writer,
            "after_episode,episodes,mean_total_reward,\
                 mean_step_reward,std_step_reward,\
                 min_step_reward,max_step_reward,q_table_size"
        )?;
        for result in &self.evaluations {
            writeln!(
                writer,
                "{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{}",
                result.after_episode,
                result.episodes,
                result.mean_total_reward,
                result.mean_step_reward,
                result.std_step_reward,
                result.min_step_reward,
                result.max_step_reward,
                result.q_table_size,
            )?;
        }
        writer.flush()
    }
}
