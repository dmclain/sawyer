# Sawyer

**Sawyer** is a blazing-fast, intelligent log summarizer for the LLM era. It digests massive log files, identifying patterns, deduplicating repetitive messages, and producing a compact summary suitable for Large Language Model (LLM) context windows or human consumption.

## Features

- **Auto-Detection**: Automatically identifies log formats (JSON, Nginx, Apache, Syslog, etc.).
- **Smart Aggregation**: Uses the **Drain** algorithm to cluster similar log messages into templates.
- **Probabilistic Stats**: Leveraging **HyperLogLog** and **Count-Min Sketch** (via `streaming_algorithms`) to track unique IPs and top paths with minimal memory footprint.
- **Flexible Output**: Generates reports in **Text** (colored), **JSON**, or **Markdown**.
- **Performance**: Built in Rust for speed and efficiency.

## Installation

Ensure you have Rust installed.

```bash
cargo install --path .
```

## Usage

Pipe your log files directly into `sawyer`.

```bash
# Basic usage (auto-detect format)
cat /var/log/nginx/error.log | sawyer

# Force a specific format
cat access.log | sawyer --format nginx-access

# Output as JSON
cat app.log | sawyer --output json > summary.json

# Only show errors
cat syslog | sawyer --errors-only
```

### Options

```text
Usage: sawyer [OPTIONS]

Options:
  -f, --format <FORMAT>          Force log format (syslog, nginx-error, apache-error, json, generic)
  -e, --errors-only              Only show error-level entries
  -n, --max-patterns <N>         Maximum unique patterns to show per severity level [default: 10]
  -s, --max-samples <N>          Maximum sample lines to keep per pattern [default: 3]
      --no-summary               Skip the general statistics summary section
  -o, --output <OUTPUT>          Output format: text, json, markdown [default: text]
      --detect-lines <N>         Number of lines to sample for format auto-detection [default: 1000]
      --no-color                 Disable colored output
  -h, --help                     Print help
  -V, --version                  Print version
```

## Supported Formats

- **Generic**: Fallback regex-based parser for standard timestamped logs.
- **JSON Lines**: Structured logs (e.g., bunyan, pino).
- **Syslog**: RFC 5424 and RFC 3164 (via `syslog_loose`).
- **Nginx Error**: Standard Nginx error logs.
- **Apache Error**: Apache 2.2/2.4 error logs.

## License

MIT
