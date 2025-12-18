use crate::cli::Args;
use crate::error::Result;
use crate::formats::detector;
use crate::aggregator::{Aggregator, AggregatorConfig};
use crate::output;
use std::io::{self};
// DetectedFormat comes from normalize per compiler error hint
use crate::normalize::DetectedFormat;

pub fn run(args: Args) -> Result<()> {
    let stdin = io::stdin();
    let mut handle = stdin.lock();

    // 1. Format Detection
    // detect_format takes &mut R and lines_to_read, returns FormatDetectionResult
    // which contains buffered_lines.
    let detect_result = detector::detect_format(&mut handle, args.detect_lines)?;
    
    // If user forced a format, use it. Otherwise use detected.
    let format = if let Some(ref f) = args.format {
        // Simple mapping from string to enum
        match f.to_lowercase().as_str() {
            "json" => DetectedFormat::JsonLines,
            "syslog" => DetectedFormat::SyslogRfc5424, // simplified assumption or looser?
            "nginx-error" => DetectedFormat::NginxError,
            "apache-error" => DetectedFormat::ApacheError,
            _ => DetectedFormat::Generic,
        }
    } else {
        detect_result.format
    };
    
    // 2. Initialize Aggregator
    let agg_config = AggregatorConfig {
        // Args has 'max_patterns', used as max_patterns_per_level
        max_patterns_per_level: args.max_patterns, 
        max_samples_per_pattern: args.max_samples,
        ..AggregatorConfig::default()
    };
    
    // Aggregator::new takes DetectedFormat
    let mut aggregator = Aggregator::new(agg_config, format.clone());
    
    // 3. Process Buffered Lines (from detection phase)
    for raw_line in detect_result.buffered_lines {
        let entry = crate::formats::parse(&format, raw_line.trim_end());
        // Filter by errors_only if requested
        if args.errors_only && !entry.level.is_error() {
             continue;
        }
        aggregator.process_entry(entry);
    }
    
    // 4. Process Remaining Stream
    let mut line = String::new();
    loop {
        let bytes_read = std::io::BufRead::read_line(&mut handle, &mut line)?;
        if bytes_read == 0 {
            break;
        }
        
        let entry = crate::formats::parse(&format, line.trim_end());
        
        if args.errors_only && !entry.level.is_error() {
             line.clear();
             continue;
        }
        
        aggregator.process_entry(entry);
        
        line.clear();
    }
    
    // 5. Finalize and Output
    let summary = aggregator.finalize();
    
    let mut stdout = io::stdout();
    // args.output is the field name for output format
    output::render_summary(&summary, &args.output, &mut stdout, args.no_color)?;
    
    Ok(())
}
