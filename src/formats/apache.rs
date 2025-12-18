use crate::normalize::{LogLevel, ParsedLogEntry};
use crate::error::Result;
use regex::Regex;
use lazy_static::lazy_static;
use chrono::TimeZone;

lazy_static! {
     // [Fri Sep 09 10:42:29.902022 2011] [core:error] [pid 35708:tid 4328636416] [client 72.15.99.187] File does not exist: /usr/local/apache2/htdocs/favicon.ico
    static ref APACHE_ERROR_24_REGEX: Regex = Regex::new(r"^\[(?P<ts>[^\]]+)\] \[(?P<module>[^:]+):(?P<level>\w+)\] \[pid (?P<pid>\d+)(?::tid (?P<tid>\d+))?\](?: \[client (?P<client>[^\]]+)\])? (?P<msg>.*)$").unwrap();
    
    // [Wed Oct 11 14:32:52 2000] [error] [client 127.0.0.1] client denied by server configuration: /export/home/live/ap/htdocs/test
    static ref APACHE_ERROR_22_REGEX: Regex = Regex::new(r"^\[(?P<ts>[^\]]+)\] \[(?P<level>\w+)\] (?:\[client (?P<client>[^\]]+)\] )?(?P<msg>.*)$").unwrap();
}

pub fn parse_error_log(line: &str) -> Result<ParsedLogEntry> {
    // Try 2.4+ format
    if let Some(caps) = APACHE_ERROR_24_REGEX.captures(line) {
        let level = LogLevel::from_str(caps.name("level").map(|m| m.as_str()).unwrap_or("unknown"));
        let msg = caps.name("msg").map(|m| m.as_str()).unwrap_or("").to_string();
        
        // Timestamp: Fri Sep 09 10:42:29.902022 2011
        // Apache timestamps are notoriously varied, we'll try a common one or rely on generic later if useful, but here we can just store raw or try parse
        let ts_str = caps.name("ts").map(|m| m.as_str()).unwrap_or("");
        
        let mut entry = ParsedLogEntry::new(line.to_string(), msg, level);
        
        // Attempt parse
        // "%a %b %d %H:%M:%S.%f %Y"
        if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(ts_str, "%a %b %d %H:%M:%S.%f %Y") {
             entry.timestamp = Some(chrono::Utc.from_utc_datetime(&naive).into());
        } else if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(ts_str, "%a %b %d %H:%M:%S %Y") {
             entry.timestamp = Some(chrono::Utc.from_utc_datetime(&naive).into());
        }

        entry.extra_fields.insert("module".to_string(), caps.name("module").map(|m| m.as_str()).unwrap_or("").to_string());
        if let Some(c) = caps.name("client") {
            entry.source_ip = Some(c.as_str().to_string());
        }
        
        return Ok(entry);
    }
    
    // Try 2.2 format
    if let Some(caps) = APACHE_ERROR_22_REGEX.captures(line) {
        let level = LogLevel::from_str(caps.name("level").map(|m| m.as_str()).unwrap_or("unknown"));
        let msg = caps.name("msg").map(|m| m.as_str()).unwrap_or("").to_string();
        
        let mut entry = ParsedLogEntry::new(line.to_string(), msg, level);
        if let Some(c) = caps.name("client") {
             entry.source_ip = Some(c.as_str().to_string());
        }
        
         let ts_str = caps.name("ts").map(|m| m.as_str()).unwrap_or("");
         if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(ts_str, "%a %b %d %H:%M:%S %Y") {
             entry.timestamp = Some(chrono::Utc.from_utc_datetime(&naive).into());
        }

        return Ok(entry);
    }

    Err(crate::error::SawyerError::ParseError { line_num: 0, message: "Regex mismatch".to_string() })
}


// Access logs share the same format as Nginx (Combined/Common) usually
pub use crate::formats::nginx::parse_access_log;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apache_24_error() {
        let line = "[Fri Sep 09 10:42:29.902022 2011] [core:error] [pid 35708:tid 4328636416] [client 72.15.99.187] File does not exist: /usr/local/apache2/htdocs/favicon.ico";
        let entry = parse_error_log(line).unwrap();
        assert_eq!(entry.level, LogLevel::Error);
        assert!(entry.message.contains("File does not exist"));
        assert_eq!(entry.source_ip.unwrap(), "72.15.99.187");
    }
}
