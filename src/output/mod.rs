pub mod text;
pub mod json;
pub mod markdown;

use crate::aggregator::OutputSummary;
use crate::error::Result;
use std::io::Write;

pub fn render_summary<W: Write>(summary: &OutputSummary, format: &str, writer: &mut W, no_color: bool) -> Result<()> {
    match format.to_lowercase().as_str() {
        "json" => json::render(summary, writer),
        "markdown" | "md" => markdown::render(summary, writer),
        "text" | "txt" => text::render(summary, writer, no_color),
        _ => text::render(summary, writer, no_color), // Default to text
    }
}
