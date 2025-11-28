//! # Core Data Models
//!
//! This module contains the fundamental data structures used throughout the cache
//! simulation system, including request models, algorithm definitions, configuration
//! structures, and result types.
//!
//! ## Key Types
//!
//! - [`Request`] - Represents a single cache request with timestamp, key, size, and TTL
//! - [`CacheAlgorithm`] - Enum of supported cache eviction algorithms
//! - [`SimulationConfig`] - Configuration parameters for simulation runs  
//! - [`SimulationResult`] - Results and metrics from completed simulations
//! - [`AlgorithmStats`] - Performance statistics for individual algorithms
//!
//! ## Usage Example
//!
//! ```rust
//! use cache_analyzer::models::{CacheAlgorithm, SimulationConfig, Request};
//! use std::path::PathBuf;
//! use std::time::SystemTime;
//!
//! // Create a cache request
//! let request = Request::new(
//!     SystemTime::now(),
//!     "user:123".to_string(),
//!     1024, // 1KB
//!     3600  // 1 hour TTL
//! );
//!
//! // Configure a simulation
//! let config = SimulationConfig {
//!     input_dir: PathBuf::from("logs"),
//!     memory_size: 100 * 1024 * 1024, // 100 MB
//!     disk_size: 1000 * 1024 * 1024,  // 1 GB
//!     algorithms: vec![CacheAlgorithm::Lru, CacheAlgorithm::Gdsf],
//! };
//!
//! // Get all available algorithms
//! let all_algos = CacheAlgorithm::all();
//! assert_eq!(all_algos.len(), 5);
//! ```

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// Represents a single cache request with all necessary metadata
///
/// A `Request` captures all the information needed to simulate a cache access,
/// including timing, identity, size, and expiration data.
///
/// # Examples
///
/// ```rust
/// use cache_analyzer::models::Request;
/// use std::time::SystemTime;
///
/// let request = Request::new(
///     SystemTime::now(),
///     "user:profile:123".to_string(),
///     2048, // 2KB object
///     7200  // 2 hour TTL
/// );
///
/// assert_eq!(request.size, 2048);
/// assert_eq!(request.key, "user:profile:123");
/// ```
#[derive(Debug, Clone)]
pub struct Request {
    /// Timestamp when this request occurred
    pub timestamp: SystemTime,
    /// Unique identifier for the cached object
    pub key: String,
    /// Size of the object in bytes
    pub size: usize,
    /// Time-to-live in seconds (0 means no expiration)
    #[allow(dead_code)]
    pub ttl: u64,
}

impl Request {
    /// Creates a new cache request
    ///
    /// # Arguments
    ///
    /// * `timestamp` - When the request occurred
    /// * `key` - Unique identifier for the object
    /// * `size` - Object size in bytes
    /// * `ttl` - Time-to-live in seconds (0 for no expiration)
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::models::Request;
    /// use std::time::SystemTime;
    ///
    /// let req = Request::new(
    ///     SystemTime::now(),
    ///     "api:response:abc".to_string(),
    ///     512,  // 512 bytes
    ///     3600  // 1 hour
    /// );
    /// ```
    pub fn new(timestamp: SystemTime, key: String, size: usize, ttl: u64) -> Self {
        Self {
            timestamp,
            key,
            size,
            ttl,
        }
    }
}

