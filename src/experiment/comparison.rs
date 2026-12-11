use crate::controller::q_learning::agent::AgentMode;
use crate::controller::q_learning::controller::QLearningController;
use crate::experiment::config::ControllerSpec;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub enum OptimizationDirection {
    Minimize,
    Maximize,
}

pub fn q_learning_spec(
    model_path: impl AsRef<Path>,
    min_green: u32,
    max_green: u32,
    lane_count: usize,
) -> io::Result<ControllerSpec> {
    let mut controller = QLearningController::load_model(model_path)?;
    controller.validate_compatibility(min_green, max_green, lane_count)?;
    controller.set_mode(AgentMode::Evaluation);
    Ok(ControllerSpec::new("Q-learning", move |seed| {
        let mut instance = controller.clone();
        instance.agent_mut().reseed(seed ^ 0x9E3779B97F4A7C15);
        Box::new(instance)
    }))
}

pub fn relative_improvement(
    baseline: f64,
    candidate: f64,
    direction: OptimizationDirection,
) -> Option<f64> {
    if !baseline.is_finite() || !candidate.is_finite() || baseline <= 0.0 || candidate < 0.0 {
        return None;
    }
    let difference = match direction {
        OptimizationDirection::Minimize => baseline - candidate,
        OptimizationDirection::Maximize => candidate - baseline,
    };
    Some(difference / baseline * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimization_improvement() {
        let result = relative_improvement(25.0, 17.0, OptimizationDirection::Minimize);
        assert_eq!(result, Some(32.0));
    }

    #[test]
    fn maximization_improvement() {
        let result = relative_improvement(100.0, 120.0, OptimizationDirection::Maximize);
        assert_eq!(result, Some(20.0));
    }

    #[test]
    fn worse_result_has_negative_improvement() {
        let result = relative_improvement(20.0, 30.0, OptimizationDirection::Minimize);
        assert_eq!(result, Some(-50.0));
    }

    #[test]
    fn equal_results_have_zero_improvement() {
        let result = relative_improvement(20.0, 20.0, OptimizationDirection::Minimize);
        assert_eq!(result, Some(0.0));
    }

    #[test]
    fn zero_baseline_is_rejected() {
        let result = relative_improvement(0.0, 10.0, OptimizationDirection::Minimize);
        assert!(result.is_none());
    }

    #[test]
    fn invalid_values_are_rejected() {
        let result = relative_improvement(f64::NAN, 10.0, OptimizationDirection::Minimize);
        assert!(result.is_none());
    }
}
