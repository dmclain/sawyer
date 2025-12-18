use crate::normalize::{LogLevel, ParsedLogEntry};
use crate::error::Result;
use regex::Regex;
use lazy_static::lazy_static;
use chrono::{DateTime, FixedOffset, NaiveDateTime, Utc, TimeZone};

lazy_static! {
    // Matches common log levels like ERROR, WARN, INFO at start or in brackets
    static ref LEVEL_REGEX: Regex = Regex::new(r"(?i)\b(fatal|crit(?:ical)?|emerg(?:ency)?|error|err|severe|failure|failed|warn(?:ing)?|info(?:rmation)?|notice|debug|dbg|trace|verbose)\b").unwrap();
    
    // ISO 8601 / RFC 3339: 2024-01-15T10:00:00Z
    static ref TS_ISO8601: Regex = Regex::new(r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?").unwrap();
    
    // Common Log / Apache: 10/Oct/2000:13:55:36 -0700
    static ref TS_COMMON: Regex = Regex::new(r"\d{2}/\w{3}/\d{4}:\d{2}:\d{2}:\d{2} [+-]\d{4}").unwrap();
    
    // Simple date: 2023/01/01 10:00:00
    static ref TS_SIMPLE: Regex = Regex::new(r"\d{4}/\d{2}/\d{2} \d{2}:\d{2}:\d{2}").unwrap();
    
    // Syslogish: Oct 11 22:14:15
    static ref TS_SYSLOG: Regex = Regex::new(r"[A-Z][a-z]{2} [ ]?\d{1,2} \d{2}:\d{2}:\d{2}").unwrap();
}

pub fn parse(line: &str) -> Result<ParsedLogEntry> {
    let clean_line = line.to_string();
    let mut level = LogLevel::Unknown;
    let mut timestamp: Option<DateTime<FixedOffset>> = None;

    // 1. Detect Level
    if let Some(mat) = LEVEL_REGEX.find(&clean_line) {
        // Only consider it a level if it's near the start (first 100 chars)
        if mat.start() < 100 {
            level = LogLevel::from_str(mat.as_str());
        }
    }

    // 2. Detect Timestamp
    // Try ISO 8601 first
    if let Some(mat) = TS_ISO8601.find(&clean_line) {
        if let Ok(ts) = DateTime::parse_from_rfc3339(mat.as_str()) {
            timestamp = Some(ts);
        } else if let Ok(ts) = NaiveDateTime::parse_from_str(mat.as_str(), "%Y-%m-%d %H:%M:%S") {
             // Assume UTC if no TZ
             timestamp = Some(Utc.from_utc_datetime(&ts).into());
        }
    }
    
    // If not found, try Common Log
    if timestamp.is_none() {
        if let Some(mat) = TS_COMMON.find(&clean_line) {
            if let Ok(ts) = DateTime::parse_from_str(mat.as_str(), "%d/%b/%Y:%H:%M:%S %z") {
                timestamp = Some(ts);
            }
        }
    }
    
    // Try Simple
    if timestamp.is_none() {
        if let Some(mat) = TS_SIMPLE.find(&clean_line) {
             if let Ok(ts) = NaiveDateTime::parse_from_str(mat.as_str(), "%Y/%m/%d %H:%M:%S") {
                 timestamp = Some(Utc.from_utc_datetime(&ts).into());
             }
        }
    }

    // Message is just the whole line for generic parser, but we could try to strip ts/level
    let message = clean_line.clone();

    let mut entry = ParsedLogEntry::new(line.to_string(), message, level);
    entry.timestamp = timestamp;
    
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generic_parse_error() {
        let line = "2024-01-15 10:00:00 [ERROR] Connection failed";
        let entry = parse(line).unwrap();
        assert_eq!(entry.level, LogLevel::Error);
        assert!(entry.timestamp.is_some());
    }

    #[test]
    fn test_generic_parse_no_ts() {
        let line = "Application started successfully INFO";
        let entry = parse(line).unwrap();
        assert_eq!(entry.level, LogLevel::Info);
    }
}
