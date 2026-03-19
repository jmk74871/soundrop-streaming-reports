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
    #[test]
    fn test_parse_csv_file() {
        // This will be tested with actual example data
    }
}
