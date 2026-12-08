use traffic_control::{
    controller::{
        adaptive::{AdaptiveConfig, AdaptiveController},
        fixed_time::{FixedTimeConfig, FixedTimeController},
    },
    domain::intersection::{IntersectionConfig, IntersectionStats},
    simulation::{config::SimulationConfig, engine::SimulationEngine},
};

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
    let mut config = SimulationConfig::rush_hour(IntersectionConfig::four_way(), 42, 3600);
    config.history_interval = Some(10);
    let mut fixed_engine = SimulationEngine::new(
        config.clone(),
        Box::new(FixedTimeController::new(FixedTimeConfig {
            north_south_green: 30,
            east_west_green: 30,
        })),
    );

    let mut adaptive_engine = SimulationEngine::new(
        config,
        Box::new(AdaptiveController::new(AdaptiveConfig {
            min_green: 10,
            max_green: 60,
            queue_threshold: 3,
        })),
    );
    let fixed_stats = fixed_engine.run();
    let adaptive_stats = adaptive_engine.run();
    for stats in [&fixed_stats, &adaptive_stats] {
        assert_eq!(
            stats.total_arrived,
            stats.total_departed + stats.remaining_vehicles
        );
    }
    assert_eq!(fixed_stats.total_arrived, adaptive_stats.total_arrived);
    print_stats(fixed_engine.controller_name(), &fixed_stats);
    print_stats(adaptive_engine.controller_name(), &adaptive_stats);
    println!("\n=== Comparison ===");
    if fixed_stats.total_delay > 0.0 {
        let delay_reduction = (fixed_stats.total_delay - adaptive_stats.total_delay)
            / fixed_stats.total_delay
            * 100.0;
        println!("Delay reduction: {:.2}%", delay_reduction);
    }
    println!("Fixed history records: {}", fixed_engine.history().len());
    println!(
        "Adaptive history records: {}",
        adaptive_engine.history().len()
    );
}
