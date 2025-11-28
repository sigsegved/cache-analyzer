//! # Cache Analyzer
//!
//! A powerful and flexible tool for simulating, benchmarking, and comparing different
//! cache eviction algorithms with realistic traffic patterns. Built on top of the
//! high-performance [cache-rs](https://crates.io/crates/cache-rs) library.
//!
//! ## Quick Start
//!
//! ```rust
//! use cache_analyzer::{
//!     models::{CacheAlgorithm, SimulationConfig},
//!     runner::SimulationRunner,
//! };
//! use std::path::PathBuf;
//!
//! // Configure simulation
//! let config = SimulationConfig {
//!     input_dir: PathBuf::from("traffic_logs"),
//!     memory_size: 100 * 1024 * 1024, // 100 MB
//!     disk_size: 1000 * 1024 * 1024,  // 1 GB  
//!     algorithms: vec![CacheAlgorithm::Lru, CacheAlgorithm::Lfu],
//! };
//!
//! // Run simulation (this example won't actually run in doc tests)
//! # /*
//! let runner = SimulationRunner::new(config);
//! let results = runner.run().expect("Simulation failed");
//!
//! // Analyze results
//! for (algorithm, result) in results {
//!     println!("{}: {:.2}% hit rate",
//!         algorithm.as_str(),
//!         result.hit_rate() * 100.0
//!     );
//! }
//! # */
//! ```
//!
//! ## Features
//!
//! - **Multiple Cache Algorithms**: LRU, LFU, LFUDA, SLRU, GDSF
//! - **Realistic Traffic Generation**: Configurable request patterns  
//! - **High Performance**: Built on optimized [cache-rs](https://crates.io/crates/cache-rs)
//! - **Comprehensive Analytics**: Detailed performance metrics
//! - **Parallel Processing**: Multi-threaded simulations
//!
//! ## Modules
//!
//! - [`models`] - Core data structures and configuration
//! - [`runner`] - Simulation execution engine
//! - [`generator`] - Traffic pattern generation
//! - [`input`] - Log file parsing and input handling
//! - [`stats`] - Statistics collection and analysis
//!
//! ## Cache Algorithms Supported
//!
//! This library supports simulation of multiple cache eviction algorithms via the
//! [cache-rs](https://crates.io/crates/cache-rs) library:
//!
//! - **LRU** (Least Recently Used) - Simple, widely used
//! - **LFU** (Least Frequently Used) - Frequency-based eviction
//! - **LFUDA** (LFU with Dynamic Aging) - LFU with aging mechanism  
//! - **SLRU** (Segmented LRU) - Two-segment LRU with scan resistance
//! - **GDSF** (Greedy Dual Size Frequency) - Size and frequency aware
//!
//! ## Performance Characteristics
//!
//! The underlying cache-rs implementations provide excellent performance:
//!
//! - **LRU**: ~887ns per operation
//! - **SLRU**: ~983ns per operation
//! - **GDSF**: ~7.5µs per operation
//! - **LFUDA**: ~20.5µs per operation  
//! - **LFU**: ~22.7µs per operation
//!
//! ## Thread Safety
//!
//! The cache implementations are not thread-safe by design for maximum performance.
//! For concurrent access, wrap caches with `std::sync::Mutex` or `std::sync::RwLock`.

pub mod generator;
pub mod input;
pub mod models;
pub mod runner;
pub mod stats;

#[cfg(test)]
mod tests {
    use super::*;
    use models::{AlgorithmStats, CacheAlgorithm, Request, SimulationConfig};
    use stats::SimulationStats;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    #[test]
    fn test_algorithm_names() {
        assert_eq!(CacheAlgorithm::Lru.as_str(), "LRU");
        assert_eq!(CacheAlgorithm::Lfu.as_str(), "LFU");
        assert_eq!(CacheAlgorithm::Lfuda.as_str(), "LFUDA");
        assert_eq!(CacheAlgorithm::Slru.as_str(), "SLRU");
        assert_eq!(CacheAlgorithm::Gdsf.as_str(), "GDSF");
    }

    #[test]
    fn test_all_algorithms() {
        let all = CacheAlgorithm::all();
        assert_eq!(all.len(), 5);
        assert!(all.contains(&CacheAlgorithm::Lru));
        assert!(all.contains(&CacheAlgorithm::Lfu));
        assert!(all.contains(&CacheAlgorithm::Lfuda));
        assert!(all.contains(&CacheAlgorithm::Slru));
        assert!(all.contains(&CacheAlgorithm::Gdsf));
    }

    #[test]
    fn test_request_creation() {
        let timestamp = SystemTime::now();
        let request = Request::new(timestamp, "test-key".to_string(), 1024, 3600);

        assert_eq!(request.key, "test-key");
        assert_eq!(request.size, 1024);
        assert_eq!(request.ttl, 3600);
        assert_eq!(request.timestamp, timestamp);
    }

    #[test]
    fn test_algorithm_stats() {
        let mut stats = AlgorithmStats::new();
        assert_eq!(stats.hits, 0);
        assert_eq!(stats.misses, 0);
        assert_eq!(stats.hit_rate(), 0.0);
        assert_eq!(stats.byte_hit_rate(), 0.0);

        stats.hits = 80;
        stats.misses = 20;
        stats.bytes_hit = 8000;
        stats.bytes_miss = 2000;

        assert_eq!(stats.hit_rate(), 80.0);
        assert_eq!(stats.byte_hit_rate(), 80.0);
    }

    #[test]
    fn test_simulation_stats() {
        let algorithms = vec![CacheAlgorithm::Lru, CacheAlgorithm::Lfu];
        let mut stats = SimulationStats::new(&algorithms);

        stats.record_hit(CacheAlgorithm::Lru, 1024);
        stats.record_miss(CacheAlgorithm::Lru, 512);
        stats.record_request(1536);

        let result = stats.result(Duration::from_secs(10));
        assert_eq!(result.total_requests, 1);
        assert_eq!(result.total_bytes, 1536);
        assert_eq!(result.duration, Duration::from_secs(10));
    }

    #[test]
    fn test_simulation_config() {
        let config = SimulationConfig {
            input_dir: PathBuf::from("test_logs"),
            memory_size: 100 * 1024 * 1024, // 100 MB
            disk_size: 1000 * 1024 * 1024,  // 1 GB
            algorithms: vec![CacheAlgorithm::Lru],
        };

        assert_eq!(config.memory_size, 100 * 1024 * 1024);
        assert_eq!(config.algorithms.len(), 1);
        assert_eq!(config.input_dir, PathBuf::from("test_logs"));
    }
}
