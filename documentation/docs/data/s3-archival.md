# S3 Archival

zzz can archive old data partitions to any S3-compatible object store: AWS S3, Cloudflare R2, MinIO, DigitalOcean Spaces.

## Configuration

Add an S3 section to `zzz.toml`:

```toml
[lifecycle.s3]
endpoint = ""                  # empty for AWS S3
bucket = "zzz-analytics-archive"
prefix = "v1/"
region = "us-east-1"
```

For non-AWS providers:

```toml
# Cloudflare R2
[lifecycle.s3]
endpoint = "https://ACCOUNT_ID.r2.cloudflarestorage.com"
bucket = "analytics"
prefix = "zzz/"
region = "auto"

# MinIO
[lifecycle.s3]
endpoint = "http://minio.internal:9000"
bucket = "analytics"
prefix = "zzz/"
region = "us-east-1"
```

## Credentials

Credentials are provided via environment variables:

```bash
export AWS_ACCESS_KEY_ID=your-key
export AWS_SECRET_ACCESS_KEY=your-secret
```

For R2, use the R2 API tokens. For MinIO, use the MinIO access/secret keys.

## Archiving a Partition

```bash
# First, split old data into partitions
zzz data split --before 90

# View available partitions
zzz data status

# Archive a specific partition
zzz data archive --partition 2025-Q4
```

The archive process:

1. Compresses the partition file with zstd
2. Uploads to the configured S3 bucket
3. Verifies the upload (checksum)
4. Updates the `data_partitions` table status to `archived`
5. Deletes the local partition file

Archived path: `s3://bucket/prefix/site_id/2025-Q4.duckdb.zst`

## Restoring a Partition

```bash
zzz data restore --partition 2025-Q4
```

This downloads the archived file, decompresses it, and makes it available for querying locally.

## Auto-Archival

When `max_local_storage_gb` is exceeded, the oldest partitions are archived automatically:

```toml
[lifecycle]
max_local_storage_gb = 10
archive_after_days = 180
```

## Deleting Partitions

To permanently delete a partition (both local and archived):

```bash
zzz data delete --partition 2025-Q4
```

This requires confirmation and cannot be undone.

!!! warning
    S3 archival is currently in development. The configuration format and commands are stable, but the implementation is being finalized.
