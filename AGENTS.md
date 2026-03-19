# AI Coding Assistant Guidelines

This document provides guidance for AI coding assistants working on the Soundrop Streaming Reports project.

## Project Overview

This is a Rust CLI application that processes streaming revenue CSV files from Soundrop and generates comprehensive PDF reports with analytics and visualizations.

**Purpose:** Parse Soundrop streaming revenue data, perform analytics, and produce detailed PDF reports showing top performers by streams/revenue, total summaries, and breakdowns by song, platform, and country.

## Project Structure

```
soundrop-streaming-reports/
├── src/
│   ├── lib.rs              # Library entry point - exports all modules
│   ├── main.rs             # CLI application - argument parsing and orchestration
│   ├── models.rs           # Data structures (StreamingRecord, etc.)
│   ├── parser.rs           # CSV parsing with serde
│   ├── analytics.rs        # Data aggregation and analytics engine
│   └── pdf_report.rs       # PDF generation using printpdf
├── tests/
│   └── integration_tests.rs # Integration tests
├── example-data/           # Sample CSV files for testing
├── Cargo.toml              # Project dependencies and metadata
└── README.md               # User-facing documentation
```

## Architecture & Design Principles

### Module Responsibilities

1. **models.rs** - Core data structures
   - `StreamingRecord`: Represents a single row from CSV
   - Uses `rust_decimal::Decimal` for financial precision
   - Implements serde traits for CSV deserialization

2. **parser.rs** - CSV parsing layer
   - Single public function: `parse_csv_file(path) -> Result<Vec<StreamingRecord>>`
   - Uses the `csv` crate with serde
   - Handles file I/O and parsing errors with `anyhow`

3. **analytics.rs** - Business logic and data aggregation
   - `Analytics` struct holds all computed metrics
   - Constructor performs all aggregations on initialization
   - Provides getters for top rankings and summaries
   - Uses `HashMap` for efficient aggregation

4. **pdf_report.rs** - Report generation
   - `PdfReportGenerator` wraps `Analytics` and generates PDF
   - Uses `printpdf` library for PDF creation
   - Single public method: `generate(output_path)`

5. **main.rs** - CLI orchestration
   - Argument parsing and validation
   - Calls parser → analytics → PDF generator pipeline
   - User-facing error messages

### Key Design Patterns

- **Error Handling:** Use `anyhow::Result` for functions that can fail. Use `thiserror` for custom error types if needed.
- **Ownership:** `Analytics` takes ownership of the parsed records. `PdfReportGenerator` borrows analytics data.
- **Decimal Precision:** Always use `rust_decimal::Decimal` for currency amounts, never `f64`.
- **Separation of Concerns:** Keep parsing, analytics, and PDF generation in separate modules.

## Coding Standards

### Rust Best Practices

1. **Idiomatic Rust**
   - Prefer iterators over loops where appropriate
   - Use `?` operator for error propagation
   - Follow Rust naming conventions (snake_case for functions/variables)
   - Use `&str` for borrowed strings, `String` for owned

2. **Dependencies**
   - Current Rust version: 1.94.0 (2026 edition)
   - Keep dependencies updated but use flexible version specifiers (e.g., `"1.0"` not `"=1.0.0"`)
   - Core dependencies: csv, serde, printpdf, rust_decimal, anyhow, thiserror, time

3. **Testing**
   - Write unit tests in the same file using `#[cfg(test)]`
   - Integration tests go in `tests/` directory
   - Test edge cases: empty data, zero revenue, single records
   - Use `cargo test` to run all tests

4. **Documentation**
   - Add doc comments (`///`) to public APIs
   - Include examples in doc comments where helpful
   - Keep README.md updated for user-facing changes

### Code Style

- **Formatting:** Use `rustfmt` (run via `cargo fmt`)
- **Linting:** Use `clippy` (run via `cargo clippy`)
- **Line Length:** Keep lines under 100 characters where reasonable
- **Comments:** Explain "why" not "what" - code should be self-documenting

## Common Tasks & Guidance

### Adding New Analytics

