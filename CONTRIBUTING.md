# Contributing to Kanlo S3 Gateway

Thank you for your interest in contributing to Kanlo S3 Gateway!

Contributions of all kinds are welcome, including bug reports, feature suggestions, documentation improvements, and code contributions.

Kanlo S3 Gateway is currently under active development. Please keep this in mind when proposing changes.

## Before You Start

Before implementing a larger feature or significant architectural change, please open an issue to discuss the proposed approach.

This helps avoid duplicated work and ensures that contributions align with the project's direction.

Small fixes and documentation improvements generally do not require prior discussion.

## Reporting Bugs

When reporting a bug, please include:

- A clear description of the problem.
- Steps to reproduce the issue.
- Expected and actual behavior.
- Relevant logs or error messages.
- Your Gateway version and operating system.

Please avoid including credentials, access keys, secrets, or other sensitive information in bug reports.

## Suggesting Features

Feature requests are welcome.

Please describe:

- The problem you are trying to solve.
- The expected behavior.
- Why the feature would be useful.
- Any relevant S3 API or storage backend considerations.

For larger changes, please discuss the proposal before starting implementation.

## Code Contributions

### General Guidelines

- Keep changes focused and avoid unrelated modifications.
- Follow established Rust conventions.
- Prefer readable and maintainable implementations.
- Handle errors explicitly.
- Avoid introducing unnecessary dependencies.
- Add or update tests when changing behavior.
- Update documentation when necessary.

### S3 Compatibility

S3 API compatibility is a central goal of this project.

When implementing or modifying S3 operations:

- Follow the relevant AWS S3 API behavior.
- Preserve expected HTTP status codes and response formats.
- Handle authentication and request validation correctly.
- Consider compatibility with existing S3 clients and SDKs.
- Document unsupported behavior and known limitations.

### Storage Backends

Backend implementations should remain independent of the S3 API layer.

Avoid introducing backend-specific behavior into shared request handling when it can be implemented within the corresponding backend.

## Testing

Before submitting a contribution, run:

```bash
cargo build
cargo test
```

Please ensure that your changes compile and that all relevant tests pass.

Add regression tests for fixed bugs whenever practical.

## Pull Requests

When submitting a pull request:

- Provide a clear description of the changes.
- Explain the motivation behind the changes.
- Reference related issues where applicable.
- Include relevant test coverage.
- Mention any breaking changes or compatibility considerations.

Keep pull requests focused and reasonably sized.

## Licensing

By submitting a contribution, you agree that your contributions will be distributed under the project's MIT License.

You retain ownership of your contributions while granting the permissions required by the MIT License.

## Questions

If you have questions or are unsure how to approach a contribution, feel free to open an issue for discussion.

Thank you for helping improve Kanlo S3 Gateway!
