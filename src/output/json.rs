use crate::aggregator::OutputSummary;
use crate::error::Result;
use std::io::Write;
use serde_json::json;

pub fn render<W: Write>(summary: &OutputSummary, writer: &mut W) -> Result<()> {
    // Convert OutputSummary to a cleaned up JSON structure
    // We can serialize OutputSummary directly partially, but we want a specific structure per plan.
    
    let stats = &summary.stats;
    
    let mut top_paths = Vec::new();
    for (path, count) in stats.tracker.top_paths_vec() {
        top_paths.push(json!({ "path": path, "count": count }));
    }
    
    // Sort top paths
    top_paths.sort_by(|a, b| {
        let ca = a["count"].as_u64().unwrap_or(0);
        let cb = b["count"].as_u64().unwrap_or(0);
        cb.cmp(&ca)
    });

    let json_output = json!({
        "summary": {
            "format_detected": stats.format_detected,
            "lines_processed": stats.total_lines,
            "lines_parsed": stats.parsed_lines,
            "lines_failed": stats.failed_lines,
            "time_range": {
                "start": stats.time_range_start,
                "end": stats.time_range_end
            }
        },
        "level_counts": stats.level_counts,
        "errors": summary.error_patterns,
        "warnings": summary.warning_patterns,
        "info": summary.info_patterns,
        "statistics": {
            "unique_ips_estimate": stats.tracker.unique_ip_estimate(),
            "top_paths": top_paths,
            "status_codes": stats.tracker.status_distribution()
        }
    });

    serde_json::to_writer_pretty(&mut *writer, &json_output).map_err(|e| crate::error::SawyerError::OutputError(e.to_string()))?;
    writeln!(writer)?; // trailing newline
    
    Ok(())
}
