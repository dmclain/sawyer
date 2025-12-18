pub mod generic;
pub mod json;
pub mod syslog;
pub mod nginx;
pub mod apache;
pub mod detector;

use crate::normalize::{DetectedFormat, ParsedLogEntry};

// Dispatcher for parsing
pub fn parse(format: &DetectedFormat, line: &str) -> ParsedLogEntry {
    let result = match format {
        DetectedFormat::JsonLines => json::parse(line),
        DetectedFormat::SyslogRfc5424 | DetectedFormat::SyslogRfc3164 => syslog::parse(line),
        DetectedFormat::NginxError => nginx::parse_error_log(line),
        DetectedFormat::ApacheError => apache::parse_error_log(line),
        DetectedFormat::Generic => generic::parse(line),
        // Fallback for others to Generic for now
        _ => generic::parse(line),
    };
    
    match result {
        Ok(entry) => entry,
        Err(_e) => {
            // Failed to parse, return raw line with Unknown/Info level or just Empty
            // Using Generic parser as fallback is safer if specific failed?
            // Or just wrap error.
            // For sawyer, if parsing fails, we might want to still count it or just log it as unparsed.
            // Let's retry with generic if specific failed?
            if !matches!(format, DetectedFormat::Generic) {
                 if let Ok(fallback) = generic::parse(line) {
                     return fallback;
                 }
            }
            // Absolute fallback
            ParsedLogEntry {
                raw_line: line.to_string(),
                message: line.to_string(),
                level: crate::normalize::LogLevel::Unknown,
                timestamp: None,
                source_ip: None,
                http_status: None,
                request_path: None,
                extra_fields: std::collections::HashMap::new(),
            }
        }
    }
}
