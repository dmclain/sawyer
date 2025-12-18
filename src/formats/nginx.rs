use crate::normalize::{LogLevel, ParsedLogEntry};
use crate::error::Result;
use regex::Regex;
use lazy_static::lazy_static;
use chrono::TimeZone;

lazy_static! {
    // 2024/01/15 03:22:01 [error] 1234#0: *5678 connect() failed...
    static ref ERROR_LOG_REGEX: Regex = Regex::new(r"^(?P<ts>\d{4}/\d{2}/\d{2} \d{2}:\d{2}:\d{2}) \[(?P<level>\w+)\] (?P<pid>\d+)#(?P<tid>\d+): (?P<msg>.*)$").unwrap();
}

pub fn parse_access_log(_line: &str) -> Result<ParsedLogEntry> {
    // Disabled due to dependency issues for now
    Err(crate::error::SawyerError::ParseError { line_num: 0, message: "Not implemented".to_string() })
}

pub fn parse_error_log(line: &str) -> Result<ParsedLogEntry> {
    if let Some(caps) = ERROR_LOG_REGEX.captures(line) {
        let level_str = caps.name("level").map(|m| m.as_str()).unwrap_or("unknown");
        let level = LogLevel::from_str(level_str);
        
        let msg = caps.name("msg").map(|m| m.as_str()).unwrap_or("").to_string();
        let ts_str = caps.name("ts").map(|m| m.as_str()).unwrap_or("");
        
        let mut entry = ParsedLogEntry::new(line.to_string(), msg, level);
        
        // Parse custom nginx timestamp: YYYY/MM/DD HH:MM:SS
        if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(ts_str, "%Y/%m/%d %H:%M:%S") {
            entry.timestamp = Some(chrono::Utc.from_utc_datetime(&naive).into());
        }
        
        entry.extra_fields.insert("pid".to_string(), caps.name("pid").map(|m| m.as_str()).unwrap_or("").to_string());
        entry.extra_fields.insert("tid".to_string(), caps.name("tid").map(|m| m.as_str()).unwrap_or("").to_string());
        
        Ok(entry)
    } else {
        Err(crate::error::SawyerError::ParseError { line_num: 0, message: "Regex mismatch".to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nginx_error_log() {
        let line = "2024/01/15 03:22:01 [error] 1234#0: *5678 connect() failed (111: Connection refused)";
        let entry = parse_error_log(line).unwrap();
        assert_eq!(entry.level, LogLevel::Error);
        assert!(entry.message.contains("connect() failed"));
        assert!(entry.timestamp.is_some());
    }
}
