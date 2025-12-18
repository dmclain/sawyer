use crate::normalize::{LogLevel, ParsedLogEntry};
use crate::error::Result;
use serde_json::Value;
use chrono::{DateTime, FixedOffset};

pub fn parse(line: &str) -> Result<ParsedLogEntry> {
    let v: Value = serde_json::from_str(line).map_err(|_| crate::error::SawyerError::ParseError { 
        line_num: 0, 
        message: "Invalid JSON".to_string() 
    })?;

    let mut level = LogLevel::Unknown;
    let mut message = String::new();
    let mut timestamp: Option<DateTime<FixedOffset>> = None;
    let mut extra_fields = std::collections::HashMap::new();

    if let Some(obj) = v.as_object() {
        // Extract Level
        for key in &["level", "severity", "log.level", "loglevel", "lvl", "log_level", "@level"] {
             if let Some(val) = obj.get(*key) {
                 if let Some(s) = val.as_str() {
                     level = LogLevel::from_str(s);
                     break;
                 } else if let Some(n) = val.as_i64() {
                     // Heuristic: small numbers are often log levels
                     level = match n {
                         0..=10 => LogLevel::from_syslog_severity(n as u8), // Very loose heuristic
                         _ => LogLevel::Unknown,
                     };
                     break;
                 }
             }
        }
        
        // Extract Message
        for key in &["message", "msg", "log", "text", "@message"] {
            if let Some(val) = obj.get(*key) {
                if let Some(s) = val.as_str() {
                    message = s.to_string();
                    break;
                }
            }
        }
        
        // Extract Timestamp
        for key in &["timestamp", "time", "ts", "@timestamp", "datetime", "date"] {
            if let Some(val) = obj.get(*key) {
                if let Some(s) = val.as_str() {
                    // Try parsing as ISO
                    if let Ok(ts) = DateTime::parse_from_rfc3339(s) {
                        timestamp = Some(ts);
                        break;
                    } 
                    // Try variable formats if needed (omitted for now)
                }
            }
        }
        
        // Collect extra fields (simple strings only for now)
        for (k, val) in obj {
            if k != "message" && k != "timestamp" && k != "level" {
                if let Some(s) = val.as_str() {
                    extra_fields.insert(k.clone(), s.to_string());
                } else {
                    extra_fields.insert(k.clone(), val.to_string());
                }
            }
        }
    }

    if message.is_empty() {
        // Fallback: use whole JSON as message if no message field found
        message = line.to_string();
    }

    let mut entry = ParsedLogEntry::new(line.to_string(), message, level);
    entry.timestamp = timestamp;
    entry.extra_fields = extra_fields;
    
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_parse() {
        let line = r#"{"level": "error", "message": "Something went wrong", "timestamp": "2024-01-01T12:00:00Z", "user_id": 123}"#;
        let entry = parse(line).unwrap();
        assert_eq!(entry.level, LogLevel::Error);
        assert_eq!(entry.message, "Something went wrong");
        assert!(entry.timestamp.is_some());
        assert_eq!(entry.extra_fields.get("user_id").unwrap(), "123");
    }
}
