use opentelemetry::metrics::{Counter, Histogram, Meter};
use opentelemetry::KeyValue;
use std::process::Command;
use std::time::Duration;
use tokio::time::interval;

pub struct NvmeMetricsCollector {
    meter: Meter,
    read_ops_counter: Counter<u64>,
    write_ops_counter: Counter<u64>,
    read_bytes_counter: Counter<u64>,
    write_bytes_counter: Counter<u64>,
    read_latency_histogram: Histogram<u64>,
    write_latency_histogram: Histogram<u64>,
    ebs_throttling_histogram: Histogram<u64>,
}

impl NvmeMetricsCollector {
    pub fn new(meter: Meter) -> Self {
        let read_ops_counter = meter.u64_counter("nvme_read_ops_total").build();
        let write_ops_counter = meter.u64_counter("nvme_write_ops_total").build();
        let read_bytes_counter = meter.u64_counter("nvme_read_bytes_total").build();
        let write_bytes_counter = meter.u64_counter("nvme_write_bytes_total").build();
        let read_latency_histogram = meter.u64_histogram("nvme_read_latency_us").build();
        let write_latency_histogram = meter.u64_histogram("nvme_write_latency_us").build();
        let ebs_throttling_histogram = meter.u64_histogram("ebs_throttling_time_us").build();

        Self {
            meter,
            read_ops_counter,
            write_ops_counter,
            read_bytes_counter,
            write_bytes_counter,
            read_latency_histogram,
            write_latency_histogram,
            ebs_throttling_histogram,
        }
    }

    pub async fn start_collection(&self) {
        let mut interval = interval(Duration::from_secs(30));

        loop {
            interval.tick().await;
            if let Ok(devices) = self.discover_nvme_devices().await {
                for device in devices {
                    if let Ok(metrics) = self.collect_nvme_stats(&device).await {
                        self.export_metrics(&metrics, &device);
                    }
                }
            }
        }
    }

    async fn discover_nvme_devices(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let output = Command::new("ls")
            .args(&["/dev/nvme*n*"])
            .output()
            .await?;

        let stdout = String::from_utf8(output.stdout)?;
        let devices: Vec<String> = stdout
            .lines()
            .filter(|line| line.starts_with("/dev/nvme"))
            .map(|line| line.trim().to_string())
            .collect();

        Ok(devices)
    }

    async fn collect_nvme_stats(&self, device: &str) -> Result<NvmeStats, Box<dyn std::error::Error>> {
        let output = Command::new("nvme")
            .args(&["stats", device])
            .output()
            .await?;

        let stdout = String::from_utf8(output.stdout)?;
        self.parse_nvme_output(&stdout)
    }

    fn parse_nvme_output(&self, output: &str) -> Result<NvmeStats, Box<dyn std::error::Error>> {
        let mut stats = NvmeStats::default();

        for line in output.lines() {
            if line.contains("Read:") && line.contains("Total Ops:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(read_ops) = parts.get(2) {
                    stats.read_ops = read_ops.parse().unwrap_or(0);
                }
            }
            if line.contains("Write:") && line.contains("Total Ops:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(write_ops) = parts.get(2) {
                    stats.write_ops = write_ops.parse().unwrap_or(0);
                }
            }
            if line.contains("Read:") && line.contains("Total Bytes:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(read_bytes) = parts.get(2) {
                    stats.read_bytes = read_bytes.parse().unwrap_or(0);
                }
            }
            if line.contains("Write:") && line.contains("Total Bytes:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(write_bytes) = parts.get(2) {
                    stats.write_bytes = write_bytes.parse().unwrap_or(0);
                }
            }
            if line.contains("EBS Volume Performance Exceeded") && line.contains("Throughput:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(throttling) = parts.get(4) {
                    stats.ebs_throughput_throttling_us = throttling.parse().unwrap_or(0);
                }
            }
        }

        Ok(stats)
    }

    fn export_metrics(&self, stats: &NvmeStats, device: &str) {
        let hostname = std::env::var("HOSTNAME").unwrap_or("unknown".to_string());
        let device_name = device.strip_prefix("/dev/").unwrap_or(device);
        let labels = [
            KeyValue::new("hostname", hostname),
            KeyValue::new("device", device_name.to_string())
        ];

        // Export counters
        self.read_ops_counter.add(stats.read_ops, &labels);
        self.write_ops_counter.add(stats.write_ops, &labels);
        self.read_bytes_counter.add(stats.read_bytes, &labels);
        self.write_bytes_counter.add(stats.write_bytes, &labels);

        // Export throttling
        if stats.ebs_throughput_throttling_us > 0 {
            self.ebs_throttling_histogram.record(stats.ebs_throughput_throttling_us, &labels);
        }
    }
}

#[derive(Default)]
struct NvmeStats {
    read_ops: u64,
    write_ops: u64,
    read_bytes: u64,
    write_bytes: u64,
    ebs_throughput_throttling_us: u64,
}
