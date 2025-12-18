use crate::aggregator::OutputSummary;
use crate::error::Result;
use std::io::Write;

pub fn render<W: Write>(summary: &OutputSummary, writer: &mut W) -> Result<()> {
    writeln!(writer, "# Log Summary")?;
    writeln!(writer)?;
    
    writeln!(writer, "- **Format detected**: {:?}", summary.stats.format_detected)?;
    writeln!(writer, "- **Lines processed**: {} ({} parsed, {} failed)", 
        summary.stats.total_lines, 
        summary.stats.parsed_lines, 
        summary.stats.failed_lines
    )?;
    
    if let (Some(start), Some(end)) = (summary.stats.time_range_start, summary.stats.time_range_end) {
        writeln!(writer, "- **Time range**: {} → {}", start, end)?;
    }
    writeln!(writer)?;

    // Errors
    if !summary.error_patterns.is_empty() {
        writeln!(writer, "## Errors ({} patterns)", summary.error_patterns.len())?;
        writeln!(writer)?;
        
        for cluster in &summary.error_patterns {
            writeln!(writer, "### [{}] {}", cluster.count, cluster.template)?;
            if let (Some(first), Some(last)) = (cluster.first_seen, cluster.last_seen) {
                 writeln!(writer, "- First: {}", first)?;
                 writeln!(writer, "- Last: {}", last)?;
            }
            if let Some(sample) = cluster.sample_raw_lines.first() {
                writeln!(writer, "```")?;
                writeln!(writer, "{}", sample.trim())?;
                writeln!(writer, "```")?;
            }
            writeln!(writer)?;
        }
    }
    
    Ok(())
}
