# Harden Tests for PDF Report Generation

**Project:** `soundrop-streaming-reports`  
**Date:** 2026-05-01  
**Goal:** Eliminate the current PDF test vacuum and establish a multi-layered, maintainable test suite for the PDF generation pipeline.

---

## Current Context & Gaps

After inspecting the codebase:

| Module | Lines | Test Coverage | Notes |
|--------|-------|---------------|-------|
| `src/pdf_report.rs` | 363 | **0%** | Entirely untested. No unit or integration tests. |
| `src/parser.rs` | 43 | **0%** | Contains a stub test (`fn test_parse_csv_file { }`) that does nothing. |
| `src/analytics.rs` | 254 | **~0%** | Contains a stub test. All real coverage lives in `tests/integration_tests.rs`. |
| `tests/integration_tests.rs` | 314 | Good | Covers analytics aggregation, rankings, and edge cases (empty/zero revenue). **Does NOT touch PDF generation.** |

**Critical Risks:**
- The largest module (`pdf_report.rs`) has *no* automated safety net.
- Page-break logic (there are 7+ pagination checks) is untested and easy to regress.
- File I/O (`File::create`, `BufWriter`) is only exercised manually.
- Edge cases like empty data, Unicode song titles, or massive record counts could panic or produce malformed PDFs silently.

---

## Proposed Approach

Introduce three layers of testing:

1. **Unit tests** inside `pdf_report.rs` for pure helper methods (`add_section_title`, `add_ranked_items`, etc.) using mocked or minimal `Analytics` data.
2. **Integration tests** that generate real PDFs into temporary directories, then parse them back with `lopdf` to assert on page count, embedded text, and document structure.
3. **End-to-end / fixture tests** that feed real CSV-like data through `parse_csv_file → Analytics → PdfReportGenerator` and verify the PDF bytes are valid and non-empty.

Also backfill the stub tests in `parser.rs` and `analytics.rs` so the codebase matches the README's claim of "unit tests for all modules."

---

## Step-by-Step Plan

### Phase 1 — Test Infrastructure (no change to src logic)

**1.1 Add dev-dependencies to `Cargo.toml`**

```toml
[dev-dependencies]
lopdf = "0.34"          # PDF parsing/inspection of generated files
tempfile = "3.10"       # Temp directories for test outputs
assert_fs = "1.1"       # ergonomic temp file assertions (optional but nice)
predicates = "3.1"      # paired with assert_fs
```

**1.2 Create test fixtures directory**

```
tests/
├── fixtures/
│   ├── minimal.csv
│   ├── empty.csv
│   ├── unicode_titles.csv
│   └── many_songs.csv      # enough rows to force multi-page PDF
└── integration_tests.rs
```

**1.3 Add a test-data builder helper**

Create `tests/fixtures/mod.rs` (or inline helper in `tests/common/mod.rs`) that exposes:

```rust
pub fn build_records(count: usize) -> Vec<StreamingRecord> { ... }
pub fn build_empty_records() -> Vec<StreamingRecord> { vec![] }
pub fn build_unicode_records() -> Vec<StreamingRecord> { ... }
```

This avoids the current pattern of duplicating 30-field `StreamingRecord` literals in every test.

---

### Phase 2 — Unit Tests for `pdf_report.rs`

Add `#[cfg(test)]` module at the bottom of `src/pdf_report.rs`.

| Test | What it proves |
|------|----------------|
| `helper_add_section_title_reduces_y` | `add_section_title` returns `y - 8.0` |
| `helper_add_heading_reduces_y` | `add_heading` returns `y - 6.0` |
| `helper_add_ranked_items_reduces_y_by_5_per_item` | Correct vertical spacing for N items |
| `helper_add_totals_table_sorts_by_revenue_desc` | The internal `sort_by` on `total_revenue` works |
| `helper_add_revenue_table_indents_correctly` | X offset (`MARGIN + 15.0`) is applied |

**How:** These helpers need a `PdfDocumentReference` and `PdfLayerReference`. Use `printpdf::PdfDocument::new(...)` in each test, create a layer, and call the helper. The assertions are on the returned `y` coordinates and on the fact that `use_text` does not panic.