1. Add new field to `Analytics` struct in `analytics.rs`
2. Compute value in `Analytics::new()` constructor
3. Add getter method if needed
4. Update PDF report to display the new metric
5. Add tests in `tests/integration_tests.rs`

### Modifying CSV Parsing

1. Update `StreamingRecord` struct in `models.rs`
2. CSV column mapping is handled automatically by serde
3. Handle missing/optional fields with `Option<T>`
4. Test with actual Soundrop CSV files from `example-data/`

### Changing PDF Layout

1. All PDF generation logic is in `pdf_report.rs`
2. Uses `printpdf` crate - refer to its docs for API
3. Coordinates are in mm from bottom-left corner
4. Test with `cargo run -- example-data/[file].csv test_report.pdf`

### Performance Optimization

- Analytics aggregations run once at initialization
- Use `HashMap` for O(1) lookups during aggregation
- Consider using `hashbrown` if performance becomes critical
- Profile with `cargo build --release` and appropriate tools

## Testing Strategy

### Test Coverage Expectations

- **Unit Tests:** Test individual functions in each module
- **Integration Tests:** Test full pipeline (parse → analyze → report)
- **Edge Cases:** Empty data, malformed CSV, zero values, single records
- **Real Data:** Use example CSV files for realistic testing

### Running Tests

```bash
cargo test              # Run all tests
cargo test --lib        # Run library tests only
cargo test analytics    # Run tests matching "analytics"
```

## Common Pitfalls & Solutions

### Financial Precision
❌ **Don't:** Use `f64` for currency
```rust
let total: f64 = records.iter().map(|r| r.amount).sum();
```

✅ **Do:** Use `rust_decimal::Decimal`
```rust
let total: Decimal = records.iter().map(|r| r.amount).sum();
```

### Error Handling
❌ **Don't:** Use `.unwrap()` in production code
```rust
let file = File::open(path).unwrap();
```

✅ **Do:** Propagate errors with `?`
```rust
let file = File::open(path)?;
```

### CSV Column Names
- Soundrop CSV columns use spaces and mixed case
- Use `#[serde(rename = "Column Name")]` for field mapping
- Test with actual Soundrop files to verify column names

## When Modifying This Project

### Before Making Changes
1. Read the relevant module documentation
2. Check existing tests to understand behavior
3. Run `cargo test` to ensure everything works
4. Review the CSV format in README.md

### After Making Changes
1. Run `cargo fmt` to format code
2. Run `cargo clippy` to check for issues
3. Run `cargo test` to verify tests pass
4. Update README.md if user-facing behavior changed
5. Test with example data files if modifying parsing/analytics

### Adding New Features
1. Consider where the feature belongs architecturally
2. Keep modules focused on their single responsibility
3. Add tests for new functionality
4. Update this document if architecture changes
5. Document public APIs with doc comments

## Build & Development

```bash
# Development build
cargo build

# Release build (optimized)
cargo build --release

# Run with example data
cargo run -- "example-data/81078_2026-01_Soundrop_2026 Jan.csv" report.pdf

# Format code
cargo fmt

# Lint code
cargo clippy

# Check without building
cargo check
```

## Questions & Troubleshooting

### "CSV parsing fails"
- Check column names match Soundrop format exactly
- Verify CSV encoding (should be UTF-8)
- Look at `models.rs` field mappings with `#[serde(rename)]`

### "PDF generation fails"
- Ensure output directory exists
- Check file permissions
- Verify data isn't empty (causes issues with rankings)

### "Decimal arithmetic errors"
- Always use `Decimal::from_str()` or proper decimal constructors
- Don't convert to `f64` and back
- Use `rust_decimal` operations for all currency math

## Version Information

- **Rust Version:** 1.94.0 (updated March 2026)
- **Edition:** 2021
- **Minimum Rust:** 1.72.1 (but use latest stable)

## Additional Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [rust_decimal docs](https://docs.rs/rust_decimal/)
- [printpdf docs](https://docs.rs/printpdf/)
- [CSV crate docs](https://docs.rs/csv/)
