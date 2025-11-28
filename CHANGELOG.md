# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Comprehensive documentation for all public APIs
- Basic test coverage for core functionality
- Enhanced README with usage examples and badges

### Changed
- Improved module-level documentation throughout codebase
- Enhanced error handling and user feedback
- Updated README to highlight cache-rs dependency

## [0.1.0] - 2025-01-XX

### Added
- Initial release of Cache Analyzer
- Support for multiple cache eviction algorithms:
  - LRU (Least Recently Used)
  - LFU (Least Frequently Used)  
  - LFUDA (LFU with Dynamic Aging)
  - SLRU (Segmented LRU)
  - GDSF (Greedy Dual Size Frequency)
- Traffic log generation with realistic patterns
- Parallel simulation processing
- Command-line interface for both simulation and traffic generation
- Comprehensive statistics collection and reporting
- Built on high-performance cache-rs library
- Cross-platform support (Linux, macOS, Windows)

### Features
- Configurable cache sizes and parameters
- Multiple output formats for results
- Zipf distribution for realistic access patterns
- Time-to-live (TTL) support in traffic generation
- Parallel log file processing
- Detailed performance metrics and hit rate analysis
