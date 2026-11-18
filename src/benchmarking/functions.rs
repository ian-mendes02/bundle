use crate::algorithms::Algorithm::{FFD, GGA};
use crate::domain::models::{Cart, Payload};
use crate::domain::solver::{ExecutionResult, Solver};
use std::cmp::min;
use std::collections::HashMap;
use std::error::Error;
use std::io::{Write, stderr};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::thread::JoinHandle;
use std::time::Duration;
use std::{io, thread};
use terminal_size::Width;

pub fn run_benchmark(
    dataset: Vec<Cart>,
    rounds: usize,
) -> Result<Vec<BenchmarkMetrics>, Box<dyn Error>> {
    let dataset: Vec<Cart> = vec![dataset; rounds].into_iter().flatten().collect();
    let sample_count = dataset.len();
    let total_iterations = sample_count * 2;
    let sample_sizes: Vec<usize> = dataset.iter().map(|cart| cart.size).collect();

    let ffd_payloads: Vec<Payload> = dataset
        .iter()
        .map(|cart| Payload::new(cart.clone(), FFD))
        .collect();

    let gga_payloads: Vec<Payload> = dataset
        .iter()
        .map(|cart| Payload::new(cart.clone(), GGA))
        .collect();

    let mut results: HashMap<usize, BenchmarkMetrics> = sample_sizes
        .iter()
        .copied()
        .map(|size| (size, BenchmarkMetrics::from_size(size)))
        .collect();

    eprintln!("Running benchmark with {sample_count} cart samples...");

    let logger = LoggerThread::new(total_iterations);
    let handle = logger.spawn()?;

    for (size, payload) in sample_sizes.iter().zip(ffd_payloads.into_iter()) {
        let result = Solver::new(payload).execute();
        results.get_mut(size).unwrap().ffd_results.push(result);
        logger.update()
    }

    for (size, payload) in sample_sizes.iter().zip(gga_payloads.into_iter()) {
        let result = Solver::new(payload).execute();
        results.get_mut(size).unwrap().gga_results.push(result);
        logger.update()
    }

    logger.stop();
    handle.join().expect("Logger thread failed to join.");

    let mut results: Vec<BenchmarkMetrics> = results.into_values().collect();
    results.sort_unstable_by(|a, b| a.input_size.cmp(&b.input_size));

    Ok(results)
}

#[derive(Default)]
pub struct BenchmarkMetrics {
    pub input_size: usize,
    pub ffd_results: Vec<ExecutionResult>,
    pub gga_results: Vec<ExecutionResult>,
}

impl BenchmarkMetrics {
    pub fn from_size(input_size: usize) -> Self {
        Self {
            input_size,
            ..Default::default()
        }
    }
}

pub struct LoggerThread {
    stop: Arc<AtomicBool>,
    current_iteration: Arc<AtomicUsize>,
    total_iterations: usize,
}

impl LoggerThread {
    pub fn stop(&self) {
        self.stop.store(true, Relaxed);
    }

    pub fn update(&self) {
        self.current_iteration.fetch_add(1, Relaxed);
    }

    pub fn new(total_iterations: usize) -> Self {
        Self {
            stop: Arc::new(AtomicBool::new(false)),
            current_iteration: Arc::new(AtomicUsize::new(0)),
            total_iterations,
        }
    }

    pub fn spawn(&self) -> io::Result<JoinHandle<()>> {
        let stop_flag = Arc::clone(&self.stop);
        let iteration = Arc::clone(&self.current_iteration);
        let total_iterations = self.total_iterations;

        thread::Builder::new()
            .name("Logger Thread".into())
            .spawn(move || {
                let frames = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
                let mut i: usize = 0;
                let mut last_terminal_width = get_terminal_width();

                while !stop_flag.load(Relaxed) {
                    let current_iteration = iteration.load(Relaxed);
                    let progress = current_iteration as f32 / total_iterations as f32;
                    let percentage = 100.0 * progress;
                    let suffix = format!(
                        "{percentage:.2}% ({}/{total_iterations} iterations)",
                        current_iteration + 1,
                    );
                    let terminal_width = get_terminal_width();

                    let mut handle = stderr().lock();

                    if last_terminal_width != terminal_width {
                        handle.write("\r\u{001b}[2K".as_bytes()).unwrap();
                        last_terminal_width = terminal_width;
                    }

                    i = (i + 1) % frames.len();

                    let prefix = format!("{} Progress: |", frames[i]);
                    let bar_width = min(60, terminal_width - prefix.len() - suffix.len() - 1);
                    let filled_length = (progress * bar_width as f32).ceil() as usize;
                    let msg = format!(
                        "\r\u{001b}[2K{prefix}\u{001b}[1;34;36m{}\u{001b}[0m{}|{suffix}",
                        "█".repeat(filled_length),
                        "-".repeat(bar_width - filled_length)
                    );

                    handle.write(msg.as_bytes()).unwrap();
                    handle.flush().unwrap();
                    thread::sleep(Duration::from_millis(25));
                }

                // clear progress bar when done
                stderr().lock().write("\u{001b}[2K\r".as_bytes()).unwrap();
            })
    }
}

fn get_terminal_width() -> usize {
    match terminal_size::terminal_size() {
        Some((Width(w), _)) => w as usize,
        None => 60,
    }
}

#[cfg(test)]
mod test {
    use crate::benchmarking::functions::run_benchmark;
    use crate::benchmarking::plotter::Plotter;
    use crate::config::config;
    use crate::domain::models::Cart;

    #[test]
    fn test_benchmark_functions() {
        let dataset = config().cart_sizes.iter().copied().map(Cart::random);
        let computed_metrics = run_benchmark(dataset.collect(), 1).unwrap();
        let plt = Plotter::from_source(computed_metrics);

        eprintln!("Plotting occupation ratio graph...");
        plt.plot_occupation_ratio_graph().unwrap();

        eprintln!("Plotting execution times graph...");
        plt.plot_execution_times_graph().unwrap();

        eprintln!("Plotting parcel count graph...");
        plt.plot_parcel_count_graph().unwrap();

        eprintln!("Done.");
    }
}
