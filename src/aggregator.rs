use crate::normalize::{LogLevel, ParsedLogEntry, DetectedFormat};
use crate::stats::StatsTracker;
use drain_rs::DrainTree;
use std::collections::HashMap;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternCluster {
    pub template: String,
    pub count: u64,
    pub level: LogLevel,
    pub first_seen: Option<DateTime<FixedOffset>>,
    pub last_seen: Option<DateTime<FixedOffset>>,
    pub sample_raw_lines: Vec<String>,
}

pub struct AggregatorConfig {
    pub max_patterns_per_level: usize,
    pub max_samples_per_pattern: usize,
    pub drain_similarity_threshold: f64,
    pub drain_max_clusters: usize,
}

impl Default for AggregatorConfig {
    fn default() -> Self {
        Self {
            max_patterns_per_level: 50,
            max_samples_per_pattern: 3,
            // 0.4 is standard Drain similarity
            drain_similarity_threshold: 0.4, 
            drain_max_clusters: 1000,
        }
    }
}

pub struct SummaryStats {
    pub total_lines: u64,
    pub parsed_lines: u64,
    pub failed_lines: u64,
    pub time_range_start: Option<DateTime<FixedOffset>>,
    pub time_range_end: Option<DateTime<FixedOffset>>,
    pub level_counts: HashMap<LogLevel, u64>,
    pub format_detected: DetectedFormat,
    
    // We embed the tracker here? Or keep it separate?
    // The plan said "unique_ips: HyperLogLog" in SummaryStats.
    // Ideally we want to pass the opaque tracker until final output.
    pub tracker: StatsTracker,
}

pub struct OutputSummary {
    pub stats: SummaryStats,
    pub error_patterns: Vec<PatternCluster>,
    pub warning_patterns: Vec<PatternCluster>,
    pub info_patterns: Vec<PatternCluster>,
    pub other_patterns: Vec<PatternCluster>, // Debug, Trace, etc.
}

pub struct Aggregator {
    drain_tree: DrainTree,
    // Key is the template string representation
    clusters: HashMap<String, PatternCluster>,
    pub stats: SummaryStats,
    config: AggregatorConfig,
}

impl Aggregator {
    pub fn new(config: AggregatorConfig, format: DetectedFormat) -> Self {
        // drain-rs 0.3: new(), then builder methods
        let drain_tree = DrainTree::new()
            .max_depth(4)
            .min_similarity(config.drain_similarity_threshold as f32)
            .max_children(100);
        
        Self {
            drain_tree,
            clusters: HashMap::new(),
            stats: SummaryStats {
                total_lines: 0,
                parsed_lines: 0,
                failed_lines: 0,
                time_range_start: None,
                time_range_end: None,
                level_counts: HashMap::new(),
                format_detected: format,
                tracker: StatsTracker::new(100), // top 100 paths
            },
            config,
        }
    }

    pub fn process_entry(&mut self, entry: ParsedLogEntry) {
        self.stats.total_lines += 1;
        self.stats.parsed_lines += 1;
        
        // Update level count
        *self.stats.level_counts.entry(entry.level).or_default() += 1;
        
        // Update time range
        if let Some(ts) = entry.timestamp {
            match self.stats.time_range_start {
                Some(start) if ts < start => self.stats.time_range_start = Some(ts),
                None => self.stats.time_range_start = Some(ts),
                _ => {}
            }
            match self.stats.time_range_end {
                Some(end) if ts > end => self.stats.time_range_end = Some(ts),
                None => self.stats.time_range_end = Some(ts),
                _ => {}
            }
        }
        
        // Update HTTP stats
        if entry.http_status.is_some() || entry.source_ip.is_some() || entry.request_path.is_some() {
            self.stats.tracker.record_request(
                entry.source_ip.as_deref(),
                entry.request_path.as_deref(),
                entry.http_status,
            );
        }
        
        // Drain Log Mining
        // add_log_line returns Option<&LogCluster>
        // We convert the cluster to string to use as a key.
        // Since we cannot borrow from self.drain_tree and mutate self.clusters at same time easily if we hold the ref,
        // we capture the string immediately.
        let template_key = if let Some(cluster_ref) = self.drain_tree.add_log_line(&entry.message) {
            cluster_ref.as_string()
        } else {
             // Should not happen usually if it matches or creates new, but if it fails, fallback
             entry.message.clone()
        };
        
        let cluster = self.clusters.entry(template_key.clone()).or_insert_with(|| PatternCluster {
            template: template_key, 
            count: 0,
            level: entry.level,
            first_seen: entry.timestamp,
            last_seen: entry.timestamp,
            sample_raw_lines: Vec::new(),
        });

        cluster.count += 1;
        cluster.last_seen = entry.timestamp;
        if cluster.first_seen.is_none() { cluster.first_seen = entry.timestamp; }

        if cluster.sample_raw_lines.len() < self.config.max_samples_per_pattern {
            cluster.sample_raw_lines.push(entry.raw_line);
        }
    }
    
    pub fn finalize(self) -> OutputSummary {
        let mut error_patterns = Vec::new();
        let mut warning_patterns = Vec::new();
        let mut info_patterns = Vec::new();
        let mut other_patterns = Vec::new();
        
        for (_key, cluster) in self.clusters {
            // No need to look up in drain_tree again, we used the template as key.
            match cluster.level {
                LogLevel::Fatal | LogLevel::Error => error_patterns.push(cluster),
                LogLevel::Warning => warning_patterns.push(cluster),
                LogLevel::Info => info_patterns.push(cluster),
                _ => other_patterns.push(cluster),
            }
        }
        
        // Sort by count desc
        error_patterns.sort_by(|a, b| b.count.cmp(&a.count));
        warning_patterns.sort_by(|a, b| b.count.cmp(&a.count));
        info_patterns.sort_by(|a, b| b.count.cmp(&a.count));
        other_patterns.sort_by(|a, b| b.count.cmp(&a.count));
        
        // Truncate to max
        error_patterns.truncate(self.config.max_patterns_per_level);
        warning_patterns.truncate(self.config.max_patterns_per_level);
        info_patterns.truncate(self.config.max_patterns_per_level);
        other_patterns.truncate(self.config.max_patterns_per_level);

        OutputSummary {
            stats: self.stats,
            error_patterns,
            warning_patterns,
            info_patterns,
            other_patterns,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::normalize::LogLevel;

    #[test]
    fn test_aggregator_clustering() {
        // Use very low threshold to force clustering for test
        let config = AggregatorConfig {
            drain_similarity_threshold: 0.1, 
            ..AggregatorConfig::default()
        };
        let mut agg = Aggregator::new(config, DetectedFormat::Generic);
        
        // Use simpler numeric difference which Drain definitely handles
        let msg1 = ParsedLogEntry::new("raw1".to_string(), "User 100 logged in".to_string(), LogLevel::Error);
        let msg2 = ParsedLogEntry::new("raw2".to_string(), "User 101 logged in".to_string(), LogLevel::Error);

        agg.process_entry(msg1);
        agg.process_entry(msg2);
        
        let summary = agg.finalize();
        
        for p in &summary.error_patterns {
            println!("Pattern: {} (count: {})", p.template, p.count);
        }
        
        assert_eq!(summary.error_patterns.len(), 1, "Should have clustered into 1 pattern"); // Should cluster into one
        assert_eq!(summary.error_patterns[0].count, 2);
    }
}
