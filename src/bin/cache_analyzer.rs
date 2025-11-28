use cache_analyzer::{
    models::{CacheAlgorithm, SimulationConfig},
    runner::SimulationRunner,
};
use clap::Parser;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Cache algorithm simulator - analyze and compare cache performance
#[derive(Parser, Debug)]
#[command(author, version, about = "Cache algorithm simulator - analyze and compare cache performance", long_about = None)]
struct Args {
    /// Directory containing log files
    #[arg(short, long, value_name = "DIR")]
    input_dir: Option<PathBuf>,

    /// Memory size in megabytes  
    #[arg(short, long, default_value = "1")]
    memory_size: u64,

    /// Disk size in megabytes
    #[arg(short, long, default_value = "50")]
    disk_size: u64,

    /// Algorithms to simulate (lru, lfu, lfuda, slru, gdsf)
    /// If not provided, all algorithms will be used
    #[arg(short, long, value_name = "ALGOS", num_args = 1.., value_delimiter = ',')]
    algorithms: Option<Vec<String>>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Determine input directory
    let input_dir = match args.input_dir {
        Some(dir) => dir,
        None => {
            // Create test data if no input directory provided
            ensure_test_data()?;
            PathBuf::from("test_data")
        }
    };

    // Convert memory size and disk size to bytes
    let memory_size_bytes = args.memory_size * 1024 * 1024;
    let disk_size_bytes = args.disk_size * 1024 * 1024;

    // Determine which algorithms to use
    let algorithms = match &args.algorithms {
        Some(alg_names) if !alg_names.is_empty() => {
            let mut selected_algorithms = Vec::new();
            for name in alg_names {
                match name.to_lowercase().as_str() {
                    "lru" => selected_algorithms.push(CacheAlgorithm::Lru),
                    "lfu" => selected_algorithms.push(CacheAlgorithm::Lfu),
                    "lfuda" => selected_algorithms.push(CacheAlgorithm::Lfuda),
                    "slru" => selected_algorithms.push(CacheAlgorithm::Slru),
                    "gdsf" => selected_algorithms.push(CacheAlgorithm::Gdsf),
                    _ => println!("Warning: Unknown algorithm '{name}', skipping"),
                }
            }
            if selected_algorithms.is_empty() {
                println!("No valid algorithms selected, using all available algorithms");
                CacheAlgorithm::all()
            } else {
                selected_algorithms
            }
        }
        _ => {
            // None or empty vector - use all algorithms
            CacheAlgorithm::all()
        }
    };

    println!("Cache Analyzer");
    println!("==============");
    println!("Input directory: {}", input_dir.display());
    println!("Memory size: {} MB", args.memory_size);
    println!("Disk size: {} MB", args.disk_size);
    println!(
        "Algorithms: {:?}",
        algorithms.iter().map(|a| a.as_str()).collect::<Vec<_>>()
    );
    println!();

    // Create simulation configuration
    let config = SimulationConfig {
        input_dir,
        memory_size: memory_size_bytes as usize,
        disk_size: disk_size_bytes as usize,
        algorithms,
    };

    // Create and run the simulation
    let runner = SimulationRunner::new(config);
    match runner.run() {
        Ok(result) => {
            println!("\nSimulation completed in {:.2?}", result.duration);
            println!("Total requests: {}", result.total_requests);
            println!(
                "Total bytes: {} ({:.2} MB)",
                result.total_bytes,
                result.total_bytes as f64 / (1024.0 * 1024.0)
            );

            println!("\nResults by Algorithm:");
            println!(
                "{:5} {:10} {:10} {:15} {:15}",
                "Algo", "Hit Rate", "Byte HR", "Hits/Misses", "Hit Bytes/Miss Bytes"
            );

            for (algorithm, stats) in &result.algorithm_stats {
                println!(
                    "{:5} {:9.2}% {:9.2}% {:7}/{:7} {:10}/{:10}",
                    algorithm.as_str(),
                    stats.hit_rate(),
                    stats.byte_hit_rate(),
                    stats.hits,
                    stats.misses,
                    stats.bytes_hit,
                    stats.bytes_miss
                );
            }

            Ok(())
        }
        Err(e) => {
            eprintln!("Simulation failed: {e}");
            std::process::exit(1);
        }
    }
}

