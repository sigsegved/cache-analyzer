//! Simulation runner for cache algorithms
//!
//! This module provides functionality to run simulations with multiple
//! cache algorithms in parallel on the same input data.

use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::time::Instant;

use crate::input::LogReader;
use crate::models::{CacheAlgorithm, SimulationConfig, SimulationResult};
use crate::stats::SimulationStats;
use cache_rs::GdsfCache;
use cache_rs::LfuCache;
use cache_rs::LfudaCache;
use cache_rs::LruCache;
use cache_rs::SlruCache;

/// Trait for abstracting over different cache implementations
trait CacheSimulator {
    fn get(&mut self, key: String) -> bool;
    fn put(&mut self, key: String, value: u32, size: usize) -> bool;
}

// Implement CacheSimulator for LRU cache
impl CacheSimulator for LruCache<String, u32> {
    fn get(&mut self, key: String) -> bool {
        self.get(&key).is_some()
    }

    fn put(&mut self, key: String, value: u32, _size: usize) -> bool {
        // For LRU, we don't use size directly
        self.put(key, value).is_some()
    }
}

// Implement CacheSimulator for LFU cache
impl CacheSimulator for LfuCache<String, u32> {
    fn get(&mut self, key: String) -> bool {
        self.get(&key).is_some()
    }

    fn put(&mut self, key: String, value: u32, _size: usize) -> bool {
        // For LFU, we don't use size directly
        self.put(key, value).is_some()
    }
}

// Implement CacheSimulator for LFUDA cache
impl CacheSimulator for LfudaCache<String, u32> {
    fn get(&mut self, key: String) -> bool {
        self.get(&key).is_some()
    }

    fn put(&mut self, key: String, value: u32, _size: usize) -> bool {
        // For LFUDA, we don't use size directly
        self.put(key, value).is_some()
    }
}

// Implement CacheSimulator for SLRU cache
impl CacheSimulator for SlruCache<String, u32> {
    fn get(&mut self, key: String) -> bool {
        self.get(&key).is_some()
    }

    fn put(&mut self, key: String, value: u32, _size: usize) -> bool {
        // For SLRU, we don't use size directly
        self.put(key, value).is_some()
    }
}

// Implement CacheSimulator for GDSF cache
impl CacheSimulator for GdsfCache<String, u32> {
    fn get(&mut self, key: String) -> bool {
        self.get(&key).is_some()
    }

    fn put(&mut self, key: String, value: u32, size: usize) -> bool {
        // Ensure size is at least 1 for GDSF
        let safe_size = size.max(1) as u64;
        // GDSF uses size
        self.put(key, value, safe_size).is_some()
    }
}

/// Cache factory for creating different cache types
struct CacheFactory;

impl CacheFactory {
    /// Create a new cache instance based on the algorithm, capacity, and memory size
    fn create_cache(
        algorithm: CacheAlgorithm,
        capacity: usize,
        _memory_size_bytes: usize,
    ) -> Box<dyn CacheSimulator> {
        let capacity = NonZeroUsize::new(capacity).unwrap_or(NonZeroUsize::new(1).unwrap());

        match algorithm {
            CacheAlgorithm::Lru => Box::new(LruCache::<String, u32>::new(capacity)),
            CacheAlgorithm::Slru => {
                // For SLRU, we need to specify the protected segment size
                // Here we use 2/3 of capacity for protected segment
                let protected_capacity = NonZeroUsize::new(capacity.get() * 2 / 3)
                    .unwrap_or(NonZeroUsize::new(1).unwrap());
                Box::new(SlruCache::<String, u32>::new(capacity, protected_capacity))
            }
            CacheAlgorithm::Lfu => Box::new(LfuCache::<String, u32>::new(capacity)),
            CacheAlgorithm::Lfuda => Box::new(LfudaCache::<String, u32>::new(capacity)),
            CacheAlgorithm::Gdsf => {
                // For GDSF, we'll still use object count but scale our capacity
                // to better represent the memory-based constraint
                // We'll provide a larger capacity since GDSF accounts for size
                // First extract the value from NonZeroUsize, multiply it, then create a new NonZeroUsize
                let scaled_capacity = capacity.get() * 10;
                let gdsf_capacity =
                    NonZeroUsize::new(scaled_capacity).unwrap_or(NonZeroUsize::new(1).unwrap());
                Box::new(GdsfCache::<String, u32>::new(gdsf_capacity))
            }
        }
    }
}

/// Runner for cache simulations
pub struct SimulationRunner {
    config: SimulationConfig,
}

impl SimulationRunner {
    /// Create a new simulation runner
    pub fn new(config: SimulationConfig) -> Self {
        Self { config }
    }

