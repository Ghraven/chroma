use chroma_types::chroma_proto::work_queue_service_server::WorkQueueServiceServer;
use worker::work_queue::work_queue_server::WorkQueueServer;
use worker::work_queue::WorkQueueManager;

use chroma_config::{registry::Registry, Configurable};
use chroma_storage::Storage;
use chroma_system::System;
use tonic::transport::Server;

const CONFIG_PATH_ENV_VAR: &str = "CONFIG_PATH";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load configuration
    let root_config = match std::env::var(CONFIG_PATH_ENV_VAR) {
        Ok(config_path) => {
            eprintln!("loading from {config_path}");
            worker::config::RootConfig::load_from_path(&config_path)
        }
        Err(err) => {
            eprintln!("loading from default path because {err}");
            worker::config::RootConfig::load()
        }
    };

    let work_queue_config = root_config.work_queue.clone();

    if !work_queue_config.enabled {
        eprintln!("Work queue is disabled in configuration");
        return Ok(());
    }

    let config = root_config.compaction_service.clone(); // Reuse compaction service config for now
    let registry = Registry::new();

    chroma_tracing::init_otel_tracing(
        &config.service_name,
        &config.otel_filters,
        &config.otel_endpoint,
    );

    let system = System::new();

    // Create storage
    let storage = match Storage::try_from_config(&config.storage, &registry).await {
        Ok(storage) => storage,
        Err(err) => {
            println!("Failed to create storage: {:?}", err);
            return Err(err.into());
        }
    };

    // Create work queue manager without member_id for v1
    let work_queue_manager = WorkQueueManager::new(
        storage,
        work_queue_config.clone(),
        "work-queue-service-0".to_string(), // Simple static ID for v1
    );

    let mut work_queue_handle = system.start_component(work_queue_manager);

    // Start gRPC server
    let work_queue_server = WorkQueueServer::new(work_queue_handle.clone());
    let server = WorkQueueServiceServer::new(work_queue_server);

    let addr = format!("0.0.0.0:{}", work_queue_config.grpc_port).parse()?;
    println!("Work queue gRPC server listening on {}", addr);

    let server_handle = tokio::spawn(async move {
        Server::builder()
            .add_service(server)
            .serve(addr)
            .await
            .unwrap();
    });

    // Wait for shutdown signal
    tokio::signal::ctrl_c().await?;
    println!("Shutting down work queue service");

    // Stop components
    work_queue_handle.stop();

    server_handle.abort();

    system.stop().await;
    system.join().await;

    println!("Work queue service stopped");
    Ok(())
}
