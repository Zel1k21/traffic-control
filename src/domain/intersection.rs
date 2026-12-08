use super::{
    direction::Direction,
    lane::Lane,
    phase::Phase,
    traffic_light::{Action, TrafficLight, TrafficLightConfig},
};
use serde::{Deserialize, Serialize};

// Lane configuration
#[derive(Debug, Clone, Copy)]
pub struct LaneConfig {
    pub direction: Direction,
    pub arrival_rate: f64,
    pub discharge_rate: f64,
}

// Intersection configuration
#[derive(Debug, Clone)]
pub struct IntersectionConfig {
    pub lanes: Vec<LaneConfig>,
    pub traffic_light: TrafficLightConfig,
}

impl IntersectionConfig {
    pub fn four_way() -> Self {
        Self {
            lanes: vec![
                LaneConfig {
                    direction: Direction::North,
                    arrival_rate: 0.2,
                    discharge_rate: 0.5,
                },
                LaneConfig {
                    direction: Direction::South,
                    arrival_rate: 0.2,
                    discharge_rate: 0.5,
                },
                LaneConfig {
                    direction: Direction::East,
                    arrival_rate: 0.1,
                    discharge_rate: 0.5,
                },
                LaneConfig {
                    direction: Direction::West,
                    arrival_rate: 0.1,
                    discharge_rate: 0.5,
                },
            ],
            traffic_light: TrafficLightConfig::default(),
        }
    }
    pub fn t_junction(missing: Direction) -> Self {
        let mut config = Self::four_way();
        config.lanes.retain(|lane| lane.direction != missing);
        config
    }
}

