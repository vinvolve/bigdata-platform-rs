# Rust Big Data Platform - Local Development Guide

This project covers the local setup, build, and deployment for the Arrow-native Rust Big Data Platform (Delta Lake, Apache DataFusion, Apache Ballista) on **Ubuntu 24.04**.

## 🛠 Prerequisites
Ubuntu 24.04 environment has the following tools installed: cargo 1.95.0, docker 28.2.2, Docker Compose version v2.36.2

🏗️ Project Setup
Create your workspace directory:

Bash
mkdir -p bigdata-platform-rs/ballista-cluster
cd rust-bigdata-platform
1. Docker Compose Configuration
We use MinIO to simulate S3 for Delta Lake, alongside the Ballista cluster. Create ballista-cluster/docker-compose.yml:

YAML
version: '3.8'

services:
  # Local S3 Compatible Storage for Delta Lake
  minio:
    image: minio/minio:latest
    ports:
      - "9000:9000"
      - "9001:9001"
    environment:
      - MINIO_ROOT_USER=admin
      - MINIO_ROOT_PASSWORD=password
    command: server /data --console-address ":9001"

  # Ballista Scheduler (Distributes DataFusion query plans)
  ballista-scheduler:
    image: apache/ballista-scheduler:latest
    ports:
      - "50050:50050"
      - "28082:28082" # Web UI
    command: ["/scheduler", "--bind-port", "50050"]

  # Ballista Executor (Processes the Arrow batches)
  ballista-executor:
    image: apache/ballista-executor:latest
    environment:
      - AWS_ACCESS_KEY_ID=admin
      - AWS_SECRET_ACCESS_KEY=password
      - AWS_ENDPOINT_URL=http://minio:9000
    depends_on:
      - ballista-scheduler
      - minio
    command: [
      "/executor",
      "--scheduler-host", "ballista-scheduler",
      "--scheduler-port", "50050",
      "--bind-port", "50051",
      "--concurrent-tasks", "4"
    ]
2. Cargo Workspace Configuration

Ini, TOML
[workspace]
members = [
    "ingestion-service",
    "query-server",
    "shared-core"
]
resolver = "2"

[workspace.dependencies]
tokio = { version = "1", features = ["full"] }
datafusion = "36.0.0" 
ballista = "0.12.0"
deltalake = { version = "0.17", features = ["datafusion", "s3"] }
arrow = "51.0.0"
Initialize your sub-crates:

Bash
cargo new --bin ingestion-service
cargo new --bin query-server
cargo new --lib shared-core
🚀 Running the Platform Locally
Step 1: Start the Infrastructure
Spin up MinIO and the Ballista cluster.

Bash
cd ballista-cluster
sudo docker compose up -d
MinIO UI: http://localhost:9001

Ballista UI: http://localhost:28082

Step 2: Build the Rust Microservices
Navigate back to the workspace root and build the project. A release build is recommended for accurate DataFusion performance.

Bash
cd ..
cargo build --release --workspace
Step 3: Run the Services
1. Run the Ingestion Service (Writes to local MinIO/Delta Lake):
Ensure your AWS environment variables map to the local MinIO instance before running.

Bash
export AWS_ACCESS_KEY_ID=admin
export AWS_SECRET_ACCESS_KEY=password
export AWS_ENDPOINT_URL=http://localhost:9000
export AWS_REGION=us-east-1
export AWS_ALLOW_HTTP=true

cargo run --release --bin ingestion-service
2. Run the Query Server (Submits queries to Ballista):

Bash
cargo run --release --bin query-server
🛑 Teardown
To clean up your local environment and wipe the data:

Bash
cd ballista-cluster
sudo docker compose down -v
cd ..
cargo clean
