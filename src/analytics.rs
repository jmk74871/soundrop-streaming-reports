use crate::models::*;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::str::FromStr;

pub struct Analytics {
    records: Vec<StreamingRecord>,
}

impl Analytics {
    pub fn new(records: Vec<StreamingRecord>) -> Self {
        Self { records }
    }

    // Aggregate by song
    pub fn by_song(&self) -> HashMap<SongKey, StreamMetrics> {
        let mut map: HashMap<SongKey, StreamMetrics> = HashMap::new();

        for record in &self.records {
            let key = SongKey {
                title: record.track_title.clone(),
            };
            let entry = map.entry(key).or_insert_with(StreamMetrics::new);
            entry.add(record.quantity, record.amount_due);
        }

        map
    }

    // Aggregate by platform
    pub fn by_platform(&self) -> HashMap<PlatformKey, StreamMetrics> {
        let mut map: HashMap<PlatformKey, StreamMetrics> = HashMap::new();

        for record in &self.records {
            let key = PlatformKey {
                platform: record.service.clone(),
            };
            let entry = map.entry(key).or_insert_with(StreamMetrics::new);
            entry.add(record.quantity, record.amount_due);
        }

        map
    }

    // Aggregate by country
    pub fn by_country(&self) -> HashMap<CountryKey, StreamMetrics> {
        let mut map: HashMap<CountryKey, StreamMetrics> = HashMap::new();

        for record in &self.records {
            let key = CountryKey {
                country: record.country.clone(),
            };
            let entry = map.entry(key).or_insert_with(StreamMetrics::new);
            entry.add(record.quantity, record.amount_due);
        }

        map
    }

    // Get top N by streams
    pub fn top_songs_by_streams(&self, n: usize) -> Vec<RankedItem<SongKey>> {
        let mut items: Vec<_> = self
            .by_song()
            .into_iter()
            .map(|(key, metrics)| RankedItem {
                key,
                streams: metrics.total_streams,
                revenue: metrics.total_revenue,
            })
            .collect();

        items.sort_by(|a, b| b.streams.cmp(&a.streams).then_with(|| b.revenue.cmp(&a.revenue)));
        items.into_iter().take(n).collect()
    }

    pub fn top_songs_by_revenue(&self, n: usize) -> Vec<RankedItem<SongKey>> {
        let mut items: Vec<_> = self
            .by_song()
            .into_iter()
            .map(|(key, metrics)| RankedItem {
                key,
                streams: metrics.total_streams,
                revenue: metrics.total_revenue,
            })
            .collect();

        items.sort_by(|a, b| b.revenue.cmp(&a.revenue).then_with(|| b.streams.cmp(&a.streams)));
        items.into_iter().take(n).collect()
    }

    pub fn top_platforms_by_streams(&self, n: usize) -> Vec<RankedItem<PlatformKey>> {
        let mut items: Vec<_> = self
            .by_platform()
            .into_iter()
            .map(|(key, metrics)| RankedItem {
                key,
                streams: metrics.total_streams,
                revenue: metrics.total_revenue,
            })
            .collect();

        items.sort_by(|a, b| b.streams.cmp(&a.streams).then_with(|| b.revenue.cmp(&a.revenue)));
        items.into_iter().take(n).collect()
    }

    pub fn top_platforms_by_revenue(&self, n: usize) -> Vec<RankedItem<PlatformKey>> {
        let mut items: Vec<_> = self
            .by_platform()
            .into_iter()
            .map(|(key, metrics)| RankedItem {
                key,
                streams: metrics.total_streams,
                revenue: metrics.total_revenue,
            })
            .collect();

        items.sort_by(|a, b| b.revenue.cmp(&a.revenue).then_with(|| b.streams.cmp(&a.streams)));
        items.into_iter().take(n).collect()
    }

    pub fn top_countries_by_streams(&self, n: usize) -> Vec<RankedItem<CountryKey>> {
        let mut items: Vec<_> = self
            .by_country()
            .into_iter()
            .map(|(key, metrics)| RankedItem {
                key,
                streams: metrics.total_streams,
                revenue: metrics.total_revenue,
            })
            .collect();

        items.sort_by(|a, b| b.streams.cmp(&a.streams).then_with(|| b.revenue.cmp(&a.revenue)));
        items.into_iter().take(n).collect()
    }

