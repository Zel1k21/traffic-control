use traffic_control::{
    domain::{
        direction::Direction,
        intersection::{Intersection, IntersectionConfig},
        traffic_light::Action,
    },
    simulation::{
        generator::TrafficGenerator,
        profile::{TrafficInterval, TrafficProfile},
    },
};

fn main() {
    let mut intersection = Intersection::new(IntersectionConfig::four_way());

    let duration = 3600;
    let seed = 42;
    let mut generator = TrafficGenerator::new(seed);
    let profiles: Vec<TrafficProfile> = intersection
        .lanes()
        .iter()
        .map(|lane| match lane.direction {
            Direction::North | Direction::South => TrafficProfile::new(
                lane.arrival_rate(),
                vec![TrafficInterval::new(600, 1800, 1.5)],
            ),

            Direction::East | Direction::West => TrafficProfile::new(
                lane.arrival_rate(),
                vec![TrafficInterval::new(2400, 3000, 2.0)],
            ),
        })
        .collect();
    for _ in 0..duration {
        let state = intersection.state();
        let arrivals = generator.generate_at(&profiles, state.time, Intersection::DT);
        let action = if state.phase.is_green() && state.phase_elapsed >= 29 {
            Action::Switch
        } else {
            Action::Hold
        };
        let result = intersection.step(&arrivals, action);

        if result.time % 60 == 0 {
            println!(
                "Time: {:4}s | Phase: {:22?} | Queues: {:?}",
                result.time, result.phase_after, result.queues,
            );
        }
    }

    let stats = intersection.stats();

    println!("\n=== Simulation results ===");

    println!("Seed: {}", generator.seed());

    println!("Simulation time: {} s", stats.elapsed_time);

    println!("Total arrived: {}", stats.total_arrived);

    println!("Total departed: {}", stats.total_departed);

    println!("Remaining vehicles: {}", stats.remaining_vehicles);

    println!("Total delay: {:.2} vehicle*s", stats.total_delay);

    println!("Average queue: {:.2} vehicles", stats.average_queue);

    println!("Maximum queue: {} vehicles", stats.max_queue);

    println!("Throughput: {:.2} vehicles/hour", stats.throughput);

    assert_eq!(
        stats.total_arrived,
        stats.total_departed + stats.remaining_vehicles
    );
}