/// Cache eviction algorithms supported for simulation
///
/// This enum represents the different cache eviction strategies available through
/// the underlying [cache-rs](https://crates.io/crates/cache-rs) library. Each algorithm
/// has different performance characteristics and use cases.
///
/// ## Algorithm Descriptions
///
/// - **LRU**: Least Recently Used - Evicts the least recently accessed item
/// - **LFU**: Least Frequently Used - Evicts the least frequently accessed item  
/// - **LFUDA**: LFU with Dynamic Aging - LFU with aging to handle temporal shifts
/// - **SLRU**: Segmented LRU - Two-segment LRU providing better scan resistance
/// - **GDSF**: Greedy Dual Size Frequency - Considers both size and frequency
///
/// ## Performance Characteristics
///
/// Based on benchmarks from the cache-rs library:
/// - LRU: ~887ns per operation (fastest)
/// - SLRU: ~983ns per operation  
/// - GDSF: ~7.5µs per operation
/// - LFUDA: ~20.5µs per operation
/// - LFU: ~22.7µs per operation
///
/// # Examples
///
/// ```rust
/// use cache_analyzer::models::CacheAlgorithm;
///
/// // Get all available algorithms
/// let algorithms = CacheAlgorithm::all();
/// assert_eq!(algorithms.len(), 5);
///
/// // Convert to string representation
/// assert_eq!(CacheAlgorithm::Lru.as_str(), "LRU");
/// assert_eq!(CacheAlgorithm::Gdsf.as_str(), "GDSF");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CacheAlgorithm {
    /// Least Recently Used - simple and widely adopted
    Lru,
    /// Segmented LRU - better scan resistance than pure LRU  
    Slru,
    /// Least Frequently Used - frequency-based eviction
    Lfu,
    /// LFU with Dynamic Aging - handles temporal locality shifts
    Lfuda,
    /// Greedy Dual Size Frequency - size and frequency aware
    Gdsf,
}

impl CacheAlgorithm {
    /// Returns the string representation of the algorithm name
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::models::CacheAlgorithm;
    ///
    /// assert_eq!(CacheAlgorithm::Lru.as_str(), "LRU");
    /// assert_eq!(CacheAlgorithm::Lfuda.as_str(), "LFUDA");
    /// ```
    pub fn as_str(&self) -> &'static str {
        match self {
            CacheAlgorithm::Lru => "LRU",
            CacheAlgorithm::Slru => "SLRU",
            CacheAlgorithm::Lfu => "LFU",
            CacheAlgorithm::Lfuda => "LFUDA",
            CacheAlgorithm::Gdsf => "GDSF",
        }
    }

    /// Returns all available cache algorithms
    ///
    /// Useful for iterating over all supported algorithms or for UI/CLI
    /// applications that need to present all options.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::models::CacheAlgorithm;
    ///
    /// let all_algorithms = CacheAlgorithm::all();
    /// assert_eq!(all_algorithms.len(), 5);
    ///
    /// // Print all algorithm names
    /// for algo in all_algorithms {
    ///     println!("Supports: {}", algo.as_str());
    /// }
    /// ```
    pub fn all() -> Vec<CacheAlgorithm> {
        vec![
            CacheAlgorithm::Lru,
            CacheAlgorithm::Slru,
            CacheAlgorithm::Lfu,
            CacheAlgorithm::Lfuda,
            CacheAlgorithm::Gdsf,
        ]
    }
}

/// Configuration parameters for a cache simulation run
///
/// `SimulationConfig` specifies all the parameters needed to run a cache simulation,
/// including input data location, cache sizes, and which algorithms to test.
///
/// # Examples
///
/// ```rust
/// use cache_analyzer::models::{SimulationConfig, CacheAlgorithm};
/// use std::path::PathBuf;
///
/// let config = SimulationConfig {
///     input_dir: PathBuf::from("traffic_logs"),
///     memory_size: 100 * 1024 * 1024,  // 100 MB memory cache
///     disk_size: 1000 * 1024 * 1024,   // 1 GB disk cache  
///     algorithms: vec![CacheAlgorithm::Lru, CacheAlgorithm::Gdsf],
/// };
///
/// println!("Testing {} algorithms", config.algorithms.len());
/// ```
#[derive(Debug, Clone)]
pub struct SimulationConfig {
    /// Directory containing input log files to process
    pub input_dir: PathBuf,
    /// Memory cache size in bytes
    pub memory_size: usize,
    /// Disk cache size in bytes (currently unused but reserved for future use)
    #[allow(dead_code)]
    pub disk_size: usize,
    /// List of cache algorithms to simulate and compare
    pub algorithms: Vec<CacheAlgorithm>,
}

