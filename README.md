# Soundrop Streaming Reports

A Rust application that processes streaming revenue report CSV files and generates comprehensive PDF reports with analytics and visualizations.

## Features

The application analyzes streaming data and generates a PDF report containing:

### Top 3 Rankings
- **By Streams:**
  - Top 3 Songs
  - Top 3 Streaming Platforms
  - Top 3 Countries

- **By Revenue:**
  - Top 3 Songs
  - Top 3 Streaming Platforms
  - Top 3 Countries

### Total Revenue Summaries
- Total revenue per Song Title
- Total revenue per Streaming Platform
- Total revenue per Country

### Detailed Breakdowns
- **For each Song:**
  - Revenue by Country
  - Revenue by Platform

- **For each Country:**
  - Revenue by Platform

## Installation

Ensure you have Rust installed (minimum version 1.72.1).

```bash
cargo build --release
```

## Usage

```bash
cargo run -- <input_csv_file> <output_pdf_file>
```

### Example

```bash
cargo run -- "example-data/81078_2026-01_Soundrop_2026 Jan.csv" report.pdf
```

Or using the compiled binary:

```bash
./target/release/soundrop-streaming-reports "example-data/81078_2026-01_Soundrop_2026 Jan.csv" report.pdf
```

## CSV Format

The application expects CSV files with the following columns:
- Statement Period
- Transaction Month
- Service (Streaming Platform)
- Country
- Track Title
- Quantity (number of streams)
- Amount Due in USD (revenue)
- And other standard Soundrop fields

## Testing

Run the comprehensive test suite:

```bash
cargo test
```

The test suite includes:
- Unit tests for all modules
- Integration tests for analytics functionality
- Edge case tests (empty records, zero revenue, etc.)
- Test data generation

## Project Structure

```
src/
├── lib.rs              # Library entry point
├── main.rs             # CLI application entry point
├── models.rs           # Data models and structures
├── parser.rs           # CSV parsing logic
├── analytics.rs        # Data aggregation and analytics
├── pdf_report.rs       # PDF generation
└── test_data_generator.rs  # Test data generation

tests/
└── integration_tests.rs    # Integration tests

example-data/
├── 81078_2026-01_Soundrop_2026 Jan.csv
├── 81078_2026-02_Soundrop_2026 Feb.csv
└── 81078_2026-03_Soundrop_2026 Mar.csv
```

## Dependencies

- `csv` - CSV parsing
- `serde` - Serialization/deserialization
- `printpdf` - PDF generation
- `rust_decimal` - Precise decimal arithmetic for financial calculations
- `anyhow` - Error handling
- `thiserror` - Error type definitions

## License

This project is provided as-is for processing Soundrop streaming revenue reports.
