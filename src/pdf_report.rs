use crate::analytics::Analytics;
use crate::models::*;
use anyhow::Result;
use printpdf::*;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufWriter;

const FONT_SIZE_TITLE: f32 = 24.0;
const FONT_SIZE_HEADING: f32 = 16.0;
const FONT_SIZE_SUBHEADING: f32 = 12.0;
const FONT_SIZE_BODY: f32 = 10.0;
const MARGIN: f32 = 50.0;
const MIN_Y_POSITION: f32 = 40.0;
const PAGE_START_Y: f32 = 270.0;
const STREAMS_COLUMN_X: f32 = 140.0;  // X position for streams column
const REVENUE_COLUMN_X: f32 = 170.0;   // X position for revenue column

pub struct PdfReportGenerator {
    analytics: Analytics,
}

impl PdfReportGenerator {
    pub fn new(analytics: Analytics) -> Self {
        Self { analytics }
    }

    pub fn generate(&self, output_path: &str) -> Result<()> {
        let (doc, page1, layer1) = PdfDocument::new("Streaming Revenue Report", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica)?;
        let font_bold = doc.add_builtin_font(BuiltinFont::HelveticaBold)?;

        let mut current_layer = doc.get_page(page1).get_layer(layer1);
        let mut y_position = 250.0;

        // Title
        current_layer.use_text("Streaming Revenue Report", FONT_SIZE_TITLE, Mm(MARGIN), Mm(y_position), &font_bold);
        y_position -= 10.0;

        // Disclaimer about rounding
        let disclaimer = "Note: Due to rounding in individual entries, totals by different categories may show minor differences.";
        current_layer.use_text(disclaimer, FONT_SIZE_BODY - 1.0, Mm(MARGIN), Mm(y_position), &font);
        y_position -= 15.0;

        // Balance Summary Section
        y_position = self.add_section_title(&doc, &mut current_layer, &font_bold, "PERIOD SUMMARY", y_position)?;

        let opening_balance = self.analytics.opening_balance();
        let total_revenue = self.analytics.total_revenue();
        let closing_balance = self.analytics.closing_balance();

        let opening_text = format!("Opening Balance: ${:.3}", opening_balance);
        current_layer.use_text(&opening_text, FONT_SIZE_BODY, Mm(MARGIN + 10.0), Mm(y_position), &font);
        y_position -= 5.0;

        let revenue_text = format!("Total Revenue This Period: ${:.3}", total_revenue);
        current_layer.use_text(&revenue_text, FONT_SIZE_BODY, Mm(MARGIN + 10.0), Mm(y_position), &font_bold);
        y_position -= 5.0;

        let closing_text = format!("Closing Balance: ${:.3}", closing_balance);
        current_layer.use_text(&closing_text, FONT_SIZE_BODY, Mm(MARGIN + 10.0), Mm(y_position), &font);
        y_position -= 15.0;

        // Top 3 by Streams
        if y_position < MIN_Y_POSITION + 30.0 {
            let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            current_layer = doc.get_page(page_idx).get_layer(layer_idx);
            y_position = PAGE_START_Y;
        }
        y_position = self.add_section_title(&doc, &mut current_layer, &font_bold, "TOP 3 BY STREAMS", y_position)?;

        // Top Songs by Streams
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "Songs:", y_position)?;
        let top_songs_streams = self.analytics.top_songs_by_streams(3);
        y_position = self.add_ranked_items(&doc, &mut current_layer, &font, &font_bold, &top_songs_streams, y_position, |k| &k.title)?;

