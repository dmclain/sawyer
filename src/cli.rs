use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Force log format (syslog, nginx-access, nginx-error, apache-access, apache-error, json, generic)
    #[arg(short, long)]
    pub format: Option<String>,

    /// Only show error-level entries
    #[arg(short = 'e', long, default_value_t = false)]
    pub errors_only: bool,

    /// Maximum unique patterns to show per severity level
    #[arg(short = 'n', long, default_value_t = 10)]
    pub max_patterns: usize,

    /// Maximum sample lines to keep per pattern
    #[arg(short = 's', long, default_value_t = 3)]
    pub max_samples: usize,

    /// Skip the general statistics summary section
    #[arg(long, default_value_t = false)]
    pub no_summary: bool,

    /// Output format: text, json, markdown
    #[arg(short = 'o', long, default_value = "text")]
    pub output: String,

    /// Include debug information about parsing decisions
    #[arg(short, long, default_value_t = false)]
    pub verbose: bool,

    /// Number of lines to sample for format auto-detection
    #[arg(long, default_value_t = 1000)]
    pub detect_lines: usize,

    /// Disable colored output
    #[arg(long, default_value_t = false)]
    pub no_color: bool,
}
