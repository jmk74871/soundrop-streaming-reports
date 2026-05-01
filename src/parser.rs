use crate::models::StreamingRecord;
use anyhow::{Context, Result};
use csv::ReaderBuilder;
use std::fs::File;
use std::path::Path;

pub fn parse_csv_file<P: AsRef<Path>>(path: P) -> Result<Vec<StreamingRecord>> {
    let file = File::open(path.as_ref())
        .with_context(|| format!("Failed to open file: {}", path.as_ref().display()))?;

    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(file);

    let mut records = Vec::new();

    for result in rdr.deserialize() {
        let record: StreamingRecord = result
            .with_context(|| "Failed to deserialize record")?;
        records.push(record);
    }

    Ok(records)
}

pub fn parse_multiple_files<P: AsRef<Path>>(paths: &[P]) -> Result<Vec<StreamingRecord>> {
    let mut all_records = Vec::new();

    for path in paths {
        let records = parse_csv_file(path)?;
        all_records.extend(records);
    }

    Ok(all_records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_csv_file_valid() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/minimal.csv");
        let records = parse_csv_file(path).unwrap();
        assert_eq!(records.len(), 3);
        assert_eq!(records[0].track_title, "Song A");
        assert_eq!(records[0].quantity, 100);
        assert_eq!(records[1].track_title, "Song B");
        assert_eq!(records[2].service, "Apple Music");
    }

    #[test]
    fn test_parse_csv_file_empty() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/empty.csv");
        let records = parse_csv_file(path).unwrap();
        assert!(records.is_empty());
    }

    #[test]
    fn test_parse_csv_file_missing() {
        let result = parse_csv_file("/nonexistent/path/that/does/not/exist.csv");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_multiple_files() {
        let path1 = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/minimal.csv");
        let path2 = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/empty.csv");
        let records = parse_multiple_files(&[path1, path2]).unwrap();
        assert_eq!(records.len(), 3);
    }

    #[test]
    fn test_parse_csv_unicode_titles() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/unicode_titles.csv");
        let records = parse_csv_file(path).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].track_title, "Été");
        assert_eq!(records[1].track_title, "日本語");
    }
}
