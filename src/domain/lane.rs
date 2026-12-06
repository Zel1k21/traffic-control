use super::direction::Direction;

#[derive(Debug, Clone)]
pub struct Lane {
    pub direction: Direction,
    queue: u64,

    arrival_rate: f64,
    discharge_rate: f64,

    discharge_credit: f64,

    total_arrived: u64,
    total_departed: u64,
    total_delay: f64,
}

impl Lane {
    pub fn new(direction: Direction, arrival_rate: f64, discharge_rate: f64) -> Self {
        assert!(arrival_rate.is_finite() && arrival_rate >= 0.0);
        assert!(discharge_rate.is_finite() && discharge_rate >= 0.0);

        Self {
            direction,
            queue: 0,
            arrival_rate,
            discharge_rate,        // Amount of cars passing lane per second
            discharge_credit: 0.0, // Accumulate lane discharge rate
            total_arrived: 0,
            total_departed: 0,
            total_delay: 0.0,
        }
    }

    pub fn arrive(&mut self, count: u64) {
        self.queue += count;
        self.total_arrived += count;
    }

    pub fn depart(&mut self, is_green: bool, dt: f64) -> u64 {
        // dt - step duration in seconds
        assert!(dt.is_finite() && dt >= 0.0);

        // Car can pass lane only if it is green light
        // and there are no other cars in queue
        if !is_green || self.queue == 0 {
            self.discharge_credit = 0.0;
            // The reset is necessary so that the lane does not accumulate
            // the possibility of cars passing during a red light
            // or lack of transport
            return 0;
        }

        self.discharge_credit += self.discharge_rate * dt;

        // Capacity shows how many cars can potentially leave
        // the lane at the current step
        let capacity = self.discharge_credit.floor() as u64;

        // The number of cars leaving cannot exceed
        // the number of cars in the queue
        let departed = capacity.min(self.queue);

        self.queue -= departed;
        self.total_departed += departed;
        self.discharge_credit -= departed as f64;

        if self.queue == 0 {
            self.discharge_credit = 0.0
        };

        return departed;
    }

    pub fn update_delay(&mut self, dt: f64) {
        assert!(dt.is_finite() || dt >= 0.0);
        self.total_delay += self.queue as f64 * dt;
    }

    pub fn queue(&self) -> u64 {
        self.queue
    }

    pub fn arrival_rate(&self) -> f64 {
        self.arrival_rate
    }

    pub fn total_arrived(&self) -> u64 {
        self.total_arrived
    }

    pub fn total_departed(&self) -> u64 {
        self.total_departed
    }

    pub fn total_delay(&self) -> f64 {
        self.total_delay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn create_lane() -> Lane {
        Lane::new(Direction::North, 0.2, 0.5)
    }

    #[test]
    fn test_initial_state() {
        let lane = create_lane();
        assert_eq!(lane.queue(), 0);
        assert_eq!(lane.total_arrived(), 0);
        assert_eq!(lane.total_departed(), 0);
        assert_eq!(lane.total_delay(), 0.0);
    }

    #[test]
    fn test_arrival() {
        let mut lane = create_lane();
        lane.arrive(10);
        lane.arrive(5);
        assert_eq!(lane.queue(), 15);
        assert_eq!(lane.total_arrived(), 15);
    }

    #[test]
    fn test_departure_on_red() {
        let mut lane = create_lane();
        lane.arrive(10);
        let departed = lane.depart(false, 10.0);
        assert_eq!(departed, 0);
        assert_eq!(lane.queue(), 10);
    }

    #[test]
    fn test_departure_on_green() {
        let mut lane = create_lane();
        lane.arrive(10);
        assert_eq!(lane.depart(true, 1.0), 0);
        assert_eq!(lane.depart(true, 1.0), 1);
        assert_eq!(lane.queue(), 9);
        assert_eq!(lane.total_departed(), 1);
    }

    #[test]
    fn test_departure_limit() {
        let mut lane = create_lane();
        lane.arrive(2);
        let departed = lane.depart(true, 10.0);
        assert_eq!(lane.queue(), 0);
        assert_eq!(departed, 2);
    }

    #[test]
    fn test_credit_reset_on_red() {
        let mut lane = create_lane();
        lane.arrive(10);
        assert_eq!(lane.depart(true, 1.0), 0);
        assert_eq!(lane.depart(false, 1.0), 0);
        assert_eq!(lane.depart(true, 1.0), 0);
        assert_eq!(lane.depart(true, 1.0), 1);
    }

    #[test]
    fn test_credit_reset_on_empty_queue() {
        let mut lane = create_lane();
        lane.arrive(1);
        assert_eq!(lane.depart(true, 10.0), 1);
        lane.arrive(1);
        assert_eq!(lane.depart(true, 1.0), 0);
        assert_eq!(lane.depart(true, 1.0), 1);
    }

    #[test]
    fn test_delay() {
        let mut lane = create_lane();
        lane.arrive(10);
        lane.update_delay(1.0);
        lane.update_delay(2.0);
        assert_eq!(lane.total_delay(), 30.0);
    }

    #[test]
    fn test_vehicle_conservation() {
        let mut lane = create_lane();
        for _ in 0..100 {
            lane.arrive(1);
            lane.depart(true, 1.0);
        }
        assert_eq!(lane.total_arrived(), lane.total_departed() + lane.queue());
    }
}
