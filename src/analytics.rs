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
    #[test]
    fn test_analytics_aggregation() {
        // Will be tested with generated test data
    }
}
