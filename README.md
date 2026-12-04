# Kanlo S3 Gateway

> [!WARNING]
> **Active Development**
>
> Kanlo S3 Gateway is currently under active development and is not yet ready for production use. Features, APIs, and configuration formats may change without notice. S3 compatibility is still a work in progress.

**An S3-compatible gateway for storage providers that don't natively support the S3 API.**

Kanlo S3 Gateway is an open-source project written in Go. It provides an S3-compatible HTTP API and translates S3 requests into the native APIs of supported storage providers.

The initial development focus is Azure Blob Storage, with the goal of gradually implementing a broader range of S3 API operations and supporting additional storage backends.

## Features

- S3-compatible HTTP API
- AWS Signature Version 4 authentication
- Storage backend abstraction
- Translation between S3 operations and native storage APIs
- Configurable storage credentials
- Self-hosted deployment
- Optional cloud integration for usage tracking and billing

## Storage Backends

The gateway is designed to support multiple storage backends.

The initial target is Azure Blob Storage, which does not natively expose an S3-compatible API.

Storage providers that already implement S3 can continue to be accessed through their native S3 interfaces without requiring protocol translation.

Additional backend implementations can be introduced independently of the S3 API implementation.

## S3 Compatibility

The project follows an incremental implementation strategy.

Initially, only the S3 operations required by Kanlo are implemented. The long-term goal is to support the complete relevant S3 API surface.

S3 compatibility is an ongoing development objective. Not all S3 operations or features are necessarily available yet.

## Architecture

```text
              S3 Client
                  |
                  v
           Kanlo S3 Gateway
                  |
          S3 API Implementation
                  |
          Storage Abstraction
             /         \
            v           v
       Azure Blob    Other Backends
```

The gateway handles S3 authentication and request processing. Backend-specific credentials are managed independently of client-facing S3 credentials.

## Cloud Integration

The gateway supports an optional cloud mode.

When enabled, the gateway can report usage information to a configured telemetry endpoint for customer identification and billing purposes.

Cloud integration is disabled by default.

```toml
cloud = false
```

Self-hosted deployments do not require a connection to Kanlo's billing infrastructure.

## Development

Requirements:

- Go
- Git

Clone the repository:

```bash
git clone https://github.com/kanlo/kanlo-s3-gateway.git
cd kanlo-s3-gateway
```

Download dependencies:

```bash
go mod download
```

Build:

```bash
go build ./...
```

Run tests:

```bash
go test ./...
```

## Contributing

Contributions are welcome!

Whether it's bug reports, feature suggestions, documentation improvements, or code contributions, all help is appreciated.

Please read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting changes.

## License

Kanlo S3 Gateway is licensed under the MIT License. See [LICENSE](LICENSE) for details.

## Project

Kanlo S3 Gateway is an independent open-source project developed by RealGolf.Games UG.

Website: <https://kanlo.de>
