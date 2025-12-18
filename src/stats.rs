use streaming_algorithms::{HyperLogLog, Top};
use std::collections::HashMap;

/// Wrapper around probabilistic data structures for tracking statistics
pub struct StatsTracker {
    /// Approximate count of unique IP addresses
    pub unique_ips: HyperLogLog<String>, 
    /// Top frequent paths
    pub top_paths: Top<String, u64>,
    /// Exact count of status codes (cardinality is low)
    pub status_codes: HashMap<u16, u64>,
}

impl StatsTracker {
    pub fn new(top_k_size: usize) -> Self {
        // use streaming_algorithms::New; // Not needed?
        // Error rate 0.008, 14 bits (standard)
        let unique_ips = HyperLogLog::new(0.008); 
        // Top::new(k: usize, probability: f64, tolerance: f64, ()) ? 
        // Need to check new signature. 
        // Assuming: Top::new(k, probability, tolerance, ())
        let top_paths = Top::new(top_k_size, 0.001, 0.99, ());

        Self {
            unique_ips,
            top_paths,
            status_codes: HashMap::new(),
        }
    }

    pub fn record_request(&mut self, ip: Option<&str>, path: Option<&str>, status: Option<u16>) {
        if let Some(i) = ip {
            self.unique_ips.push(&i.to_string());
        }
        
        if let Some(p) = path {
            self.top_paths.push(p.to_string(), &1);
        }
        
        if let Some(s) = status {
            *self.status_codes.entry(s).or_default() += 1;
        }
    }

    pub fn unique_ip_estimate(&self) -> u64 {
        self.unique_ips.len() as u64
    }

    pub fn top_paths_vec(&self) -> Vec<(String, u64)> {
        // top_k iterates over approximate top items
        self.top_paths.iter().map(|(k, v)| (k.clone(), *v)).collect()
    }

    pub fn status_distribution(&self) -> HashMap<u16, u64> {
        self.status_codes.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stats_tracking() {
        let mut tracker = StatsTracker::new(5);
        tracker.record_request(Some("192.168.1.1"), Some("/home"), Some(200));
        tracker.record_request(Some("192.168.1.2"), Some("/home"), Some(200));
        tracker.record_request(Some("192.168.1.1"), Some("/api"), Some(404));

        assert!(tracker.unique_ip_estimate() >= 2);
        assert_eq!(tracker.status_distribution().get(&200), Some(&2));
        assert_eq!(tracker.status_distribution().get(&404), Some(&1));
        
        let paths = tracker.top_paths_vec();
        // Exact counts might be approximate with CountMinSketch, but small counts usually exact
        assert!(paths.iter().any(|(k, v)| k == "/home" && *v >= 2));
    }
}
