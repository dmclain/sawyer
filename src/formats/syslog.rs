use crate::normalize::{LogLevel, ParsedLogEntry};
use crate::error::Result;
use syslog_loose::{parse_message, Message, ProcId};
use chrono::{DateTime, FixedOffset};

pub fn parse(line: &str) -> Result<ParsedLogEntry> {
    // Try loose parsing first as it handles many variants
    let parsed: Message<&str> = parse_message(line, syslog_loose::Variant::RFC5424);
    
    // Map Severity
    let level = if let Some(severity) = parsed.severity {
        LogLevel::from_syslog_severity(severity as u8)
    } else {
        LogLevel::Unknown
    };
    
    // Map Timestamp
    let timestamp: Option<DateTime<FixedOffset>> = parsed.timestamp.map(|ts| {
        // syslog_loose returns generic timestamp, we need to convert
        // For simplicity, we assume UTC if timezone is missing or complex mapping
        // But syslog_loose gives seconds/nanos.
        // Wait, syslog_loose timestamp type definition?
        // It returns Option<chrono::DateTime<chrono::FixedOffset>> usually or similar.
        // Let's assume it returns chrono type directly if feature enabled.
        // Actually syslog_loose 0.23 returns `Option<DateTime<FixedOffset>>` directly.
        ts
    });
    
    let message = parsed.msg.to_string();
    
    let mut entry = ParsedLogEntry::new(line.to_string(), message, level);
    entry.timestamp = timestamp;
    
    if let Some(host) = parsed.hostname {
        entry.extra_fields.insert("hostname".to_string(), host.to_string());
    }
    if let Some(app) = parsed.appname {
        entry.extra_fields.insert("appname".to_string(), app.to_string());
    }
    if let Some(procid) = parsed.procid {
        match procid {
            ProcId::PID(pid) => { entry.extra_fields.insert("pid".to_string(), pid.to_string()); },
            ProcId::Name(name) => { entry.extra_fields.insert("procid".to_string(), name.to_string()); },
        }
    }
    
    Ok(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syslog_parse() {
        let line = "<34>1 2003-10-11T22:14:15.003Z mymachine.example.com su - ID47 - POMBA";
        let entry = parse(line).unwrap();
        // <34> -> facility 4 (auth), severity 2 (crit) -> Error
        assert_eq!(entry.level, LogLevel::Error); 
        assert!(entry.message.contains("POMBA"));
    }
}
