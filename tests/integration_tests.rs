use rust_decimal::Decimal;
use std::str::FromStr;

#[cfg(test)]
mod analytics_tests {
    use super::*;
    use soundrop_streaming_reports::analytics::Analytics;
    use soundrop_streaming_reports::models::*;

    fn create_test_records() -> Vec<StreamingRecord> {
        vec![
            StreamingRecord {
                statement_period: "2026-01".to_string(),
                transaction_month: "2025-10".to_string(),
                service: "Spotify".to_string(),
                country: "Germany".to_string(),
                label: "Test Label".to_string(),
                artist: "Test Artist".to_string(),
                release_title: "Test Album".to_string(),
                track_title: "Song A".to_string(),
                upc: "1234567890123".to_string(),
                isrc: "TEST1234567".to_string(),
                release_catalog_id: "CAT123".to_string(),
                track_catalog_id: "TRK123".to_string(),
                channel: "".to_string(),
                format: "Track".to_string(),
                quantity: 100,
                gross_revenue: Decimal::from_str("0.50").unwrap(),
                mechanical_royalties_deducted: Decimal::ZERO,
                contract_id: "140415".to_string(),
                net_revenue: Decimal::from_str("0.425").unwrap(),
                your_share_pct: Decimal::from_str("100").unwrap(),
                amount_due: Decimal::from_str("0.425").unwrap(),
                statement_total: "".to_string(),
                opening_balance: "".to_string(),
                closing_balance: "".to_string(),
            },
            StreamingRecord {
                statement_period: "2026-01".to_string(),
                transaction_month: "2025-10".to_string(),
                service: "Spotify".to_string(),
                country: "United States".to_string(),
                label: "Test Label".to_string(),
                artist: "Test Artist".to_string(),
                release_title: "Test Album".to_string(),
                track_title: "Song B".to_string(),
                upc: "1234567890124".to_string(),
                isrc: "TEST1234568".to_string(),
                release_catalog_id: "CAT124".to_string(),
                track_catalog_id: "TRK124".to_string(),
                channel: "".to_string(),
                format: "Track".to_string(),
                quantity: 200,
                gross_revenue: Decimal::from_str("1.00").unwrap(),
                mechanical_royalties_deducted: Decimal::ZERO,
                contract_id: "140415".to_string(),
                net_revenue: Decimal::from_str("0.85").unwrap(),
                your_share_pct: Decimal::from_str("100").unwrap(),
                amount_due: Decimal::from_str("0.85").unwrap(),
                statement_total: "".to_string(),
                opening_balance: "".to_string(),
                closing_balance: "".to_string(),
            },
            StreamingRecord {
                statement_period: "2026-01".to_string(),
                transaction_month: "2025-10".to_string(),
                service: "Apple Music".to_string(),
                country: "United States".to_string(),
                label: "Test Label".to_string(),
                artist: "Test Artist".to_string(),
                release_title: "Test Album".to_string(),
                track_title: "Song A".to_string(),
                upc: "1234567890123".to_string(),
                isrc: "TEST1234567".to_string(),
                release_catalog_id: "CAT123".to_string(),
                track_catalog_id: "TRK123".to_string(),
                channel: "".to_string(),
                format: "Track".to_string(),
                quantity: 50,
                gross_revenue: Decimal::from_str("0.30").unwrap(),
                mechanical_royalties_deducted: Decimal::ZERO,
                contract_id: "140415".to_string(),
                net_revenue: Decimal::from_str("0.255").unwrap(),
                your_share_pct: Decimal::from_str("100").unwrap(),
                amount_due: Decimal::from_str("0.255").unwrap(),
                statement_total: "".to_string(),
                opening_balance: "".to_string(),
                closing_balance: "".to_string(),
            },
        ]
    }

    #[test]
    fn test_aggregation_by_song() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let by_song = analytics.by_song();

        assert_eq!(by_song.len(), 2);

        let song_a = by_song.iter().find(|(k, _)| k.title == "Song A").unwrap();
        assert_eq!(song_a.1.total_streams, 150); // 100 + 50
        assert_eq!(song_a.1.total_revenue, Decimal::from_str("0.68").unwrap()); // 0.425 + 0.255