**Note:** `printpdf`'s `use_text` is write-only; we cannot easily introspect the layer in unit tests. Therefore these tests are primarily **smoke tests** ("does not panic and returns expected y"). The real validation happens in Phase 3 by parsing the saved PDF with `lopdf`.

---

### Phase 3 — Integration Tests with PDF Parsing (`lopdf`)

Extend `tests/integration_tests.rs` (or create `tests/pdf_integration_tests.rs`) with the following tests.

**3.1 Happy path: PDF is produced and readable**

```rust
#[test]
fn test_pdf_generation_creates_valid_pdf() {
    // Arrange
    let records = create_test_records();
    let analytics = Analytics::new(records);
    let generator = PdfReportGenerator::new(analytics);
    let tmp = tempfile::tempdir().unwrap();
    let pdf_path = tmp.path().join("report.pdf");

    // Act
    generator.generate(pdf_path.to_str().unwrap()).unwrap();

    // Assert
    assert!(pdf_path.exists());
    let metadata = std::fs::metadata(&pdf_path).unwrap();
    assert!(metadata.len() > 0);

    // Parse back with lopdf
    let doc = lopdf::Document::load(&pdf_path).unwrap();
    assert!(doc.version.starts_with("1."));
    assert_eq!(doc.get_pages().len(), expected_page_count);
}
```

**3.2 Empty records: PDF still valid**

```rust
#[test]
fn test_pdf_generation_empty_records() {
    let analytics = Analytics::new(vec![]);
    let generator = PdfReportGenerator::new(analytics);
    // ... generate and assert file exists, lopdf can open it
}
```

**3.3 Multi-page trigger: many songs force pagination**

Generate enough distinct songs (e.g., 50+) so the "Song Details" section exceeds one page. Assert:

```rust
let doc = lopdf::Document::load(&pdf_path).unwrap();
assert!(doc.get_pages().len() > 2); // at least Title+Summary, Details overflow, Country Details
```

**3.4 Unicode and special characters in titles**

Song titles with non-ASCII characters (e.g., "Été", "日本語", "🎵 Song") should not cause panics or corrupt PDFs. `printpdf` + built-in Helvetica supports limited Unicode; the test documents current behavior and guards against regressions.

**3.5 Revenue precision formatting**

Create a record with `amount_due = 0.00123` (or other sub-cent value). Generate PDF, then extract text with `lopdf` / `pdf-extract` if available, and assert the formatted string contains `"$0.001"` (or whatever the expected rounding is).

**Implementation note for text extraction:**
`lopdf` can traverse the page content streams but extracting plain text is non-trivial. A pragmatic heuristic:
- Use `lopdf` to verify page count, catalog presence, and object structure.
- If text extraction is too complex, add `pdf-extract` crate as an additional dev-dependency, or shell out to `pdftotext` (if available in CI) and grep the output.

**CI consideration:** If `pdftotext` is unavailable, rely on `lopdf` structural checks + file-size sanity checks.

---

### Phase 4 — Parser & Analytics Backfill

**4.1 `parser.rs` — real CSV fixture test**

Replace the stub with:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_parse_csv_file_valid() {
        let mut tmpfile = tempfile::NamedTempFile::new().unwrap();
        writeln!(tmpfile, "Statement Period,Transaction Month,Service,Country,Label,Artist,Release Title,Track Title,UPC,ISRC,Release Catalog ID,Track Catalog ID,Channel,Format,Quantity,Gross Revenue in USD,Mechanical Royalties Deducted,Contract ID,Net Revenue in USD,Your Share %,Amount Due in USD,Statement Total in USD,Opening Balance in USD,Closing Balance in USD").unwrap();
        writeln!(tmpfile, "2026-01,2025-10,Spotify,Germany,Label,Artist,Album,Song A,123,isrc,rel,trk,,Track,100,0.50,0,123,0.425,100,0.425,,,").unwrap();

        let records = parse_csv_file(tmpfile.path()).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].track_title, "Song A");
        assert_eq!(records[0].quantity, 100);
    }

    #[test]
    fn test_parse_csv_file_missing_file() {
        let result = parse_csv_file("/nonexistent/path.csv");
        assert!(result.is_err());
    }
}
```

**4.2 `analytics.rs` — move or duplicate top tests**

Move some of the existing analytics tests from `tests/integration_tests.rs` into `analytics.rs`'s `#[cfg(test)]` module as true unit tests, or at least backfill the stub with meaningful assertions so that `cargo test --lib` exercises analytics logic directly.