    pub fn top_countries_by_revenue(&self, n: usize) -> Vec<RankedItem<CountryKey>> {
        let mut items: Vec<_> = self
            .by_country()
            .into_iter()
            .map(|(key, metrics)| RankedItem {
                key,
                streams: metrics.total_streams,
                revenue: metrics.total_revenue,
            })
            .collect();

        items.sort_by(|a, b| b.revenue.cmp(&a.revenue).then_with(|| b.streams.cmp(&a.streams)));
        items.into_iter().take(n).collect()
    }

    // Revenue by country for a specific song
    pub fn song_revenue_by_country(&self, song_title: &str) -> HashMap<CountryKey, StreamMetrics> {
        let mut map: HashMap<CountryKey, StreamMetrics> = HashMap::new();

        for record in &self.records {
            if record.track_title == song_title {
                let key = CountryKey {
                    country: record.country.clone(),
                };
                let entry = map.entry(key).or_insert_with(StreamMetrics::new);
                entry.add(record.quantity, record.amount_due);
            }
        }

        map
    }

    // Revenue by platform for a specific song
    pub fn song_revenue_by_platform(&self, song_title: &str) -> HashMap<PlatformKey, StreamMetrics> {
        let mut map: HashMap<PlatformKey, StreamMetrics> = HashMap::new();

        for record in &self.records {
            if record.track_title == song_title {
                let key = PlatformKey {
                    platform: record.service.clone(),
                };
                let entry = map.entry(key).or_insert_with(StreamMetrics::new);
                entry.add(record.quantity, record.amount_due);
            }
        }

        map
    }

    // Revenue by platform for a specific country
    pub fn country_revenue_by_platform(&self, country: &str) -> HashMap<PlatformKey, StreamMetrics> {
        let mut map: HashMap<PlatformKey, StreamMetrics> = HashMap::new();

        for record in &self.records {
            if record.country == country {
                let key = PlatformKey {
                    platform: record.service.clone(),
                };
                let entry = map.entry(key).or_insert_with(StreamMetrics::new);
                entry.add(record.quantity, record.amount_due);
            }
        }

        map
    }

    pub fn get_all_songs(&self) -> Vec<String> {
        let mut songs: Vec<_> = self.by_song().keys().map(|k| k.title.clone()).collect();
        songs.sort();
        songs
    }

    pub fn get_all_countries(&self) -> Vec<String> {
        let mut countries: Vec<_> = self.by_country().keys().map(|k| k.country.clone()).collect();
        countries.sort();
        countries
    }

    pub fn total_revenue(&self) -> Decimal {
        self.records.iter().map(|r| r.amount_due).sum()
    }

    pub fn opening_balance(&self) -> Decimal {
        // Get opening balance from first record that has one
        self.records.iter()
            .find_map(|r| {
                if !r.opening_balance.is_empty() {
                    Decimal::from_str(&r.opening_balance).ok()
                } else {
                    None
                }
            })
            .unwrap_or(Decimal::ZERO)
    }

