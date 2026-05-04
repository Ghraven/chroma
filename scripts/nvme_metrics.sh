#!/bin/bash

# Collect NVMe stats and send to OpenTelemetry endpoint
OTEL_ENDPOINT="http://otel-collector.chroma.svc.cluster.local:4317"
HOSTNAME=$(hostname)

while true; do
    # Get NVMe stats
    STATS=$(nvme stats /dev/nvme0n1)

    # Extract metrics
    READ_OPS=$(echo "$STATS" | grep "Total Ops:" | grep "Read:" | awk '{print $3}')
    WRITE_OPS=$(echo "$STATS" | grep "Total Ops:" | grep "Write:" | awk '{print $3}')
    READ_BYTES=$(echo "$STATS" | grep "Total Bytes:" | grep "Read:" | awk '{print $3}')
    WRITE_BYTES=$(echo "$STATS" | grep "Total Bytes:" | grep "Write:" | awk '{print $3}')
    EBS_THROTTLE=$(echo "$STATS" | grep "EBS Volume Performance Exceeded" | grep "Throughput:" | awk '{print $5}')

    # Send metrics as OTLP (simplified - you'd use otel-cli or similar)
    curl -X POST "$OTEL_ENDPOINT/v1/metrics" \
      -H "Content-Type: application/json" \
      -d "{
        \"resource\": {
          \"attributes\": [
            {\"key\": \"service.name\", \"value\": {\"stringValue\": \"nvme-monitor\"}},
            {\"key\": \"hostname\", \"value\": {\"stringValue\": \"$HOSTNAME\"}}
          ]
        },
        \"scopeMetrics\": [{
          \"scope\": {\"name\": \"nvme.metrics\"},
          \"metrics\": [
            {
              \"name\": \"nvme_read_ops_total\",
              \"sum\": {\"dataPoints\": [{\"value\": {\"intValue\": \"$READ_OPS\"}}]}
            },
            {
              \"name\": \"nvme_write_ops_total\",
              \"sum\": {\"dataPoints\": [{\"value\": {\"intValue\": \"$WRITE_OPS\"}}]}
            },
            {
              \"name\": \"nvme_read_bytes_total\",
              \"sum\": {\"dataPoints\": [{\"value\": {\"intValue\": \"$READ_BYTES\"}}]}
            },
            {
              \"name\": \"nvme_write_bytes_total\",
              \"sum\": {\"dataPoints\": [{\"value\": {\"intValue\": \"$WRITE_BYTES\"}}]}
            },
            {
              \"name\": \"ebs_throttling_time_us\",
              \"sum\": {\"dataPoints\": [{\"value\": {\"intValue\": \"$EBS_THROTTLE\"}}]}
            }
          ]
        }]
      }"

    sleep 30
done
