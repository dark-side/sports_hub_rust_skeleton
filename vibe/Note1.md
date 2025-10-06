# Task 1 Documentation

## Overview
This document provides a summary of the work done to complete Task 1, which involved creating a blank Rust project, building it, and deploying it inside a Docker container.

## Steps Completed

1. **Environment Check**:
   - Verified that Rust and Docker were installed and functional.
   - Used the `rust:alpine` image as per the requirements.

2. **Dockerfile Creation**:
   - Created a `Dockerfile` in the root directory to build and run the Rust project.
   - Used the `rust:alpine` image for a lightweight container.
   - Installed necessary dependencies (`musl-dev`, `gcc`) for building Rust projects on Alpine Linux.

3. **Backend Directory**:
   - Created a `backend` directory for the canonical Rust project.
   - Added `Cargo.toml`, `src/lib.rs`, and `src/main.rs` files.

4. **Source Files**:
   - `lib.rs`: Contains a `greet` function and a unit test.
   - `main.rs`: Uses the `greet` function from `lib.rs` to print "Hello, world!".

5. **Unit Tests**:
   - Wrote unit tests for the `greet` function in `lib.rs`.
   - Verified that all tests passed successfully.

6. **Dockerfile Updates**:
   - Updated the `Dockerfile` to copy the `src` directory, build the project, and set the entrypoint to the built executable.

7. **Docker Build**:
   - Successfully built the Docker image without errors.

8. **Docker Run**:
   - Verified that the application runs correctly inside the container and outputs "Hello, world!".

9. **Ignore Files**:
   - Created a `.gitignore` file to ignore build artifacts and other unnecessary files.
   - Created a `.dockerignore` file to exclude unnecessary files from the Docker build context.

## Decisions and Explanations
- **Base Image**: Switched to `rust:alpine` for a smaller image size and added necessary dependencies for compatibility.
- **File Structure**: Ensured the `backend` directory contained a library crate and a binary main aligned with each other.
- **Testing**: Followed TDD principles to ensure the core library was functional before integrating it with the main application.

## References
- [Rust Official Documentation](https://doc.rust-lang.org/)
- [Docker Official Documentation](https://docs.docker.com/)

## Next Steps
- Consider adding integration tests to verify the interaction between the library and the binary.
- Optimize the Dockerfile further to reduce build time and image size.

---
End of Task 1 Documentation.
