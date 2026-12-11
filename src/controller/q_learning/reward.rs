use crate::domain::intersection::IntersectionState;

#[derive(Debug, Clone, Copy, Default)]
pub struct RewardCalculator;

impl RewardCalculator {
    pub fn new() -> Self {
        Self
    }

    pub fn calculate(&self, state: &IntersectionState) -> f64 {
        Self::queue_reward(state.lanes.iter().map(|lane| lane.queue))
    }

    pub fn queue_reward(queues: impl IntoIterator<Item = u64>) -> f64 {
        let total_queue: f64 = queues.into_iter().map(|queue| queue as f64).sum();
        -total_queue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_queues_produce_zero_reward() {
        let reward = RewardCalculator::queue_reward([0, 0, 0, 0]);
        assert_eq!(reward, 0.0);
    }

    #[test]
    fn reward_equals_negative_total_queue() {
        let reward = RewardCalculator::queue_reward([10, 5, 3, 2]);
        assert_eq!(reward, -20.0);
    }

    #[test]
    fn smaller_queue_produces_higher_reward() {
        let first = RewardCalculator::queue_reward([10, 10, 10, 10]);
        let second = RewardCalculator::queue_reward([5, 5, 5, 5]);
        assert!(second > first);
    }

    #[test]
    fn reward_supports_three_lanes() {
        let reward = RewardCalculator::queue_reward([10, 5, 15]);
        assert_eq!(reward, -30.0);
    }

    #[test]
    fn reward_supports_single_lane() {
        let reward = RewardCalculator::queue_reward([15]);
        assert_eq!(reward, -15.0);
    }

    #[test]
    fn reward_supports_empty_lane_collection() {
        let reward = RewardCalculator::queue_reward(Vec::<u64>::new());
        assert_eq!(reward, 0.0);
    }

    #[test]
    fn reward_is_independent_of_lane_order() {
        let first = RewardCalculator::queue_reward([10, 5, 3, 2]);
        let second = RewardCalculator::queue_reward([2, 3, 5, 10]);
        assert_eq!(first, second);
    }

    #[test]
    fn reward_handles_large_queues() {
        let reward = RewardCalculator::queue_reward([u64::MAX, u64::MAX]);
        assert!(reward.is_finite());
        assert_eq!(reward, -2.0 * u64::MAX as f64);
    }
}
