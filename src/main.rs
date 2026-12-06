use traffic_control::domain::{
    intersection::{Intersection, IntersectionConfig},
    traffic_light::Action,
};

fn main() {
    let mut intersection = Intersection::new(IntersectionConfig::four_way());

    let duration = 3600;

    let arrival_rates = intersection.arrival_rates();

    let mut arrival_credits = vec![0.0; intersection.lane_count()];

    for _ in 0..duration {
        let arrivals: Vec<u64> = arrival_credits
            .iter_mut()
            .zip(arrival_rates.iter())
            .map(|(credit, &rate)| {
                *credit += rate * Intersection::DT;

                let count = credit.floor() as u64;

                *credit -= count as f64;

                count
            })
            .collect();

        let state = intersection.state();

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
