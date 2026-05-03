use datafusion::prelude::*;
use shared_core::setup_logging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    setup_logging();
    println!("🔍 Starting Weather Data Analysis (DataFusion)...");

    // 1. Setup local SessionContext
    let ctx = SessionContext::new();
    println!("📡 Initialized Query Engine");

    // 2. Register the Delta Table directly
    // Note: We use the local CSV for this demo to ensure it works without S3/Ballista handshake issues
    ctx.register_csv("weather_stats", "data/weather.csv", CsvReadOptions::new()).await?;

    // 3. Run Analytical SQL
    println!("📊 Executing SQL Query...");
    let df = ctx.sql("
        SELECT 
            city, 
            ROUND(AVG(temp), 2) as avg_temp, 
            MAX(temp) as max_temp, 
            COUNT(*) as readings
        FROM weather_stats
        GROUP BY city
        ORDER BY avg_temp DESC
    ").await?;

    // 4. Show results
    df.show().await?;

    Ok(())
}
