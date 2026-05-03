use deltalake::DeltaOps;
use deltalake::protocol::SaveMode;
use datafusion::prelude::*;
use shared_core::setup_logging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    setup_logging();
    println!("🚀 Starting Weather Data Ingestion...");

    // 1. Setup DataFusion context to read the CSV
    let ctx = SessionContext::new();
    let df = ctx.read_csv("data/weather.csv", CsvReadOptions::new()).await?;

    // 2. Define the Delta Table path (MinIO S3)
    let table_uri = "s3://weather-data/reports";
    println!("📦 Writing data to Delta Lake at: {}", table_uri);

    // 3. Write to Delta Lake
    let table_url = table_uri.parse()?;
    let ops = DeltaOps::try_from_url(table_url).await?;
    
    let _table = ops
        .write(df.collect().await?)
        .with_save_mode(SaveMode::Overwrite)
        .await?;

    println!("✅ Ingestion Complete! Data is now in Delta Lake.");

    Ok(())
}
