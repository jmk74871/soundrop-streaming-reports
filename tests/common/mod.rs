use rust_decimal::Decimal;
use soundrop_streaming_reports::models::StreamingRecord;
use std::str::FromStr;

/// Builds a single test record with customizable key fields.
pub fn make_record(
    track_title: &str,
    service: &str,
    country: &str,
    quantity: u32,
    amount_due: &str,
) -> StreamingRecord {
    StreamingRecord {
        statement_period: "2026-01".to_string(),
        transaction_month: "2025-10".to_string(),
        service: service.to_string(),
        country: country.to_string(),
        label: "Test Label".to_string(),
        artist: "Test Artist".to_string(),
        release_title: "Test Album".to_string(),
        track_title: track_title.to_string(),
        upc: "1234567890123".to_string(),
        isrc: "TEST1234567".to_string(),
        release_catalog_id: "CAT123".to_string(),
        track_catalog_id: "TRK123".to_string(),
        channel: "".to_string(),
        format: "Track".to_string(),
        quantity,
        gross_revenue: Decimal::from_str(amount_due).unwrap(),
        mechanical_royalties_deducted: Decimal::ZERO,
        contract_id: "140415".to_string(),
        net_revenue: Decimal::from_str(amount_due).unwrap(),
        your_share_pct: Decimal::from_str("100").unwrap(),
        amount_due: Decimal::from_str(amount_due).unwrap(),
        statement_total: "".to_string(),
        opening_balance: "".to_string(),
        closing_balance: "".to_string(),
    }
}

/// Builds the classic 3-record test set used across the suite.
pub fn create_test_records() -> Vec<StreamingRecord> {
    vec![
        // Song A on Spotify in Germany
        make_record("Song A", "Spotify", "Germany", 100, "0.425"),
        // Song B on Spotify in United States
        make_record("Song B", "Spotify", "United States", 200, "0.85"),
        // Song A on Apple Music in United States
        make_record("Song A", "Apple Music", "United States", 50, "0.255"),
    ]
}

/// Builds a large set of records to force multi-page PDF generation.
pub fn create_many_records(count: usize) -> Vec<StreamingRecord> {
    let mut records = Vec::with_capacity(count);
    for i in 0..count {
        let song = format!("Song {}", i);
        let platform = if i % 3 == 0 {
            "Spotify"
        } else if i % 3 == 1 {
            "Apple Music"
        } else {
            "YouTube Music"
        };
        let country = if i % 2 == 0 { "United States" } else { "Germany" };
        let amount = format!("{:.3}", 0.1 + (i as f64 * 0.01));
        records.push(make_record(&song, platform, country, 10 + i as u32, &amount));
    }
    records
}

/// Builds records with Unicode song titles.
pub fn create_unicode_records() -> Vec<StreamingRecord> {
    vec![
        make_record("Été", "Spotify", "France", 100, "0.50"),
        make_record("日本語", "Apple Music", "Japan", 200, "1.00"),
        make_record("🎵 Song", "Spotify", "United States", 50, "0.30"),
    ]
}
