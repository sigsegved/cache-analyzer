//! # Statistics Collection and Reporting
//!
//! This module provides functionality for collecting and analyzing performance
//! statistics during cache simulations. It tracks hits, misses, and byte-level
//! metrics for each cache algorithm being tested.
//!
//! ## Key Components
//!
//! - [`SimulationStats`] - Main statistics collector that aggregates data across algorithms
//!
//! ## Usage Example
//!
//! ```rust
//! use cache_analyzer::stats::SimulationStats;
//! use cache_analyzer::models::CacheAlgorithm;
//! use std::time::Duration;
//!
//! let algorithms = vec![CacheAlgorithm::Lru, CacheAlgorithm::Lfu];
//! let mut stats = SimulationStats::new(&algorithms);
//!
//! // Record some cache activity
//! stats.record_hit(CacheAlgorithm::Lru, 1024);    // 1KB hit
//! stats.record_miss(CacheAlgorithm::Lru, 2048);   // 2KB miss
//! stats.record_request(3072);  // Total request size
//!
//! // Generate final report
//! let results = stats.result(Duration::from_secs(30));
//! println!("Simulation completed: {} total requests", results.total_requests);
//! ```

use crate::models::{AlgorithmStats, CacheAlgorithm, SimulationResult};
use std::collections::HashMap;

/// Collects and manages performance statistics during cache simulation
///
/// `SimulationStats` is the main statistics aggregator that tracks performance
/// metrics for multiple cache algorithms simultaneously. It provides methods to
/// record cache events and generate final simulation results.
///
/// # Examples
///
/// ```rust
/// use cache_analyzer::stats::SimulationStats;
/// use cache_analyzer::models::CacheAlgorithm;
/// use std::time::Duration;
///
/// let algorithms = vec![CacheAlgorithm::Lru, CacheAlgorithm::Gdsf];
/// let mut stats = SimulationStats::new(&algorithms);
///
/// // Simulate some cache activity
/// stats.record_hit(CacheAlgorithm::Lru, 1024);
/// stats.record_miss(CacheAlgorithm::Lru, 512);
/// stats.record_request(1536); // Total size of both requests
///
/// let results = stats.result(Duration::from_secs(10));
/// assert_eq!(results.total_requests, 1);
/// ```
pub struct SimulationStats {
    /// Performance statistics for each algorithm being tested
    algorithm_stats: HashMap<CacheAlgorithm, AlgorithmStats>,
    /// Total number of cache requests processed
    total_requests: usize,
    /// Total bytes worth of data requested
    total_bytes: usize,
}

impl SimulationStats {
    /// Creates a new statistics collector for the specified algorithms
    ///
    /// Initializes empty statistics tracking for each algorithm that will
    /// be tested during the simulation.
    ///
    /// # Arguments
    ///
    /// * `algorithms` - Slice of algorithms to track statistics for
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::stats::SimulationStats;
    /// use cache_analyzer::models::CacheAlgorithm;
    ///
    /// let algorithms = vec![CacheAlgorithm::Lru, CacheAlgorithm::Lfu];
    /// let stats = SimulationStats::new(&algorithms);
    /// ```
    pub fn new(algorithms: &[CacheAlgorithm]) -> Self {
        let mut algorithm_stats = HashMap::new();
        for &algo in algorithms {
            algorithm_stats.insert(algo, AlgorithmStats::new());
        }

        Self {
            algorithm_stats,
            total_requests: 0,
            total_bytes: 0,
        }
    }

    /// Records a cache hit for the specified algorithm
    ///
    /// Updates both the hit count and the bytes served from cache
    /// for the given algorithm.
    ///
    /// # Arguments
    ///
    /// * `algorithm` - The cache algorithm that produced the hit
    /// * `size` - Size in bytes of the object that was hit
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::stats::SimulationStats;
    /// use cache_analyzer::models::CacheAlgorithm;
    ///
    /// let mut stats = SimulationStats::new(&[CacheAlgorithm::Lru]);
    /// stats.record_hit(CacheAlgorithm::Lru, 2048); // 2KB cache hit
    /// ```
    pub fn record_hit(&mut self, algorithm: CacheAlgorithm, size: usize) {
        if let Some(stats) = self.algorithm_stats.get_mut(&algorithm) {
            stats.hits += 1;
            stats.bytes_hit += size;
        }
    }

