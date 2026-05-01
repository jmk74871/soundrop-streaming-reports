use soundrop_streaming_reports::analytics::Analytics;
use soundrop_streaming_reports::pdf_report::PdfReportGenerator;
use common::{create_many_records, create_test_records, create_unicode_records};

mod common;

#[test]
fn test_pdf_generation_creates_valid_pdf() {
    let records = create_test_records();
    let analytics = Analytics::new(records);
    let generator = PdfReportGenerator::new(analytics);
    let tmp = tempfile::tempdir().unwrap();
    let pdf_path = tmp.path().join("report.pdf");

    generator.generate(pdf_path.to_str().unwrap()).unwrap();

    assert!(pdf_path.exists());
    let metadata = std::fs::metadata(&pdf_path).unwrap();
    assert!(metadata.len() > 0);

    // Parse back with lopdf
    let doc = lopdf::Document::load(&pdf_path).unwrap();
    assert!(doc.version.starts_with("1."));
    // Should have at least 1 page (typically 4+ with test data)
    assert!(!doc.get_pages().is_empty());
}

#[test]
fn test_pdf_generation_empty_records() {
    let analytics = Analytics::new(vec![]);
    let generator = PdfReportGenerator::new(analytics);
    let tmp = tempfile::tempdir().unwrap();
    let pdf_path = tmp.path().join("empty_report.pdf");

    generator.generate(pdf_path.to_str().unwrap()).unwrap();

    assert!(pdf_path.exists());
    let doc = lopdf::Document::load(&pdf_path).unwrap();
    assert!(!doc.get_pages().is_empty());
}

#[test]
fn test_pdf_generation_many_songs_multi_page() {
    let records = create_many_records(60);
    let analytics = Analytics::new(records);
    let generator = PdfReportGenerator::new(analytics);
    let tmp = tempfile::tempdir().unwrap();
    let pdf_path = tmp.path().join("multi_page_report.pdf");

    generator.generate(pdf_path.to_str().unwrap()).unwrap();

    let doc = lopdf::Document::load(&pdf_path).unwrap();
    // With 60 songs we should definitely have multiple pages
    let pages = doc.get_pages();
    assert!(
        pages.len() > 2,
        "Expected multiple pages for 60 songs, got {}",
        pages.len()
    );
}

#[test]
fn test_pdf_generation_unicode_song_titles() {
    let records = create_unicode_records();
    let analytics = Analytics::new(records);
    let generator = PdfReportGenerator::new(analytics);
    let tmp = tempfile::tempdir().unwrap();
    let pdf_path = tmp.path().join("unicode_report.pdf");

    // Unicode titles should not cause panics
    generator.generate(pdf_path.to_str().unwrap()).unwrap();

    assert!(pdf_path.exists());
    let doc = lopdf::Document::load(&pdf_path).unwrap();
    assert!(!doc.get_pages().is_empty());
}
