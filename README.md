# Rust Big Data Platform (Arrow-Native)

A high-performance, distributed big data platform built with **Apache DataFusion**, **Apache Ballista**, and **Delta Lake** on Rust.

## 🏗 Architecture

- **`shared-core`**: Common utilities, logging, and shared models.
- **`ingestion-service`**: Handles data loading from various sources into **Delta Lake** (S3/MinIO).
- **`query-server`**: Executes analytical SQL queries using the **DataFusion** query engine and **Ballista** cluster.
- **`ballista-cluster`**: Docker-based infrastructure for distributed query execution.

## 🛠 Prerequisites

- Rust (Cargo) 1.95.0+
- Docker & Docker Compose
- `protoc` (Managed locally in this repo)

## 🚀 Getting Started

### 1. Start Infrastructure
Spin up MinIO (S3) and the Ballista cluster:
```bash
cd ballista-cluster
docker compose up -d
```
- **MinIO Console**: http://localhost:9001 (admin/password)
- **Ballista UI**: http://localhost:28082

### 2. Build the Platform
The project uses a local `protoc` binary to avoid system permission issues.
```bash
# Set environment variables for the local protobuf compiler
export PATH=$PWD/proto-bin/bin:$PATH
export PROTOC=$PWD/proto-bin/bin/protoc

cargo build --workspace
```

## 📈 Writing a Data Pipeline

To write a new ingestion pipeline, modify `ingestion-service/src/main.rs`.

### Example: Writing to Delta Lake
```rust
use deltalake::DeltaOps;
use deltalake::protocol::SaveMode;

// 1. Get your data as DataFusion RecordBatches
let df = ctx.read_csv("data/my_source.csv", CsvReadOptions::new()).await?;

// 2. Open Delta Table via Ops API
let table_url = "s3://my-bucket/my-table";
let ops = DeltaOps::try_from_url(table_url.parse()?).await?;

// 3. Write data
ops.write(df.collect().await?)
   .with_save_mode(SaveMode::Overwrite)
   .await?;
```

### Running the Pipeline
```bash
export AWS_ACCESS_KEY_ID=admin
export AWS_SECRET_ACCESS_KEY=password
export AWS_ENDPOINT_URL=http://localhost:9000
export AWS_ALLOW_HTTP=true
export AWS_REGION=us-east-1

cargo run --bin ingestion-service
```

## 🔍 Querying Data

To run analytical queries, use the `query-server`. It uses standard SQL powered by DataFusion.

### Example: Analytical SQL
```rust
let ctx = SessionContext::new();

// Register the data source
ctx.register_csv("stats", "data/weather.csv", CsvReadOptions::new()).await?;

// Run SQL
let df = ctx.sql("SELECT city, AVG(temp) FROM stats GROUP BY city").await?;
df.show().await?;
```

### Running the Query Server
```bash
cargo run --bin query-server
```

## 🔧 Maintenance

### Clean up Infrastructure
```bash
cd ballista-cluster
docker compose down -v
```

### Re-unifying Dependencies
If you add new dependencies and hit `RecordBatch` type mismatches, ensure the `[patch.crates-io]` section in the root `Cargo.toml` is pinning all Arrow crates to the same version (currently `58.2.0`).