    /// Records a cache miss for the specified algorithm  
    ///
    /// Updates both the miss count and the bytes that had to be fetched
    /// from the backend for the given algorithm.
    ///
    /// # Arguments
    ///
    /// * `algorithm` - The cache algorithm that produced the miss
    /// * `size` - Size in bytes of the object that was missed
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::stats::SimulationStats;
    /// use cache_analyzer::models::CacheAlgorithm;
    ///
    /// let mut stats = SimulationStats::new(&[CacheAlgorithm::Lru]);
    /// stats.record_miss(CacheAlgorithm::Lru, 4096); // 4KB cache miss
    /// ```
    pub fn record_miss(&mut self, algorithm: CacheAlgorithm, size: usize) {
        if let Some(stats) = self.algorithm_stats.get_mut(&algorithm) {
            stats.misses += 1;
            stats.bytes_miss += size;
        }
    }

    /// Records a request to increment total counters
    ///
    /// This should be called once per request to track overall simulation
    /// volume, regardless of whether it resulted in hits or misses.
    ///
    /// # Arguments
    ///
    /// * `size` - Total size in bytes of the request
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::stats::SimulationStats;
    /// use cache_analyzer::models::CacheAlgorithm;
    ///
    /// let mut stats = SimulationStats::new(&[CacheAlgorithm::Lru]);
    /// stats.record_request(1024); // Track 1KB request
    /// ```
    pub fn record_request(&mut self, size: usize) {
        self.total_requests += 1;
        self.total_bytes += size;
    }

    /// Generates the final simulation result with timing information
    ///
    /// Creates a [`SimulationResult`] containing all collected statistics
    /// and the provided duration information.
    ///
    /// # Arguments
    ///
    /// * `duration` - Wall-clock time taken for the simulation
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::stats::SimulationStats;
    /// use cache_analyzer::models::CacheAlgorithm;
    /// use std::time::Duration;
    ///
    /// let stats = SimulationStats::new(&[CacheAlgorithm::Lru]);
    /// let result = stats.result(Duration::from_secs(30));
    /// assert_eq!(result.duration, Duration::from_secs(30));
    /// ```
    pub fn result(&self, duration: std::time::Duration) -> SimulationResult {
        SimulationResult {
            algorithm_stats: self.algorithm_stats.clone(),
            total_requests: self.total_requests,
            total_bytes: self.total_bytes,
            duration,
        }
    }

    /// Prints a formatted summary report of the simulation results
    ///
    /// Outputs a comprehensive table showing hit rates, byte statistics,
    /// and performance metrics for each algorithm tested.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::stats::SimulationStats;
    /// use cache_analyzer::models::CacheAlgorithm;
    ///
    /// let mut stats = SimulationStats::new(&[CacheAlgorithm::Lru]);
    /// stats.record_hit(CacheAlgorithm::Lru, 1024);
    /// stats.record_request(1024);
    ///
    /// // This will print a formatted report to stdout
    /// stats.print_summary();
    /// ```
    pub fn print_summary(&self) {
        println!("\nCache Simulation Summary");
        println!("======================");
        println!("Total requests: {}", self.total_requests);
        println!(
            "Total bytes: {} ({:.2} MB)",
            self.total_bytes,
            self.total_bytes as f64 / (1024.0 * 1024.0)
        );

        println!("\nResults by Algorithm:");
        println!(
            "{:5} {:10} {:10} {:15} {:15}",
            "Algo", "Hit Rate", "Byte HR", "Hits/Misses", "Hit Bytes/Miss Bytes"
        );

        for (algo, stats) in &self.algorithm_stats {
            println!(
                "{:5} {:9.2}% {:9.2}% {:7}/{:7} {:10}/{:10}",
                algo.as_str(),
                stats.hit_rate(),
                stats.byte_hit_rate(),
                stats.hits,
                stats.misses,
                stats.bytes_hit,
                stats.bytes_miss
            );
        }
    }
}