/// Results and metrics from a completed cache simulation
///
/// `SimulationResult` contains all the performance data and statistics
/// collected during a simulation run, including per-algorithm metrics
/// and overall simulation metadata.
///
/// # Examples
///
/// ```rust
/// use cache_analyzer::models::{SimulationResult, AlgorithmStats, CacheAlgorithm};
/// use std::collections::HashMap;
/// use std::time::Duration;
///
/// # let mut algorithm_stats = HashMap::new();
/// # algorithm_stats.insert(CacheAlgorithm::Lru, AlgorithmStats::default());
/// let result = SimulationResult {
///     algorithm_stats,
///     total_requests: 1000,
///     total_bytes: 50 * 1024 * 1024,  // 50 MB
///     duration: Duration::from_secs(30),
/// };
///
/// println!("Processed {} requests in {:?}", result.total_requests, result.duration);
/// ```
#[derive(Debug)]
pub struct SimulationResult {
    /// Performance statistics for each tested algorithm
    #[allow(dead_code)]
    pub algorithm_stats: HashMap<CacheAlgorithm, AlgorithmStats>,
    /// Total number of cache requests processed
    pub total_requests: usize,
    /// Total bytes worth of data requested
    pub total_bytes: usize,
    /// Wall-clock time taken to complete the simulation
    pub duration: Duration,
}

/// Performance statistics for a single cache algorithm
///
/// `AlgorithmStats` tracks all the key performance metrics for a cache algorithm
/// during simulation, including hit/miss ratios and byte-level statistics.
///
/// # Examples
///
/// ```rust
/// use cache_analyzer::models::AlgorithmStats;
///
/// let mut stats = AlgorithmStats::new();
/// stats.hits = 800;
/// stats.misses = 200;
/// stats.bytes_hit = 40 * 1024 * 1024;   // 40 MB served from cache
/// stats.bytes_miss = 10 * 1024 * 1024;  // 10 MB cache misses
///
/// let hit_rate = stats.hit_rate();
/// let byte_hit_rate = stats.byte_hit_rate();
///
/// println!("Hit rate: {:.2}% (by count)", hit_rate * 100.0);
/// println!("Byte hit rate: {:.2}% (by volume)", byte_hit_rate * 100.0);
/// ```
#[derive(Debug, Default, Clone)]
pub struct AlgorithmStats {
    /// Number of cache hits (successful lookups)
    pub hits: usize,
    /// Number of cache misses (failed lookups)
    pub misses: usize,
    /// Total bytes served successfully from cache
    pub bytes_hit: usize,
    /// Total bytes that resulted in cache misses (had to be fetched from backend)
    pub bytes_miss: usize,
}

impl AlgorithmStats {
    /// Creates a new empty statistics collector
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::models::AlgorithmStats;
    ///
    /// let stats = AlgorithmStats::new();
    /// assert_eq!(stats.hits, 0);
    /// assert_eq!(stats.misses, 0);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Calculates the cache hit rate as a percentage (0.0 to 100.0)
    ///
    /// Hit rate is the percentage of requests that were successfully served
    /// from the cache without needing to fetch from the backend.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::models::AlgorithmStats;
    ///
    /// let mut stats = AlgorithmStats::new();
    /// stats.hits = 80;
    /// stats.misses = 20;
    ///
    /// assert_eq!(stats.hit_rate(), 80.0);
    /// ```
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total > 0 {
            (self.hits as f64 / total as f64) * 100.0
        } else {
            0.0
        }
    }

    /// Calculates the byte hit rate as a percentage (0.0 to 100.0)
    ///
    /// Byte hit rate is the percentage of total bytes that were successfully
    /// served from cache. This can differ from request hit rate when objects
    /// have different sizes.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::models::AlgorithmStats;
    ///
    /// let mut stats = AlgorithmStats::new();
    /// stats.bytes_hit = 8 * 1024 * 1024;  // 8 MB from cache
    /// stats.bytes_miss = 2 * 1024 * 1024; // 2 MB from backend
    ///
    /// assert_eq!(stats.byte_hit_rate(), 80.0);
    /// ```
    pub fn byte_hit_rate(&self) -> f64 {
        let total = self.bytes_hit + self.bytes_miss;
        if total > 0 {
            (self.bytes_hit as f64 / total as f64) * 100.0
        } else {
            0.0
        }
    }
}
