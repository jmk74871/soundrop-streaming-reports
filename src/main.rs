use anyhow::Result;
use soundrop_streaming_reports::analytics::Analytics;
use soundrop_streaming_reports::parser::parse_csv_file;
use soundrop_streaming_reports::pdf_report::PdfReportGenerator;
use std::env;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <input_csv_file> <output_pdf_file>", args[0]);
        eprintln!("Example: {} example-data/81078_2026-01_Soundrop_2026\\ Jan.csv report.pdf", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    let output_file = &args[2];

    println!("Parsing CSV file: {}", input_file);
    let records = parse_csv_file(input_file)?;
    println!("Parsed {} records", records.len());

    println!("Analyzing data...");
    let analytics = Analytics::new(records);

    println!("Generating PDF report: {}", output_file);
    let generator = PdfReportGenerator::new(analytics);
    generator.generate(output_file)?;

    println!("Report generated successfully: {}", output_file);
    Ok(())
}
