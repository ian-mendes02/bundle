use crate::benchmarking::functions::run_benchmark;
use crate::benchmarking::plotter::Plotter;
use crate::config::config;
use crate::domain::models::Cart;
use std::error::Error;

pub fn main(rounds: &u16) -> Result<(), Box<dyn Error>> {
    let config = config();
    let dataset = config.cart_sizes.iter().copied().map(Cart::random);
    let computed_metrics = run_benchmark(dataset.collect(), *rounds as usize)?;
    let plt = Plotter::from_source(computed_metrics);

    eprintln!("Plotting occupation ratio graph...");
    plt.plot_occupation_ratio_graph()?;

    eprintln!("Plotting execution times graph...");
    plt.plot_execution_times_graph()?;

    eprintln!("Plotting parcel count graph...");
    plt.plot_parcel_count_graph()?;

    eprintln!("Done.");
    Ok(())
}