/// Ensure test data exists for simulation
fn ensure_test_data() -> Result<(), Box<dyn std::error::Error>> {
    let test_data_dir = PathBuf::from("test_data");
    let test_file = test_data_dir.join("requests.csv");

    // Check if test data already exists
    if test_file.exists() {
        return Ok(());
    }

    // Create test data directory if it doesn't exist
    std::fs::create_dir_all(&test_data_dir)?;

    println!("Creating test data...");

    let mut file = File::create(&test_file)?;

    // Write header
    writeln!(file, "timestamp,key,size,ttl")?;

    let start_time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

    // Generate 1000 sample requests with realistic patterns
    for i in 0..1000 {
        let timestamp = start_time + i * 60; // One request per minute

        // Create object ID with 80/20 distribution (20% of objects get 80% of traffic)
        let object_id = if rand::random::<f64>() < 0.75 {
            // 75% chance of accessing popular objects (top 20%)
            let rank = (rand::random::<f64>() * 200.0).floor() as u32;
            format!("popular_object_{rank}")
        } else if rand::random::<f64>() < zipf_factor(i, 200) {
            // Access based on Zipf distribution for popular items
            let rank = ((rand::random::<f64>() * 200.0).floor()) as u32;
            format!("popular_object_{rank}")
        } else if rand::random::<f64>() < 0.5 {
            // Medium popular objects
            let id = (rand::random::<f64>() * 200.0).floor() as u32 + 200;
            format!("medium_object_{id}")
        } else {
            // Long tail objects
            let id = 2000 + (rand::random::<f64>() * (10000 - 2000) as f64).floor() as u32;
            format!("rare_object_{id}")
        };

        // Object size distribution (more realistic)
        let size = match rand::random::<f64>() {
            x if x < 0.6 => {
                // 60% small objects (1KB - 10KB)
                1024 + (rand::random::<f64>() * 9.0 * 1024.0).floor() as usize
            }
            x if x < 0.85 => {
                // 25% medium objects (10KB - 100KB)
                10_000 + (rand::random::<f64>() * 90_000.0).floor() as usize
            }
            x if x < 0.95 => {
                // 10% large objects (100KB - 1MB)
                100_000 + (rand::random::<f64>() * 900_000.0).floor() as usize
            }
            _ => {
                // 5% very large objects (1MB - 10MB)
                1_000_000 + (rand::random::<f64>() * 9_000_000.0).floor() as usize
            }
        };

        // TTL based on object type and size
        let ttl = match size {
            s if s < 10_000 => {
                // Small objects: 1-60 minutes
                60 + (rand::random::<f64>() * 59.0 * 60.0).floor() as u64
            }
            s if s < 100_000 => {
                // Medium objects: 1-10 hours
                3600 + (rand::random::<f64>() * 9.0 * 3600.0).floor() as u64
            }
            s if s < 1_000_000 => {
                // Large objects: 10-15 hours
                10 * 3600 + (rand::random::<f64>() * 5.0 * 3600.0).floor() as u64
            }
            _ => {
                // Very large objects: 1-24 hours
                3600 + (rand::random::<f64>() * 23.0 * 3600.0).floor() as u64
            }
        };

        writeln!(file, "{timestamp},{object_id},{size},{ttl}")?;

        // Add some duplicate requests for cache hits
        if i % 10 == 0 && i > 0 {
            // Repeat recent request for cache hit simulation
            let recent_timestamp = timestamp + 30;
            let repeat_requests = 1 + (rand::random::<f64>() * 4.0).floor() as u32;
            for j in 0..repeat_requests {
                writeln!(
                    file,
                    "{},{object_id},{size},{ttl}",
                    recent_timestamp + j as u64 * 5
                )?;
            }
        }
    }

    println!("✅ Test data created in {}", test_file.display());
    Ok(())
}

/// Simple Zipf-like distribution factor
fn zipf_factor(index: u64, total: u64) -> f64 {
    let rank = (index % total) + 1;
    1.0 / (rank as f64)
}
