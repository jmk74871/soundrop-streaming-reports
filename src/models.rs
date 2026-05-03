use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StreamingRecord {
    #[serde(rename = "Statement Period")]
    pub statement_period: String,
    #[serde(rename = "Transaction Month")]
    pub transaction_month: String,
    #[serde(rename = "Service")]
    pub service: String,
    #[serde(rename = "Country")]
    pub country: String,
    #[serde(rename = "Label")]
    pub label: String,
    #[serde(rename = "Artist")]
    pub artist: String,
    #[serde(rename = "Release Title")]
    pub release_title: String,
    #[serde(rename = "Track Title")]
    pub track_title: String,
    #[serde(rename = "UPC")]
    pub upc: String,
    #[serde(rename = "ISRC")]
    pub isrc: String,
    #[serde(rename = "Release Catalog ID")]
    pub release_catalog_id: String,
    #[serde(rename = "Track Catalog ID")]
    pub track_catalog_id: String,
    #[serde(rename = "Channel")]
    pub channel: String,
    #[serde(rename = "Format")]
    pub format: String,
    #[serde(rename = "Quantity")]
    pub quantity: u32,
    #[serde(rename = "Gross Revenue in USD", deserialize_with = "deserialize_decimal")]
    pub gross_revenue: Decimal,
    #[serde(rename = "Mechanical Royalties Deducted", deserialize_with = "deserialize_decimal")]
    pub mechanical_royalties_deducted: Decimal,
    #[serde(rename = "Contract ID")]
    pub contract_id: String,
    #[serde(rename = "Net Revenue in USD", deserialize_with = "deserialize_decimal")]
    pub net_revenue: Decimal,
    #[serde(rename = "Your Share %", deserialize_with = "deserialize_decimal")]
    pub your_share_pct: Decimal,
    #[serde(rename = "Amount Due in USD", deserialize_with = "deserialize_decimal")]
    pub amount_due: Decimal,
    #[serde(rename = "Statement Total in USD")]
    pub statement_total: String,
    #[serde(rename = "Opening Balance in USD")]
    pub opening_balance: String,
    #[serde(rename = "Closing Balance in USD")]
    pub closing_balance: String,
}

fn deserialize_decimal<'de, D>(deserializer: D) -> Result<Decimal, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s: String = Deserialize::deserialize(deserializer)?;
    if s.is_empty() {
        Ok(Decimal::ZERO)
    } else {
        Decimal::from_str(&s).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SongKey {
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlatformKey {
    pub platform: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CountryKey {
    pub country: String,
}

#[derive(Debug, Clone)]
pub struct StreamMetrics {
    pub total_streams: u32,
    pub total_revenue: Decimal,
}

impl StreamMetrics {
    pub fn new() -> Self {
        Self {
            total_streams: 0,
            total_revenue: Decimal::ZERO,
        }
    }

    pub fn add(&mut self, streams: u32, revenue: Decimal) {
        self.total_streams += streams;
        self.total_revenue += revenue;
    }
}

impl Default for StreamMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RankedItem<K> {
    pub key: K,
    pub streams: u32,
    pub revenue: Decimal,
}
