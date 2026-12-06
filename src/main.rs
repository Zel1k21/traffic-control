use traffic_control::{
    controller::{
        Controller,
        adaptive::{AdaptiveConfig, AdaptiveController},
        fixed_time::{FixedTimeConfig, FixedTimeController},
    },
    domain::{
        direction::Direction,
        intersection::{Intersection, IntersectionConfig, IntersectionStats},
    },
    simulation::{
        generator::TrafficGenerator,
        profile::{TrafficInterval, TrafficProfile},
    },
};

fn create_profiles(intersection: &Intersection) -> Vec<TrafficProfile> {
    intersection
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
        .collect()
}

fn run_simulation(
    controller: &mut dyn Controller,
    config: IntersectionConfig,
    duration: u64,
    seed: u64,
) -> IntersectionStats {
    let mut intersection = Intersection::new(config);

    let mut generator = TrafficGenerator::new(seed);

    let profiles = create_profiles(&intersection);

    controller.reset();

    for _ in 0..duration {
        let state = intersection.state();

        let action = controller.decide(&state);

        let arrivals = generator.generate_at(&profiles, state.time, Intersection::DT);

        intersection.step(&arrivals, action);
    }

    let stats = intersection.stats();

    assert_eq!(
        stats.total_arrived,
        stats.total_departed + stats.remaining_vehicles
    );

    stats
}

fn print_stats(name: &str, stats: &IntersectionStats) {
    println!("\n=== {} ===", name);

    println!("Simulation time: {} s", stats.elapsed_time);

    println!("Total arrived: {}", stats.total_arrived);

    println!("Total departed: {}", stats.total_departed);

    println!("Remaining vehicles: {}", stats.remaining_vehicles);

    println!("Total delay: {:.2} vehicle*s", stats.total_delay);

    println!("Average queue: {:.2} vehicles", stats.average_queue);

    println!("Maximum queue: {} vehicles", stats.max_queue);

    println!("Throughput: {:.2} vehicles/hour", stats.throughput);
}

fn main() {
    let config = IntersectionConfig::four_way();

    let duration = 3600;
    let seed = 42;

    let mut fixed_controller = FixedTimeController::new(FixedTimeConfig {
        north_south_green: 30,
        east_west_green: 30,
    });

    let mut adaptive_controller = AdaptiveController::new(AdaptiveConfig {
        min_green: 10,
        max_green: 60,
        queue_threshold: 3,
    });

    let fixed_stats = run_simulation(&mut fixed_controller, config.clone(), duration, seed);

    let adaptive_stats = run_simulation(&mut adaptive_controller, config, duration, seed);

    assert_eq!(fixed_stats.total_arrived, adaptive_stats.total_arrived);

    print_stats(fixed_controller.name(), &fixed_stats);

    print_stats(adaptive_controller.name(), &adaptive_stats);

    println!("\n=== Comparison ===");

    if fixed_stats.total_delay > 0.0 {
        let delay_reduction = (fixed_stats.total_delay - adaptive_stats.total_delay)
            / fixed_stats.total_delay
            * 100.0;

        println!("Delay reduction: {:.2}%", delay_reduction);
    } else {
        println!("Delay reduction: N/A");
    }

    if fixed_stats.throughput > 0.0 {
        let throughput_change =
            (adaptive_stats.throughput - fixed_stats.throughput) / fixed_stats.throughput * 100.0;

        println!("Throughput change: {:.2}%", throughput_change);
    } else {
        println!("Throughput change: N/A");
    }
}