---

### Phase 5 — Edge Cases & Robustness

| Scenario | Test File | Assertion |
|----------|-----------|-----------|
| Zero revenue records | `integration_tests.rs` | PDF generates; totals show `$0.000` |
| Single record | new test | PDF is 1 page; all sections present |
| Very long song title (200+ chars) | new test | Does not panic; text may truncate or overflow (document behavior) |
| Negative revenue (if possible in data) | new test | `Decimal` handles it; PDF renders `-$x.xxx` |
| Output path is a read-only directory | new test | `generator.generate()` returns `Err` |
| Output path parent does not exist | new test | `File::create` behavior (likely fails) |

---

## Files Likely to Change

| File | Change Type |
|------|-------------|
| `Cargo.toml` | Add `[dev-dependencies]` |
| `src/pdf_report.rs` | Add `#[cfg(test)]` module with unit/smoke tests |
| `src/parser.rs` | Replace stub test with real fixture tests |
| `src/analytics.rs` | Replace stub test with real unit tests |
| `tests/integration_tests.rs` | Add PDF generation + lopdf validation tests |
| `tests/fixtures/*.csv` | **New** — CSV fixtures for parser tests |
| `tests/common/mod.rs` (optional) | **New** — shared test-data builders |
| `README.md` | Update "Testing" section if commands or features change |

---

## Tests / Validation

After implementation, the following commands should all pass and show meaningful coverage:

```bash
# Unit tests (including pdf_report, parser, analytics)
cargo test --lib

# Integration tests (including PDF round-trip validation)
cargo test --test integration_tests

# Full suite
cargo test

# Lint check
cargo clippy --all-targets --all-features

# Format check
cargo fmt -- --check
```

**Exit criteria:**
- `pdf_report.rs` has > 80% line coverage from unit + integration tests.
- Every `Result` return path in `PdfReportGenerator::generate` is exercised at least once (success, empty data, read-only output dir).
- `parser.rs` tests cover happy path, missing file, and malformed CSV (if `csv` crate error behavior is testable).
- CI (or local `cargo test`) does not require manual steps or real Soundrop CSV files.

---

## Risks, Tradeoffs, and Open Questions

1. **`printpdf` + `lopdf` compatibility:** Both crates manipulate PDF structures but from opposite directions. `lopdf` should be able to load any valid PDF produced by `printpdf`, but version quirks are possible. Mitigation: start with structural checks (page count, object presence) before attempting deep text extraction.

2. **Text extraction complexity:** Extracting exact text strings from a `printpdf`-generated PDF for content assertions is harder than it looks (font encoding, content-stream operators). Tradeoff: structural validation is high value and easy; exact text matching is lower priority unless `pdf-extract` or `pdftotext` is added.

3. **Test runtime:** Generating and parsing PDFs is slower than pure analytics tests. If the suite grows large, consider gating heavy PDF integration tests behind a feature flag (e.g., `#[cfg(feature = "pdf-integration-tests")]`) so `cargo test` stays fast by default.

4. **Unicode handling:** The built-in Helvetica font has limited glyph coverage. Unicode song titles may silently render as missing glyphs. Decide whether to:
   - Document this limitation,
   - Switch to an embedded TTF font with broader coverage, or
   - Sanitize/alert on unsupported characters.

5. **No Rust toolchain on this machine:** I could not run `cargo test` locally. Whoever implements this plan should verify the first `lopdf` proof-of-concept test passes before expanding the suite.