    pub fn closing_balance(&self) -> Decimal {
        // Get closing balance from first record that has one
        self.records.iter()
            .find_map(|r| {
                if !r.closing_balance.is_empty() {
                    Decimal::from_str(&r.closing_balance).ok()
                } else {
                    None
                }
            })
            .unwrap_or_else(|| {
                // If no closing balance, calculate it as opening + total revenue
                self.opening_balance() + self.total_revenue()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn make_record(
        title: &str,
        service: &str,
        country: &str,
        qty: u32,
        amount: &str,
        opening: &str,
        closing: &str,
    ) -> StreamingRecord {
        StreamingRecord {
            statement_period: "2026-01".to_string(),
            transaction_month: "2025-10".to_string(),
            service: service.to_string(),
            country: country.to_string(),
            label: "Test Label".to_string(),
            artist: "Test Artist".to_string(),
            release_title: "Test Album".to_string(),
            track_title: title.to_string(),
            upc: "1234567890123".to_string(),
            isrc: "TEST1234567".to_string(),
            release_catalog_id: "CAT123".to_string(),
            track_catalog_id: "TRK123".to_string(),
            channel: "".to_string(),
            format: "Track".to_string(),
            quantity: qty,
            gross_revenue: Decimal::from_str(amount).unwrap(),
            mechanical_royalties_deducted: Decimal::ZERO,
            contract_id: "140415".to_string(),
            net_revenue: Decimal::from_str(amount).unwrap(),
            your_share_pct: Decimal::from_str("100").unwrap(),
            amount_due: Decimal::from_str(amount).unwrap(),
            statement_total: "".to_string(),
            opening_balance: opening.to_string(),
            closing_balance: closing.to_string(),
        }
    }

    #[test]
    fn test_analytics_aggregation() {
        let records = vec![
            make_record("Song A", "Spotify", "Germany", 100, "0.425", "", ""),
            make_record("Song B", "Spotify", "United States", 200, "0.85", "", ""),
        ];
        let analytics = Analytics::new(records);
        let by_song = analytics.by_song();
        assert_eq!(by_song.len(), 2);
        assert_eq!(analytics.total_revenue(), Decimal::from_str("1.275").unwrap());
    }

    #[test]
    fn test_analytics_empty() {
        let analytics = Analytics::new(vec![]);
        assert_eq!(analytics.by_song().len(), 0);
        assert_eq!(analytics.by_platform().len(), 0);
        assert_eq!(analytics.by_country().len(), 0);
        assert_eq!(analytics.total_revenue(), Decimal::ZERO);
        assert_eq!(analytics.opening_balance(), Decimal::ZERO);
        assert_eq!(analytics.closing_balance(), Decimal::ZERO);
    }

    #[test]
    fn test_opening_balance_from_record() {
        let records = vec![
            make_record("Song A", "Spotify", "Germany", 100, "0.425", "10.00", ""),
        ];
        let analytics = Analytics::new(records);
        assert_eq!(analytics.opening_balance(), Decimal::from_str("10.00").unwrap());
        assert_eq!(analytics.closing_balance(), Decimal::from_str("10.425").unwrap());
    }

    #[test]
    fn test_closing_balance_from_record() {
        let records = vec![
            make_record("Song A", "Spotify", "Germany", 100, "0.425", "", "99.99"),
        ];
        let analytics = Analytics::new(records);
        assert_eq!(analytics.opening_balance(), Decimal::ZERO);
        assert_eq!(analytics.closing_balance(), Decimal::from_str("99.99").unwrap());
    }

    #[test]
    fn test_top_songs_by_streams_tiebreaker() {
        // Two songs with same streams — revenue should break the tie
        let records = vec![
            make_record("Low Rev", "Spotify", "Germany", 100, "0.10", "", ""),
            make_record("High Rev", "Spotify", "Germany", 100, "0.50", "", ""),
        ];
        let analytics = Analytics::new(records);
        let top = analytics.top_songs_by_streams(1);
        assert_eq!(top[0].key.title, "High Rev");
    }

    #[test]
    fn test_top_songs_by_revenue_tiebreaker() {
        // Two songs with same revenue — streams should break the tie
        let records = vec![
            make_record("Low Streams", "Spotify", "Germany", 50, "0.50", "", ""),
            make_record("High Streams", "Spotify", "Germany", 200, "0.50", "", ""),
        ];
        let analytics = Analytics::new(records);
        let top = analytics.top_songs_by_revenue(1);
        assert_eq!(top[0].key.title, "High Streams");
    }

    #[test]
    fn test_song_revenue_by_country() {
        let records = vec![
            make_record("Song A", "Spotify", "Germany", 100, "0.425", "", ""),
            make_record("Song A", "Apple Music", "United States", 50, "0.255", "", ""),
            make_record("Song A", "Spotify", "France", 30, "0.15", "", ""),
        ];
        let analytics = Analytics::new(records);
        let by_country = analytics.song_revenue_by_country("Song A");
        assert_eq!(by_country.len(), 3);
    }

    #[test]
    fn test_get_all_songs_sorted() {
        let records = vec![
            make_record("Zebra", "Spotify", "Germany", 100, "0.425", "", ""),
            make_record("Apple", "Spotify", "Germany", 100, "0.425", "", ""),
            make_record("Mango", "Spotify", "Germany", 100, "0.425", "", ""),
        ];
        let analytics = Analytics::new(records);
        let songs = analytics.get_all_songs();
        assert_eq!(songs, vec!["Apple", "Mango", "Zebra"]);
    }
}
