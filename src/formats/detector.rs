use crate::normalize::DetectedFormat;
use crate::error::Result;
use std::io::BufRead;
use regex::Regex;
use lazy_static::lazy_static;

lazy_static! {
    static ref JSON_DETECT: Regex = Regex::new(r#"^\s*\{.*"level".*\}\s*$"#).unwrap(); // simple heuristic
    static ref NGINX_ERROR_DETECT: Regex = Regex::new(r"^\d{4}/\d{2}/\d{2} \d{2}:\d{2}:\d{2} \[\w+\]").unwrap();
    static ref APACHE_ERROR_DETECT: Regex = Regex::new(r"^\[\w{3} \w{3} \d{2} \d{2}:\d{2}:\d{2}(?:\.\d+)? \d{4}\]").unwrap();
    static ref SYSLOG_3164_DETECT: Regex = Regex::new(r"^[A-Z][a-z]{2} [ ]?\d{1,2} \d{2}:\d{2}:\d{2}").unwrap();
    static ref SYSLOG_5424_DETECT: Regex = Regex::new(r"^<\d+>1 \d{4}-").unwrap();
}

pub struct FormatDetectionResult {
    pub format: DetectedFormat,
    pub buffered_lines: Vec<String>,
}

pub fn detect_format<R: BufRead>(reader: &mut R, lines_to_read: usize) -> Result<FormatDetectionResult> {
    let mut buffer = Vec::new();
    let mut line_buf = String::new();
    
    // Read sample lines
    for _ in 0..lines_to_read {
        line_buf.clear();
        let bytes = reader.read_line(&mut line_buf)?;
        if bytes == 0 { break; }
        buffer.push(line_buf.trim_end().to_string());
    }

    if buffer.is_empty() {
        return Ok(FormatDetectionResult {
            format: DetectedFormat::Generic,
            buffered_lines: buffer,
        });
    }

    // Scoring
    let mut scores: std::collections::HashMap<DetectedFormat, usize> = std::collections::HashMap::new();

    for line in &buffer {
        if line.trim().is_empty() { continue; }
        
        if line.trim().starts_with('{') && line.trim().ends_with('}') {
            *scores.entry(DetectedFormat::JsonLines).or_default() += 1;
        }
        
        if NGINX_ERROR_DETECT.is_match(line) {
             *scores.entry(DetectedFormat::NginxError).or_default() += 1;
        }
        
        if APACHE_ERROR_DETECT.is_match(line) {
            *scores.entry(DetectedFormat::ApacheError).or_default() += 1;
        }
        
        // We skip Syslog for simple detection right now as requested, OR implement it but just don't default to it unless strong signal
        if SYSLOG_5424_DETECT.is_match(line) {
            *scores.entry(DetectedFormat::SyslogRfc5424).or_default() += 1;
        } else if SYSLOG_3164_DETECT.is_match(line) {
            *scores.entry(DetectedFormat::SyslogRfc3164).or_default() += 1;
        }
        
        // Access logs are hard to regex exactly without false positives, 
        // usually we try to parse them.
        // For now, let's Stick to specific formats or Generic.
    }

    let total_valid = buffer.iter().filter(|l| !l.trim().is_empty()).count();
    if total_valid == 0 {
         return Ok(FormatDetectionResult { format: DetectedFormat::Generic, buffered_lines: buffer });
    }

    // Find best format
    let mut best_format = DetectedFormat::Generic;
    let mut max_score = 0;

    for (fmt, score) in scores {
        if score > max_score {
            max_score = score;
            best_format = fmt;
        }
    }

    // Threshold: needs > 50% match
    if (max_score as f64) < (total_valid as f64 * 0.5) {
        best_format = DetectedFormat::Generic;
    }

    Ok(FormatDetectionResult {
        format: best_format,
        buffered_lines: buffer,
    })
}
