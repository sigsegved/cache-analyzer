//! # Input Data Handling
//!
//! This module provides utilities for parsing cache request logs from various file
//! formats including CSV, log files, and text files. It handles the conversion of
//! raw log entries into structured [`Request`] objects for simulation processing.
//!
//! ## Supported Formats
//!
//! The log reader supports files with the following extensions:
//! - `.csv` - Comma-separated values
//! - `.log` - Standard log format
//! - `.txt` - Plain text files
//!
//! ## CSV Format
//!
//! The expected CSV format is:
//! ```text
//! timestamp,key,size,ttl
//! 1609459200,user:123,1024,3600
//! 1609459201,image:abc,2048,7200
//! ```
//!
//! Where:
//! - `timestamp` - Unix timestamp in seconds
//! - `key` - Object identifier/key
//! - `size` - Object size in bytes
//! - `ttl` - Time-to-live in seconds
//!
//! ## Usage Example
//!
//! ```rust,no_run
//! use cache_analyzer::input::LogReader;
//! use std::path::Path;
//!
//! let reader = LogReader::new("traffic_logs");
//! // Get all supported log files
//! let files = reader.get_log_files().expect("Failed to read directory");
//!
//! for file_path in files {
//!     let requests = reader.parse_csv(&file_path).expect("Failed to parse file");
//!     println!("Loaded {} requests from {:?}", requests.len(), file_path);
//! }
//! ```

use crate::models::Request;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

/// Errors that can occur during log file parsing
///
/// Represents various error conditions that may arise when reading
/// and parsing cache request log files.
#[derive(Debug)]
pub enum LogParseError {
    /// I/O errors from file system operations
    #[allow(dead_code)]
    IoError(io::Error),
    /// Parse errors from malformed log entries
    #[allow(dead_code)]
    ParseError(String),
}

impl From<io::Error> for LogParseError {
    fn from(err: io::Error) -> Self {
        LogParseError::IoError(err)
    }
}

/// Handles reading and parsing of cache request logs from files
///
/// `LogReader` provides functionality to discover log files in a directory
/// and parse them into structured [`Request`] objects for simulation processing.
///
/// # Examples
///
/// ```rust
/// use cache_analyzer::input::LogReader;
///
/// let reader = LogReader::new("my_traffic_logs");
/// match reader.get_log_files() {
///     Ok(files) => println!("Found {} log files", files.len()),
///     Err(e) => eprintln!("Error reading directory: {}", e),
/// }
/// ```
pub struct LogReader {
    /// Directory containing the log files to read
    input_dir: PathBuf,
}

impl LogReader {
    /// Creates a new log reader for the specified input directory
    ///
    /// # Arguments
    ///
    /// * `input_dir` - Path to the directory containing log files
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::input::LogReader;
    ///
    /// let reader = LogReader::new("traffic_logs");
    /// let reader2 = LogReader::new(std::path::Path::new("./logs"));
    /// ```
    pub fn new<P: AsRef<Path>>(input_dir: P) -> Self {
        Self {
            input_dir: input_dir.as_ref().to_path_buf(),
        }
    }

    /// Discovers all supported log files in the input directory
    ///
    /// Scans the input directory for files with supported extensions
    /// (`.csv`, `.log`, `.txt`) and returns their paths.
    ///
    /// # Returns
    ///
    /// Returns a `Vec<PathBuf>` containing paths to all discovered log files,
    /// or an `io::Error` if the directory cannot be read.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::input::LogReader;
    ///
    /// let reader = LogReader::new("traffic_logs");
    /// match reader.get_log_files() {
    ///     Ok(files) => {
    ///         println!("Found {} log files:", files.len());
    ///         for file in files {
    ///             println!("  - {:?}", file);
    ///         }
    ///     },
    ///     Err(e) => eprintln!("Error: {}", e),
    /// }
    /// ```
    pub fn get_log_files(&self) -> io::Result<Vec<PathBuf>> {
        let entries = fs::read_dir(&self.input_dir)?;

        let mut log_files = Vec::new();
        for entry in entries {
            let path = entry?.path();
            if path.is_file() {
                // Consider both .log and .csv files
                if let Some(ext) = path.extension() {
                    if ext == "log" || ext == "csv" || ext == "txt" {
                        log_files.push(path);
                    }
                }
            }
        }

        Ok(log_files)
    }

