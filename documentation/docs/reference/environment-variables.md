# Environment Variables

## Collector (zzz serve)

| Variable | Description |
|----------|-------------|
| `RUST_LOG` | Log level: `error`, `warn`, `info`, `debug`, `trace`. Default: `info` |

## CLI

| Variable | Description |
|----------|-------------|
| `RUST_LOG` | Log level for CLI output |

## Google Search Console

| Variable | Description |
|----------|-------------|
| `ZZZ_GSC_CLIENT_ID` | OAuth2 client ID for GSC |
| `ZZZ_GSC_CLIENT_SECRET` | OAuth2 client secret for GSC |

## S3 Archival

| Variable | Description |
|----------|-------------|
| `AWS_ACCESS_KEY_ID` | S3-compatible access key |
| `AWS_SECRET_ACCESS_KEY` | S3-compatible secret key |
| `AWS_REGION` | AWS region (overrides config) |

These environment variables work for all S3-compatible providers (AWS, R2, MinIO, DO Spaces).