    /// Run the simulation
    pub fn run(&self) -> Result<SimulationResult, String> {
        // Parse input files
        let log_reader = LogReader::new(&self.config.input_dir);
        let requests = match log_reader.parse_all_files() {
            Ok(reqs) => reqs,
            Err(err) => return Err(format!("Failed to parse log files: {err:?}")),
        };

        if requests.is_empty() {
            return Err("No requests found in log files".to_string());
        }

        // Calculate statistics about the dataset
        // Map of key -> (size, count)
        let mut unique_objects: HashMap<String, (usize, u64)> = HashMap::new();

        for req in &requests {
            // Track unique objects with their sizes and access counts
            unique_objects
                .entry(req.key.clone())
                .and_modify(|(_, count)| {
                    *count += 1;
                })
                .or_insert((req.size, 1));
        }

        // Calculate average object size across unique objects (not requests)
        let avg_object_size = if !unique_objects.is_empty() {
            // Calculate weighted average size
            unique_objects
                .values()
                .map(|(size, _)| *size)
                .sum::<usize>()
                / unique_objects.len()
        } else {
            1024 // Default to 1KB if no objects
        };

        // Calculate request count per object
        let avg_requests_per_object = if !unique_objects.is_empty() {
            requests.len() as f64 / unique_objects.len() as f64
        } else {
            1.0
        };

        // Calculate total size of actual data objects (for reporting only)
        let total_unique_size: usize = unique_objects.values().map(|(size, _)| *size).sum();

        // Estimate memory overhead per cache entry (not the actual data size)
        // This includes key storage, metadata, pointers, etc.
        const BYTES_PER_CACHE_ENTRY: usize = 64; // A reasonable estimate for cache metadata

        // Calculate capacities based on both memory and disk constraints
        let memory_capacity = self.config.memory_size / BYTES_PER_CACHE_ENTRY;

        // For disk capacity, we need to find how many objects will fit within disk_size
        // Sort objects by size (for reporting)
        let mut sorted_objects: Vec<(String, (usize, u64))> = unique_objects
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        sorted_objects.sort_by(|a, b| a.1 .0.cmp(&b.1 .0));

        // Calculate how many objects fit on disk with greedy approach
        let mut used_disk = 0;
        let mut disk_capacity = 0;
        let disk_size_bytes = self.config.disk_size * 1024 * 1024; // Convert MB to bytes

        for (_, (size, _)) in &sorted_objects {
            if used_disk + size <= disk_size_bytes {
                used_disk += size;
                disk_capacity += 1;
            } else {
                break;
            }
        }

        // Take the minimum of both constraints
        let capacity = if disk_size_bytes < usize::MAX {
            std::cmp::min(memory_capacity, disk_capacity)
        } else {
            memory_capacity
        };

        println!("Dataset statistics:");
        println!("  Total requests: {}", requests.len());
        println!("  Unique objects: {}", unique_objects.len());
        println!("  Avg requests per object: {avg_requests_per_object:.2}");
        println!("  Avg object size: {avg_object_size} bytes");
        println!(
            "  Total unique objects size: {} bytes ({:.2} MB)",
            total_unique_size,
            total_unique_size as f64 / (1024.0 * 1024.0)
        );
        println!(
            "  Memory capacity: {} bytes ({} MB)",
            self.config.memory_size,
            self.config.memory_size / (1024 * 1024)
        );
        println!("  Disk capacity: {} MB", self.config.disk_size);
        println!("  Estimated bytes per cache entry: {BYTES_PER_CACHE_ENTRY} bytes");
        println!("  Max objects in memory: {memory_capacity}");
        println!(
            "  Max objects on disk: {}",
            if disk_size_bytes < usize::MAX {
                disk_capacity
            } else {
                unique_objects.len()
            }
        );
        println!("Simulating with capacity: {capacity} objects");

        // Create caches for each algorithm
        let mut caches: HashMap<CacheAlgorithm, Box<dyn CacheSimulator>> = HashMap::new();
        for &algo in &self.config.algorithms {
            caches.insert(
                algo,
                CacheFactory::create_cache(algo, capacity, self.config.memory_size),
            );
        }

        // Set up statistics
        let mut stats = SimulationStats::new(&self.config.algorithms);

        // Start timing
        let start_time = Instant::now();

        // Process requests
        for request in &requests {
            // Record the request
            stats.record_request(request.size);

            // Process the request for each algorithm
            for &algo in &self.config.algorithms {
                if let Some(cache) = caches.get_mut(&algo) {
                    // Try to get from cache
                    if cache.get(request.key.clone()) {
                        // Cache hit
                        stats.record_hit(algo, request.size);
                    } else {
                        // Cache miss, add to cache
                        stats.record_miss(algo, request.size);

                        // We use a dummy value (1) since we're only tracking hits/misses
                        cache.put(request.key.clone(), 1, request.size);
                    }
                }
            }
        }

        // Calculate duration
        let duration = start_time.elapsed();

        // Print summary
        stats.print_summary();

        Ok(stats.result(duration))
    }
}
