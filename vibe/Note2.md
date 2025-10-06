# Task 2 Documentation

## Overview
This document provides a summary of the work done to complete Task 2, which involved updating the Rust project to include REST server functionality using the Axum framework.

## Steps Completed

1. **Modified Rust Project**:
   - Integrated the Axum framework to transform the project into a REST server.
   - Added dependencies for Axum, Tokio, and Serde in `Cargo.toml`.

2. **Implemented Endpoints**:
   - Created a `/greet` endpoint in the `routes.rs` module that returns the output of the `greet` function from `lib.rs`.
   - Verified that the endpoint works as expected.

3. **Updated Dockerfile**:
   - Modified the Dockerfile to include Axum dependencies.
   - Exposed port 3002 for the REST server.

4. **Updated Ignore Files**:
   - Updated `.gitignore` and `.dockerignore` to exclude Axum-specific build artifacts and other unnecessary files.

5. **Built Docker Image**:
   - Successfully built the Docker image for the updated project.

6. **Verified REST Server**:
   - Ran the Docker container and verified that the REST server was accessible on port 3002.
   - Tested the `/greet` endpoint, which returned the expected response: "Hello, John!" when provided with a query parameter.

## Decisions and Explanations
- **Framework Choice**: Axum was chosen for its simplicity and compatibility with Tokio for asynchronous programming.
- **Port Mapping**: Used port 3002 externally to align with the default configuration.
- **Testing**: Verified functionality through unit tests and endpoint testing.

## References
- [Axum Official Documentation](https://docs.rs/axum/)
- [Tokio Official Documentation](https://tokio.rs/)
- [Docker Official Documentation](https://docs.docker.com/)

## Next Steps
- Add more endpoints to extend the REST server functionality.
- Implement integration tests to ensure the server handles requests and responses correctly.
- Optimize the Dockerfile to reduce build time and image size.

---
End of Task 2 Documentation.
