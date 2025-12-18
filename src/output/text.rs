use crate::aggregator::OutputSummary;
use crate::error::Result;
use colored::*;
use std::io::Write;

pub fn render<W: Write>(summary: &OutputSummary, writer: &mut W, no_color: bool) -> Result<()> {
    if no_color {
        control::set_override(false);
    }

    writeln!(writer, "{}", "=== LOG SUMMARY ===".bold())?;
    writeln!(writer, "Format detected: {}", summary.stats.format_detected)?;
    writeln!(writer, "Lines processed: {} ({} parsed, {} failed)", 
        summary.stats.total_lines, 
        summary.stats.parsed_lines, 
        summary.stats.failed_lines
    )?;
    
    if let (Some(start), Some(end)) = (summary.stats.time_range_start, summary.stats.time_range_end) {
        writeln!(writer, "Time range: {} → {}", start, end)?;
    }
    writeln!(writer)?;

    // Errors
    if !summary.error_patterns.is_empty() {
        writeln!(writer, "{}", format!("=== ERRORS ({} unique patterns) ===", summary.error_patterns.len()).red().bold())?;
        for cluster in &summary.error_patterns {
            writeln!(writer, "[{}×] {}", cluster.count.to_string().bold(), cluster.template)?;
            if let (Some(first), Some(last)) = (cluster.first_seen, cluster.last_seen) {
                 writeln!(writer, "      First: {} | Last: {}", first, last)?;
            }
            if let Some(sample) = cluster.sample_raw_lines.first() {
                writeln!(writer, "      Sample: {}", sample.trim().dimmed())?;
            }
            writeln!(writer)?;
        }
    }

    // Warnings
    if !summary.warning_patterns.is_empty() {
        writeln!(writer, "{}", format!("=== WARNINGS ({} unique patterns) ===", summary.warning_patterns.len()).yellow().bold())?;
        for cluster in &summary.warning_patterns {
            writeln!(writer, "[{}×] {}", cluster.count.to_string().bold(), cluster.template)?;
            // Omit timestamps for warnings to save space/noise unless critical?
            // Plan says: "Same as errors" roughly.
             if let Some(sample) = cluster.sample_raw_lines.first() {
                writeln!(writer, "      Sample: {}", sample.trim().dimmed())?;
            }
            writeln!(writer)?;
        }
    }

    // Statistics
    writeln!(writer, "{}", "=== STATISTICS ===".bold())?;
    
    // Level distribution
    let mut distribution = Vec::new();
    for (level, count) in &summary.stats.level_counts {
         let pct = (*count as f64 / summary.stats.total_lines.max(1) as f64) * 100.0;
         distribution.push(format!("{:?}: {} ({:.2}%)", level, count, pct));
    }
    writeln!(writer, "Level distribution: {}", distribution.join(", "))?;
    
    writeln!(writer, "Unique source IPs: ~{}", summary.stats.tracker.unique_ip_estimate())?;
    
    let top_paths = summary.stats.tracker.top_paths_vec();
    if !top_paths.is_empty() {
        writeln!(writer, "Top request paths:")?;
        for (path, count) in top_paths.iter().take(5) {
            writeln!(writer, "  {}: {} requests", path, count)?;
        }
    }
    
    let status_codes = summary.stats.tracker.status_distribution();
    if !status_codes.is_empty() {
        // Group by 2xx, 3xx etc
        let mut groups = std::collections::HashMap::new();
        for (code, count) in status_codes {
            let group = code / 100;
            *groups.entry(group).or_insert(0u64) += count;
        }
        let mut parts = Vec::new();
        for (g, c) in groups {
             let pct = (c as f64 / summary.stats.total_lines.max(1) as f64) * 100.0;
             parts.push(format!("{}xx={:.1}%", g, pct));
        }
        writeln!(writer, "HTTP status codes: {}", parts.join(", "))?;
    }

    Ok(())
}