        let song_b = by_song.iter().find(|(k, _)| k.title == "Song B").unwrap();
        assert_eq!(song_b.1.total_streams, 200);
        assert_eq!(song_b.1.total_revenue, Decimal::from_str("0.85").unwrap());
    }

    #[test]
    fn test_aggregation_by_platform() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let by_platform = analytics.by_platform();

        assert_eq!(by_platform.len(), 2);

        let spotify = by_platform.iter().find(|(k, _)| k.platform == "Spotify").unwrap();
        assert_eq!(spotify.1.total_streams, 300); // 100 + 200

        let apple = by_platform.iter().find(|(k, _)| k.platform == "Apple Music").unwrap();
        assert_eq!(apple.1.total_streams, 50);
    }

    #[test]
    fn test_aggregation_by_country() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let by_country = analytics.by_country();

        assert_eq!(by_country.len(), 2);

        let us = by_country.iter().find(|(k, _)| k.country == "United States").unwrap();
        assert_eq!(us.1.total_streams, 250); // 200 + 50

        let de = by_country.iter().find(|(k, _)| k.country == "Germany").unwrap();
        assert_eq!(de.1.total_streams, 100);
    }

    #[test]
    fn test_top_songs_by_streams() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let top_songs = analytics.top_songs_by_streams(3);

        assert!(!top_songs.is_empty());
        assert_eq!(top_songs[0].key.title, "Song B");
        assert_eq!(top_songs[0].streams, 200);
    }

    #[test]
    fn test_top_songs_by_revenue() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let top_songs = analytics.top_songs_by_revenue(3);

        assert!(!top_songs.is_empty());
        assert_eq!(top_songs[0].key.title, "Song B");
    }

    #[test]
    fn test_top_platforms_by_streams() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let top_platforms = analytics.top_platforms_by_streams(3);

        assert!(!top_platforms.is_empty());
        assert_eq!(top_platforms[0].key.platform, "Spotify");
        assert_eq!(top_platforms[0].streams, 300);
    }

    #[test]
    fn test_top_platforms_by_revenue() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let top_platforms = analytics.top_platforms_by_revenue(3);

        assert!(!top_platforms.is_empty());
        assert_eq!(top_platforms[0].key.platform, "Spotify");
    }

    #[test]
    fn test_top_countries_by_streams() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let top_countries = analytics.top_countries_by_streams(3);

        assert!(!top_countries.is_empty());
        assert_eq!(top_countries[0].key.country, "United States");
        assert_eq!(top_countries[0].streams, 250);
    }

    #[test]
    fn test_top_countries_by_revenue() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let top_countries = analytics.top_countries_by_revenue(3);

        assert!(!top_countries.is_empty());
        assert_eq!(top_countries[0].key.country, "United States");
    }

    #[test]
    fn test_song_revenue_by_country() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let revenue_map = analytics.song_revenue_by_country("Song A");

        assert_eq!(revenue_map.len(), 2);
        assert!(revenue_map.contains_key(&CountryKey { country: "Germany".to_string() }));
        assert!(revenue_map.contains_key(&CountryKey { country: "United States".to_string() }));
    }

    #[test]
    fn test_song_revenue_by_platform() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let revenue_map = analytics.song_revenue_by_platform("Song A");

        assert_eq!(revenue_map.len(), 2);
        assert!(revenue_map.contains_key(&PlatformKey { platform: "Spotify".to_string() }));
        assert!(revenue_map.contains_key(&PlatformKey { platform: "Apple Music".to_string() }));
    }

    #[test]
    fn test_country_revenue_by_platform() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let revenue_map = analytics.country_revenue_by_platform("United States");

        assert_eq!(revenue_map.len(), 2);
        assert!(revenue_map.contains_key(&PlatformKey { platform: "Spotify".to_string() }));
        assert!(revenue_map.contains_key(&PlatformKey { platform: "Apple Music".to_string() }));
    }

    #[test]
    fn test_get_all_songs() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let songs = analytics.get_all_songs();

        assert_eq!(songs.len(), 2);
        assert!(songs.contains(&"Song A".to_string()));
        assert!(songs.contains(&"Song B".to_string()));
    }

    #[test]
    fn test_get_all_countries() {
        let records = create_test_records();
        let analytics = Analytics::new(records);
        let countries = analytics.get_all_countries();

        assert_eq!(countries.len(), 2);
        assert!(countries.contains(&"Germany".to_string()));
        assert!(countries.contains(&"United States".to_string()));
    }
}

#[cfg(test)]
mod edge_cases {
    use super::*;
    use soundrop_streaming_reports::analytics::Analytics;
    use soundrop_streaming_reports::models::*;

    #[test]
    fn test_empty_records() {
        let records: Vec<StreamingRecord> = vec![];
        let analytics = Analytics::new(records);

        assert_eq!(analytics.by_song().len(), 0);
        assert_eq!(analytics.by_platform().len(), 0);
        assert_eq!(analytics.by_country().len(), 0);
    }

    #[test]
    fn test_zero_revenue_records() {
        let records = vec![
            StreamingRecord {
                statement_period: "2026-01".to_string(),
                transaction_month: "2025-10".to_string(),
                service: "Spotify".to_string(),
                country: "Germany".to_string(),
                label: "Test Label".to_string(),
                artist: "Test Artist".to_string(),
                release_title: "Test Album".to_string(),
                track_title: "Song A".to_string(),
                upc: "1234567890123".to_string(),
                isrc: "TEST1234567".to_string(),
                release_catalog_id: "CAT123".to_string(),
                track_catalog_id: "TRK123".to_string(),
                channel: "".to_string(),
                format: "Track".to_string(),
                quantity: 100,
                gross_revenue: Decimal::ZERO,
                mechanical_royalties_deducted: Decimal::ZERO,
                contract_id: "140415".to_string(),
                net_revenue: Decimal::ZERO,
                your_share_pct: Decimal::from_str("100").unwrap(),
                amount_due: Decimal::ZERO,
                statement_total: "".to_string(),
                opening_balance: "".to_string(),
                closing_balance: "".to_string(),
            },
        ];

        let analytics = Analytics::new(records);
        let by_song = analytics.by_song();

        assert_eq!(by_song.len(), 1);
        let song = by_song.values().next().unwrap();
        assert_eq!(song.total_streams, 100);
        assert_eq!(song.total_revenue, Decimal::ZERO);
    }
}
