use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, FixedOffset};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Copy)]
pub enum LogLevel {
    Fatal = 0,
    Error = 1,
    Warning = 2,
    Info = 3,
    Debug = 4,
    Trace = 5,
    Unknown = 6,
}

impl LogLevel {
    pub fn priority(&self) -> u8 {
        *self as u8
    }

    pub fn is_error(&self) -> bool {
        self.priority() <= LogLevel::Error.priority()
    }

    pub fn is_error_or_worse(&self) -> bool {
        self.priority() <= LogLevel::Error.priority()
    }

    pub fn is_warning_or_worse(&self) -> bool {
        self.priority() <= LogLevel::Warning.priority()
    }

    pub fn from_str(s: &str) -> LogLevel {
        match s.to_lowercase().as_str() {
            "fatal" | "emerg" | "emergency" | "crit" | "critical" | "alarm" | "panic" => LogLevel::Fatal,
            "error" | "err" | "severe" | "failure" | "failed" => LogLevel::Error,
            "warn" | "warning" => LogLevel::Warning,
            "info" | "information" | "notice" | "note" => LogLevel::Info,
            "debug" | "dbg" => LogLevel::Debug,
            "trace" | "verbose" | "silly" => LogLevel::Trace,
            _ => LogLevel::Unknown,
        }
    }
    
    pub fn from_syslog_severity(severity: u8) -> LogLevel {
        match severity {
            0 | 1 => LogLevel::Fatal,
            2 | 3 => LogLevel::Error,
            4 => LogLevel::Warning,
            5 | 6 => LogLevel::Info,
            7 => LogLevel::Debug,
            _ => LogLevel::Unknown,
        }
    }
    
    pub fn from_http_status(status: u16) -> LogLevel {
        match status {
            500..=599 => LogLevel::Error,
            400..=499 => LogLevel::Warning,
            _ => LogLevel::Info,
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedLogEntry {
    pub timestamp: Option<DateTime<FixedOffset>>,
    pub level: LogLevel,
    pub message: String,
    pub raw_line: String,
    
    // Structured data
    pub source_ip: Option<String>,
    pub http_status: Option<u16>,
    pub request_path: Option<String>,
    pub extra_fields: HashMap<String, String>,
}

impl ParsedLogEntry {
    pub fn new(raw_line: String, message: String, level: LogLevel) -> Self {
        Self {
            timestamp: None,
            level,
            message,
            raw_line,
            source_ip: None,
            http_status: None,
            request_path: None,
            extra_fields: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum DetectedFormat {
    SyslogRfc3164,
    SyslogRfc5424,
    NginxAccess,
    NginxError,
    ApacheAccess,
    ApacheError,
    JsonLines,
    Generic,
    Unknown,
}

impl fmt::Display for DetectedFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