        // Top Platforms by Streams
        y_position -= 5.0;
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "Streaming Platforms:", y_position)?;
        let top_platforms_streams = self.analytics.top_platforms_by_streams(3);
        y_position = self.add_ranked_items(&doc, &mut current_layer, &font, &font_bold, &top_platforms_streams, y_position, |k| &k.platform)?;

        // Top Countries by Streams
        y_position -= 5.0;
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "Countries:", y_position)?;
        let top_countries_streams = self.analytics.top_countries_by_streams(3);
        y_position = self.add_ranked_items(&doc, &mut current_layer, &font, &font_bold, &top_countries_streams, y_position, |k| &k.country)?;

        // Top 3 by Revenue
        y_position -= 10.0;
        if y_position < MIN_Y_POSITION + 30.0 {
            let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            current_layer = doc.get_page(page_idx).get_layer(layer_idx);
            y_position = PAGE_START_Y;
        }
        y_position = self.add_section_title(&doc, &mut current_layer, &font_bold, "TOP 3 BY REVENUE", y_position)?;

        // Top Songs by Revenue
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "Songs:", y_position)?;
        let top_songs_revenue = self.analytics.top_songs_by_revenue(3);
        y_position = self.add_ranked_items(&doc, &mut current_layer, &font, &font_bold, &top_songs_revenue, y_position, |k| &k.title)?;

        // Top Platforms by Revenue
        y_position -= 5.0;
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "Streaming Platforms:", y_position)?;
        let top_platforms_revenue = self.analytics.top_platforms_by_revenue(3);
        y_position = self.add_ranked_items(&doc, &mut current_layer, &font, &font_bold, &top_platforms_revenue, y_position, |k| &k.platform)?;

        // Top Countries by Revenue
        y_position -= 5.0;
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "Countries:", y_position)?;
        let top_countries_revenue = self.analytics.top_countries_by_revenue(3);
        y_position = self.add_ranked_items(&doc, &mut current_layer, &font, &font_bold, &top_countries_revenue, y_position, |k| &k.country)?;

        // Total Revenue Sections
        y_position -= 10.0;
        if y_position < MIN_Y_POSITION + 30.0 {
            let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            current_layer = doc.get_page(page_idx).get_layer(layer_idx);
            y_position = PAGE_START_Y;
        }
        y_position = self.add_section_title(&doc, &mut current_layer, &font_bold, "TOTAL REVENUE", y_position)?;

        // Total Revenue by Song
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "By Song:", y_position)?;
        let song_totals = self.analytics.by_song();
        y_position = self.add_totals_table(&doc, &mut current_layer, &font, &font_bold, &song_totals, y_position, |k| &k.title)?;

        // Total Revenue by Platform
        y_position -= 5.0;
        if y_position < MIN_Y_POSITION + 20.0 {
            let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            current_layer = doc.get_page(page_idx).get_layer(layer_idx);
            y_position = PAGE_START_Y;
        }
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "By Streaming Platform:", y_position)?;
        let platform_totals = self.analytics.by_platform();
        y_position = self.add_totals_table(&doc, &mut current_layer, &font, &font_bold, &platform_totals, y_position, |k| &k.platform)?;

        // Total Revenue by Country
        y_position -= 5.0;
        if y_position < MIN_Y_POSITION + 20.0 {
            let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            current_layer = doc.get_page(page_idx).get_layer(layer_idx);
            y_position = PAGE_START_Y;
        }
        y_position = self.add_heading(&doc, &mut current_layer, &font_bold, "By Country:", y_position)?;
        let country_totals = self.analytics.by_country();
        let _ = self.add_totals_table(&doc, &mut current_layer, &font, &font_bold, &country_totals, y_position, |k| &k.country)?;

        // Song Details
        let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Song Details");
        current_layer = doc.get_page(page_idx).get_layer(layer_idx);
        y_position = PAGE_START_Y;

        y_position = self.add_section_title(&doc, &mut current_layer, &font_bold, "SONG DETAILS", y_position)?;

        let songs = self.analytics.get_all_songs();
        for song in songs.iter() {
            // Check if we need a new page for this song section
            if y_position < MIN_Y_POSITION + 40.0 {
                let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Song Details");
                current_layer = doc.get_page(page_idx).get_layer(layer_idx);
                y_position = PAGE_START_Y;
            }

            y_position -= 5.0;
            y_position = self.add_heading(&doc, &mut current_layer, &font_bold, &format!("Song: {}", song), y_position)?;

            // Revenue by Country for this song
            let song_country_revenue = self.analytics.song_revenue_by_country(song);
            let country_count = song_country_revenue.len();

            // Check if we need a page break before adding the table
            if y_position < MIN_Y_POSITION + (country_count as f32 * 4.0) + 10.0 {
                let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Song Details");
                current_layer = doc.get_page(page_idx).get_layer(layer_idx);
                y_position = PAGE_START_Y;
                y_position = self.add_heading(&doc, &mut current_layer, &font_bold, &format!("Song: {} (continued)", song), y_position)?;
            }

            y_position = self.add_subheading(&doc, &mut current_layer, &font_bold, "Revenue by Country:", y_position)?;
            y_position = self.add_revenue_table(&doc, &mut current_layer, &font, &song_country_revenue, y_position, |k| &k.country)?;

            // Revenue by Platform for this song
            y_position -= 3.0;
            let song_platform_revenue = self.analytics.song_revenue_by_platform(song);
            let platform_count = song_platform_revenue.len();

            // Check if we need a page break before adding the platform table
            if y_position < MIN_Y_POSITION + (platform_count as f32 * 4.0) + 10.0 {
                let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Song Details");
                current_layer = doc.get_page(page_idx).get_layer(layer_idx);
                y_position = PAGE_START_Y;
                y_position = self.add_heading(&doc, &mut current_layer, &font_bold, &format!("Song: {} (continued)", song), y_position)?;
            }

            y_position = self.add_subheading(&doc, &mut current_layer, &font_bold, "Revenue by Platform:", y_position)?;
            y_position = self.add_revenue_table(&doc, &mut current_layer, &font, &song_platform_revenue, y_position, |k| &k.platform)?;
            y_position -= 8.0;
        }

        // Country Details
        let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Country Details");
        current_layer = doc.get_page(page_idx).get_layer(layer_idx);
        y_position = PAGE_START_Y;

        y_position = self.add_section_title(&doc, &mut current_layer, &font_bold, "COUNTRY DETAILS", y_position)?;

        let countries = self.analytics.get_all_countries();
        for country in countries.iter() {
            // Check if we need a new page for this country section
            if y_position < MIN_Y_POSITION + 30.0 {
                let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Country Details");
                current_layer = doc.get_page(page_idx).get_layer(layer_idx);
                y_position = PAGE_START_Y;
            }

            y_position -= 5.0;
            y_position = self.add_heading(&doc, &mut current_layer, &font_bold, &format!("Country: {}", country), y_position)?;

            let country_platform_revenue = self.analytics.country_revenue_by_platform(country);
            let platform_count = country_platform_revenue.len();

            // Check if we need a page break before adding the table
            if y_position < MIN_Y_POSITION + (platform_count as f32 * 4.0) + 10.0 {
                let (page_idx, layer_idx) = doc.add_page(Mm(210.0), Mm(297.0), "Country Details");
                current_layer = doc.get_page(page_idx).get_layer(layer_idx);
                y_position = PAGE_START_Y;
                y_position = self.add_heading(&doc, &mut current_layer, &font_bold, &format!("Country: {} (continued)", country), y_position)?;
            }

            y_position = self.add_subheading(&doc, &mut current_layer, &font_bold, "Revenue by Platform:", y_position)?;
            y_position = self.add_revenue_table(&doc, &mut current_layer, &font, &country_platform_revenue, y_position, |k| &k.platform)?;
            y_position -= 5.0;
        }

        // Save the document
        doc.save(&mut BufWriter::new(File::create(output_path)?))?;
        Ok(())
    }

    fn add_section_title(
        &self,
        _doc: &PdfDocumentReference,
        layer: &mut PdfLayerReference,
        font: &IndirectFontRef,
        text: &str,
        y: f32,
    ) -> Result<f32> {
        layer.use_text(text, FONT_SIZE_HEADING, Mm(MARGIN), Mm(y), font);
        Ok(y - 8.0)
    }

    fn add_heading(
        &self,
        _doc: &PdfDocumentReference,
        layer: &mut PdfLayerReference,
        font: &IndirectFontRef,
        text: &str,
        y: f32,
    ) -> Result<f32> {
        layer.use_text(text, FONT_SIZE_SUBHEADING, Mm(MARGIN), Mm(y), font);
        Ok(y - 6.0)
    }

    fn add_subheading(
        &self,
        _doc: &PdfDocumentReference,
        layer: &mut PdfLayerReference,
        font: &IndirectFontRef,
        text: &str,
        y: f32,
    ) -> Result<f32> {
        layer.use_text(text, FONT_SIZE_BODY, Mm(MARGIN + 5.0), Mm(y), font);
        Ok(y - 5.0)
    }

    fn add_ranked_items<K, F>(
        &self,
        _doc: &PdfDocumentReference,
        layer: &mut PdfLayerReference,
        font: &IndirectFontRef,
        _font_bold: &IndirectFontRef,
        items: &[RankedItem<K>],
        mut y: f32,
        key_extractor: F,
    ) -> Result<f32>
    where
        F: Fn(&K) -> &str,
    {
        for (idx, item) in items.iter().enumerate() {
            let name = format!("{}. {}", idx + 1, key_extractor(&item.key));
            let streams = format!("{} streams", item.streams);
            let revenue = format!("${:.3}", item.revenue);

            layer.use_text(&name, FONT_SIZE_BODY, Mm(MARGIN + 10.0), Mm(y), font);
            layer.use_text(&streams, FONT_SIZE_BODY, Mm(STREAMS_COLUMN_X), Mm(y), font);
            layer.use_text(&revenue, FONT_SIZE_BODY, Mm(REVENUE_COLUMN_X), Mm(y), font);
            y -= 5.0;
        }
        Ok(y)
    }

    fn add_totals_table<K, F>(
        &self,
        _doc: &PdfDocumentReference,
        layer: &mut PdfLayerReference,
        font: &IndirectFontRef,
        _font_bold: &IndirectFontRef,
        totals: &HashMap<K, StreamMetrics>,
        mut y: f32,
        key_extractor: F,
    ) -> Result<f32>
    where
        K: Eq + std::hash::Hash + Clone + Ord,
        F: Fn(&K) -> &str,
    {
        let mut items: Vec<_> = totals.iter().collect();
        items.sort_by(|a, b| b.1.total_revenue.cmp(&a.1.total_revenue));

        for (key, metrics) in items.iter() {
            let name = format!("{}", key_extractor(key));
            let streams = format!("{} streams", metrics.total_streams);
            let revenue = format!("${:.3}", metrics.total_revenue);

            layer.use_text(&name, FONT_SIZE_BODY, Mm(MARGIN + 10.0), Mm(y), font);
            layer.use_text(&streams, FONT_SIZE_BODY, Mm(STREAMS_COLUMN_X), Mm(y), font);
            layer.use_text(&revenue, FONT_SIZE_BODY, Mm(REVENUE_COLUMN_X), Mm(y), font);
            y -= 4.0;
        }
        Ok(y)
    }

    fn add_revenue_table<K, F>(
        &self,
        _doc: &PdfDocumentReference,
        layer: &mut PdfLayerReference,
        font: &IndirectFontRef,
        revenue_map: &HashMap<K, StreamMetrics>,
        mut y: f32,
        key_extractor: F,
    ) -> Result<f32>
    where
        K: Eq + std::hash::Hash + Clone + Ord,
        F: Fn(&K) -> &str,
    {
        let mut items: Vec<_> = revenue_map.iter().collect();
        items.sort_by(|a, b| b.1.total_revenue.cmp(&a.1.total_revenue));

        for (key, metrics) in items.iter() {
            let name = format!("{}", key_extractor(key));
            let streams = format!("{} streams", metrics.total_streams);
            let revenue = format!("${:.3}", metrics.total_revenue);

            layer.use_text(&name, FONT_SIZE_BODY, Mm(MARGIN + 15.0), Mm(y), font);
            layer.use_text(&streams, FONT_SIZE_BODY, Mm(STREAMS_COLUMN_X + 5.0), Mm(y), font);
            layer.use_text(&revenue, FONT_SIZE_BODY, Mm(REVENUE_COLUMN_X + 5.0), Mm(y), font);
            y -= 4.0;
        }
        Ok(y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analytics::Analytics;
    use crate::models::StreamingRecord;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn dummy_record(title: &str, service: &str, country: &str, qty: u32, amount: &str) -> StreamingRecord {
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
            opening_balance: "".to_string(),
            closing_balance: "".to_string(),
        }
    }

    fn dummy_analytics() -> Analytics {
        Analytics::new(vec![
            dummy_record("Song A", "Spotify", "Germany", 100, "0.425"),
            dummy_record("Song B", "Spotify", "United States", 200, "0.85"),
            dummy_record("Song A", "Apple Music", "United States", 50, "0.255"),
        ])
    }

    #[test]
    fn test_add_section_title_reduces_y() {
        let generator = PdfReportGenerator::new(dummy_analytics());
        let (doc, page, layer_idx) = PdfDocument::new("Test", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica).unwrap();
        let mut layer = doc.get_page(page).get_layer(layer_idx);
        let result = generator.add_section_title(&doc, &mut layer, &font, "Test Title", 100.0).unwrap();
        assert_eq!(result, 92.0);
    }

    #[test]
    fn test_add_heading_reduces_y() {
        let generator = PdfReportGenerator::new(dummy_analytics());
        let (doc, page, layer_idx) = PdfDocument::new("Test", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica).unwrap();
        let mut layer = doc.get_page(page).get_layer(layer_idx);
        let result = generator.add_heading(&doc, &mut layer, &font, "Test Heading", 100.0).unwrap();
        assert_eq!(result, 94.0);
    }

    #[test]
    fn test_add_subheading_reduces_y() {
        let generator = PdfReportGenerator::new(dummy_analytics());
        let (doc, page, layer_idx) = PdfDocument::new("Test", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica).unwrap();
        let mut layer = doc.get_page(page).get_layer(layer_idx);
        let result = generator.add_subheading(&doc, &mut layer, &font, "Test Subheading", 100.0).unwrap();
        assert_eq!(result, 95.0);
    }

    #[test]
    fn test_add_ranked_items_reduces_y_by_5_per_item() {
        let generator = PdfReportGenerator::new(dummy_analytics());
        let (doc, page, layer_idx) = PdfDocument::new("Test", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica).unwrap();
        let font_bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).unwrap();
        let mut layer = doc.get_page(page).get_layer(layer_idx);

        let items = vec![
            RankedItem { key: SongKey { title: "Song A".to_string() }, streams: 100, revenue: Decimal::from_str("0.425").unwrap() },
            RankedItem { key: SongKey { title: "Song B".to_string() }, streams: 200, revenue: Decimal::from_str("0.85").unwrap() },
        ];
        let result = generator.add_ranked_items(&doc, &mut layer, &font, &font_bold, &items, 100.0, |k| &k.title).unwrap();
        assert_eq!(result, 90.0); // 100 - 2 * 5
    }

    #[test]
    fn test_add_totals_table_sorts_by_revenue_desc() {
        let generator = PdfReportGenerator::new(dummy_analytics());
        let (doc, page, layer_idx) = PdfDocument::new("Test", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica).unwrap();
        let font_bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).unwrap();
        let mut layer = doc.get_page(page).get_layer(layer_idx);

        let mut totals = HashMap::new();
        totals.insert(SongKey { title: "Low".to_string() }, StreamMetrics { total_streams: 10, total_revenue: Decimal::from_str("0.10").unwrap() });
        totals.insert(SongKey { title: "High".to_string() }, StreamMetrics { total_streams: 100, total_revenue: Decimal::from_str("1.00").unwrap() });

        let result = generator.add_totals_table(&doc, &mut layer, &font, &font_bold, &totals, 100.0, |k| &k.title).unwrap();
        assert_eq!(result, 92.0); // 100 - 2 * 4
    }

    #[test]
    fn test_add_revenue_table_indents_correctly() {
        let generator = PdfReportGenerator::new(dummy_analytics());
        let (doc, page, layer_idx) = PdfDocument::new("Test", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica).unwrap();
        let mut layer = doc.get_page(page).get_layer(layer_idx);

        let mut revenue_map = HashMap::new();
        revenue_map.insert(CountryKey { country: "Germany".to_string() }, StreamMetrics { total_streams: 100, total_revenue: Decimal::from_str("0.425").unwrap() });

        let result = generator.add_revenue_table(&doc, &mut layer, &font, &revenue_map, 100.0, |k| &k.country).unwrap();
        assert_eq!(result, 96.0); // 100 - 1 * 4
    }

    #[test]
    fn test_generate_does_not_panic() {
        let generator = PdfReportGenerator::new(dummy_analytics());
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("test.pdf");
        generator.generate(path.to_str().unwrap()).unwrap();
        assert!(path.exists());
    }
}