    /// Parses a single CSV/log file into cache requests
    ///
    /// Reads and parses a log file in CSV format, converting each line into
    /// a [`Request`] object. Supports the format: `timestamp,key,size,ttl`
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the log file to parse
    ///
    /// # Returns
    ///
    /// Returns a `Vec<Request>` containing all parsed requests, or a
    /// [`LogParseError`] if the file cannot be read or parsed.
    ///
    /// # Format Details
    ///
    /// - Empty lines and lines starting with `#` are skipped
    /// - Header lines containing "timestamp" are automatically skipped
    /// - TTL field is optional (defaults to 0 if not provided)
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::input::LogReader;
    /// use std::path::Path;
    ///
    /// let reader = LogReader::new("logs");
    /// match reader.parse_file(Path::new("logs/requests.csv")) {
    ///     Ok(requests) => println!("Loaded {} requests", requests.len()),
    ///     Err(e) => eprintln!("Parse error: {:?}", e),
    /// }
    /// ```
    pub fn parse_file<P: AsRef<Path>>(&self, path: P) -> Result<Vec<Request>, LogParseError> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut requests = Vec::new();

        for (line_num, line) in reader.lines().enumerate() {
            let line = line?;
            // Skip empty lines, comments, and header row
            if line.trim().is_empty()
                || line.starts_with('#')
                || (line_num == 0 && line.contains("timestamp"))
            {
                continue;
            }

            // Parse the line (format: timestamp, key, size, ttl)
            let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if parts.len() < 3 {
                return Err(LogParseError::ParseError(format!(
                    "Line {} has too few fields (expected at least 3, got {})",
                    line_num + 1,
                    parts.len()
                )));
            }

            // Parse timestamp (unix seconds)
            let timestamp = match parts[0].parse::<u64>() {
                Ok(ts) => UNIX_EPOCH + Duration::from_secs(ts),
                Err(_) => {
                    return Err(LogParseError::ParseError(format!(
                        "Invalid timestamp in line {}: {}",
                        line_num + 1,
                        parts[0]
                    )))
                }
            };

            // Parse cache key
            let key = parts[1].to_string();

            // Parse object size
            let size = match parts[2].parse::<usize>() {
                Ok(sz) => sz,
                Err(_) => {
                    return Err(LogParseError::ParseError(format!(
                        "Invalid size in line {}: {}",
                        line_num + 1,
                        parts[2]
                    )))
                }
            };

            // Parse TTL (optional, default to 0)
            let ttl = if parts.len() > 3 {
                match parts[3].parse::<u64>() {
                    Ok(t) => t,
                    Err(_) => {
                        return Err(LogParseError::ParseError(format!(
                            "Invalid TTL in line {}: {}",
                            line_num + 1,
                            parts[3]
                        )))
                    }
                }
            } else {
                0 // Default TTL: no expiration
            };

            requests.push(Request::new(timestamp, key, size, ttl));
        }

        Ok(requests)
    }

    /// Parses all log files in the input directory into cache requests
    ///
    /// Discovers and parses all supported log files in the input directory,
    /// combining them into a single sorted list of requests ordered by timestamp.
    ///
    /// # Returns
    ///
    /// Returns a `Vec<Request>` containing all parsed requests from all files,
    /// sorted chronologically, or a [`LogParseError`] if any file cannot be
    /// read or parsed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use cache_analyzer::input::LogReader;
    ///
    /// let reader = LogReader::new("traffic_logs");
    /// match reader.parse_all_files() {
    ///     Ok(requests) => {
    ///         println!("Loaded {} total requests from all files", requests.len());
    ///         println!("Time span: {:?} to {:?}",
    ///             requests.first().map(|r| r.timestamp),
    ///             requests.last().map(|r| r.timestamp)
    ///         );
    ///     },
    ///     Err(e) => eprintln!("Error parsing files: {:?}", e),
    /// }
    /// ```
    pub fn parse_all_files(&self) -> Result<Vec<Request>, LogParseError> {
        let log_files = self.get_log_files()?;
        let mut all_requests = Vec::new();

        for file in log_files {
            let file_requests = self.parse_file(&file)?;
            all_requests.extend(file_requests);
        }

        // Sort all requests by timestamp
        all_requests.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        Ok(all_requests)
    }

    /// Alias for [`Self::parse_file`] - parses a CSV file into cache requests
    ///
    /// This is a convenience method that provides a clearer name when
    /// specifically working with CSV files.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the CSV file to parse
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use cache_analyzer::input::LogReader;
    ///
    /// let reader = LogReader::new("data");
    /// let requests = reader.parse_csv("data/traffic.csv").expect("Failed to parse CSV");
    /// println!("Loaded {} requests from CSV", requests.len());
    /// ```
    #[allow(dead_code)] // Public API method
    pub fn parse_csv<P: AsRef<Path>>(&self, path: P) -> Result<Vec<Request>, LogParseError> {
        self.parse_file(path)
    }
}