impl Default for IntersectionConfig {
    fn default() -> Self {
        Self::four_way()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaneState {
    pub direction: Direction,
    pub queue: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntersectionState {
    pub time: u64,
    pub lanes: Vec<LaneState>,
    pub phase: Phase,
    pub phase_elapsed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub time: u64,
    pub phase_before: Phase,
    pub phase_after: Phase,
    pub arrived: Vec<u64>,
    pub departed: Vec<u64>,
    pub queues: Vec<u64>,
    pub step_delay: f64,
}

#[derive(Debug, Clone)]
pub struct IntersectionStats {
    pub elapsed_time: u64, // Number of completed steps
    pub total_arrived: u64,
    pub total_departed: u64,
    pub remaining_vehicles: u64,
    pub total_delay: f64,
    pub average_queue: f64,
    pub max_queue: u64,
    pub throughput: f64,
}

#[derive(Debug, Clone)]
pub struct Intersection {
    lanes: Vec<Lane>,
    traffic_light: TrafficLight,
    time: u64,
    max_queue: u64,
}

impl Intersection {
    pub const DT: f64 = 1.0;

    pub fn new(config: IntersectionConfig) -> Self {
        assert!(
            !config.lanes.is_empty(),
            "Intersection must contain at least one lane"
        );
        let lanes = config
            .lanes
            .into_iter()
            .map(|lane_config| {
                Lane::new(
                    lane_config.direction,
                    lane_config.arrival_rate,
                    lane_config.discharge_rate,
                )
            })
            .collect::<Vec<Lane>>();
        Self {
            lanes,
            traffic_light: TrafficLight::new(config.traffic_light),
            time: 0,
            max_queue: 0,
        }
    }

    pub fn time(&self) -> u64 {
        self.time
    }

    pub fn lanes(&self) -> &[Lane] {
        &self.lanes
    }

    pub fn lane_count(&self) -> usize {
        self.lanes.len()
    }

    pub fn traffic_light(&self) -> &TrafficLight {
        &self.traffic_light
    }

    pub fn lanes_by_direction(&self, direction: Direction) -> impl Iterator<Item = &Lane> + '_ {
        self.lanes
            .iter() // .iter() creates a read-only iterator over references (&T) to the elements in a collection
            .filter(move |lane| lane.direction == direction)
    }

    pub fn queues(&self) -> Vec<u64> {
        self.lanes.iter().map(|lane| lane.queue()).collect()
        // .collect() turns an iterator back into a collection
    }

    pub fn arrival_rates(&self) -> Vec<f64> {
        self.lanes.iter().map(|lane| lane.arrival_rate()).collect()
    }

    pub fn total_queue(&self) -> u64 {
        self.lanes.iter().map(|lane| lane.queue()).sum()
    }

    pub fn state(&self) -> IntersectionState {
        IntersectionState {
            time: self.time,
            lanes: self
                .lanes
                .iter()
                .map(|lane| LaneState {
                    direction: lane.direction,
                    queue: lane.queue(),
                })
                .collect(),
            phase: self.traffic_light.phase(),
            phase_elapsed: self.traffic_light.elapsed(),
        }
    }

    pub fn step(&mut self, arrivals: &[u64], action: Action) -> StepResult {
        assert_eq!(
            arrivals.len(),
            self.lanes.len(),
            "Arrival count must match lane count"
        );
        let phase_before = self.traffic_light.phase();
        // Vec::with_capacity(capacity) creates a new, empty Vec<T> that
        // pre-allocates enough heap memory to hold at least capacity elements without
        let mut departed = Vec::with_capacity(self.lanes.len());
        let mut step_delay = 0.0;

        // 1. Adding incoming cars
        for (lane, &arrival) in self.lanes.iter_mut().zip(arrivals.iter()) {
            // .zip() is a built-in iterator method that pairs two iterators together into a single iterator of tuples
            lane.arrive(arrival);
        }

        // 2. Maintenance of transport lanes
        for lane in &mut self.lanes {
            let is_green = phase_before.allows_movement(lane.direction);
            let count = lane.depart(is_green, Self::DT);
            departed.push(count);

            // 3. Accumulation of transport delay
            lane.update_delay(Self::DT);
            step_delay += lane.queue() as f64 * Self::DT;
        }

        // 4. Updating the maximum total queue
        self.max_queue = self.max_queue.max(self.total_queue());

        // 5. Traffic light status update
        self.traffic_light.tick(action);

        // 6. Increasing the model time
        self.time += 1;

        // 7. Forming the result of a step
        StepResult {
            time: self.time,
            phase_before,
            phase_after: self.traffic_light.phase(),
            arrived: arrivals.to_vec(),
            departed,
            queues: self.queues(),
            step_delay,
        }
    }

    // Getting accumulated statistics
    pub fn stats(&self) -> IntersectionStats {
        let total_arrived: u64 = self.lanes.iter().map(|lane| lane.total_arrived()).sum();
        let total_departed: u64 = self.lanes.iter().map(|lane| lane.total_departed()).sum();
        let total_delay: f64 = self.lanes.iter().map(|lane| lane.total_delay()).sum();
        let elapsed = self.time as f64 * Self::DT;
        let average_queue = if elapsed > 0.0 {
            total_delay / elapsed
        } else {
            0.0
        };
        let throughput = if elapsed > 0.0 {
            total_departed as f64 / elapsed * 3600.0
        } else {
            0.0
        };

        IntersectionStats {
            elapsed_time: self.time,
            total_arrived,
            total_departed,
            remaining_vehicles: self.total_queue(),
            total_delay,
            average_queue,
            max_queue: self.max_queue,
            throughput,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_intersection() -> Intersection {
        Intersection::new(IntersectionConfig::default())
    }

    #[test]
    fn test_initial_state() {
        let intersection = create_intersection();
        assert_eq!(intersection.time(), 0);
        assert_eq!(intersection.lane_count(), 4);
        assert_eq!(intersection.queues(), vec![0; 4]);
        assert_eq!(intersection.state().phase, Phase::NorthSouthGreen);
    }

    #[test]
    fn test_arrivals() {
        let mut intersection = create_intersection();
        let result = intersection.step(&[1, 2, 3, 4], Action::Hold);
        assert_eq!(result.arrived, vec![1, 2, 3, 4]);
        assert_eq!(result.queues, vec![1, 2, 3, 4]);
        assert_eq!(intersection.total_queue(), 10);
    }

    #[test]
    fn test_green_directions_departure() {
        let mut intersection = create_intersection();
        intersection.step(&[10, 10, 10, 10], Action::Hold);
        let result = intersection.step(&[0; 4], Action::Hold);
        assert_eq!(result.departed, vec![1, 1, 0, 0]);
        assert_eq!(result.queues, vec![9, 9, 10, 10]);
    }

    #[test]
    fn test_step_delay() {
        let mut intersection = create_intersection();
        let first = intersection.step(&[10, 10, 10, 10], Action::Hold);
        let second = intersection.step(&[0; 4], Action::Hold);
        assert_eq!(first.step_delay, 40.0);
        assert_eq!(second.step_delay, 38.0);
        assert_eq!(intersection.stats().total_delay, 78.0);
    }

    #[test]
    fn test_phase_boundary() {
        let mut intersection = create_intersection();
        intersection.step(&[100; 4], Action::Switch);
        for _ in 0..8 {
            intersection.step(&[0; 4], Action::Switch);
        }
        let result = intersection.step(&[0; 4], Action::Switch);
        assert_eq!(result.phase_before, Phase::NorthSouthGreen);
        assert_eq!(result.phase_after, Phase::NorthSouthYellow);
        assert_eq!(result.departed, vec![1, 1, 0, 0]);
    }

    #[test]
    fn test_transition_phases_block_departure() {
        let mut intersection = create_intersection();
        for _ in 0..10 {
            intersection.step(&[10; 4], Action::Switch);
        }
        for _ in 0..4 {
            let result = intersection.step(&[0; 4], Action::Hold);
            assert_eq!(result.departed, vec![0; 4]);
        }

        assert_eq!(intersection.state().phase, Phase::EastWestGreen);
    }

    #[test]
    fn test_vehicle_conservation() {
        let mut intersection = create_intersection();
        for _ in 0..1000 {
            intersection.step(&[1, 2, 1, 0], Action::Switch);
        }
        let stats = intersection.stats();
        assert_eq!(
            stats.total_arrived,
            stats.total_departed + stats.remaining_vehicles
        );
    }

    #[test]
    fn test_statistics() {
        let mut intersection = create_intersection();
        intersection.step(&[10; 4], Action::Hold);
        intersection.step(&[0; 4], Action::Hold);
        let stats = intersection.stats();
        assert_eq!(stats.elapsed_time, 2);
        assert_eq!(stats.total_arrived, 40);
        assert_eq!(stats.total_departed, 2);
        assert_eq!(stats.remaining_vehicles, 38);

        assert_eq!(stats.total_delay, 78.0);
        assert_eq!(stats.average_queue, 39.0);
        assert_eq!(stats.max_queue, 40);
        assert_eq!(stats.throughput, 3600.0);
    }

    #[test]
    fn test_t_junction_creation() {
        let intersection = Intersection::new(IntersectionConfig::t_junction(Direction::North));
        assert_eq!(intersection.lane_count(), 3);
        assert_eq!(intersection.lanes_by_direction(Direction::North).count(), 0);
        assert_eq!(intersection.queues(), vec![0; 3]);
    }

    #[test]
    fn test_t_junction_step() {
        let mut intersection = Intersection::new(IntersectionConfig::t_junction(Direction::North));
        intersection.step(&[10, 10, 10], Action::Hold);
        let result = intersection.step(&[0, 0, 0], Action::Hold);
        assert_eq!(result.departed, vec![1, 0, 0]);
        assert_eq!(result.queues, vec![9, 10, 10]);
    }

    #[test]
    #[should_panic(expected = "Arrival count must match lane count")]
    fn test_invalid_arrival_count() {
        let mut intersection = create_intersection();
        intersection.step(&[1, 2, 3], Action::Hold);
    }

    #[test]
    #[should_panic(expected = "Intersection must contain at least one lane")]
    fn test_empty_intersection() {
        Intersection::new(IntersectionConfig {
            lanes: vec![],
            traffic_light: TrafficLightConfig::default(),
        });
    }

    #[test]
    fn test_multiple_lanes_per_direction() {
        let mut config = IntersectionConfig::four_way();
        config.lanes.push(LaneConfig {
            direction: Direction::North,
            arrival_rate: 0.3,
            discharge_rate: 0.5,
        });
        let intersection = Intersection::new(config);
        assert_eq!(intersection.lane_count(), 5);
        assert_eq!(intersection.lanes_by_direction(Direction::North).count(), 2);
    }

    #[test]
    fn test_initial_statistics() {
        let intersection = create_intersection();
        let stats = intersection.stats();

        assert_eq!(stats.elapsed_time, 0);
        assert_eq!(stats.total_arrived, 0);
        assert_eq!(stats.total_departed, 0);
        assert_eq!(stats.remaining_vehicles, 0);
        assert_eq!(stats.total_delay, 0.0);
        assert_eq!(stats.average_queue, 0.0);
        assert_eq!(stats.max_queue, 0);
        assert_eq!(stats.throughput, 0.0);
    }
}
