pub mod nvme_metrics;

use opentelemetry::global;
use opentelemetry::metrics::Meter;
use std::sync::Arc;

pub struct MonitoringService {
    nvme_collector: Arc<nvme_metrics::NvmeMetricsCollector>,
}

impl MonitoringService {
    pub fn new() -> Self {
        let meter = global::meter("chroma-monitoring");
        let nvme_collector = Arc::new(nvme_metrics::NvmeMetricsCollector::new(meter));

        Self { nvme_collector }
    }

    pub async fn start(&self) {
        // Start NVMe metrics collection
        let collector = self.nvme_collector.clone();
        tokio::spawn(async move {
            collector.start_collection().await;
        });
    }
}
