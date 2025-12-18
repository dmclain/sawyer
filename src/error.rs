use thiserror::Error;

#[derive(Error, Debug)]
pub enum SawyerError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Format detection failed: no recognizable format in first {0} lines")]
    FormatDetectionFailed(usize),
    
    #[error("Invalid format specified: {0}")]
    InvalidFormat(String),
    
    #[error("Parse error on line {line_num}: {message}")]
    ParseError { line_num: usize, message: String },
    
    #[error("Output error: {0}")]
    OutputError(String),
}

pub type Result<T> = std::result::Result<T, SawyerError>;
