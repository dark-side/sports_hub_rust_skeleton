# Use the official Rust alpine image as a base
FROM rust:alpine

# Install necessary dependencies for building Rust projects
RUN apk add --no-cache musl-dev gcc openssl-libs-static openssl-dev pkgconfig

# Install sqlx-cli
RUN cargo install sqlx-cli --no-default-features --features rustls,postgres

# Set the working directory inside the container
WORKDIR /app

# Copy the Cargo.toml file to the correct location
COPY backend/Cargo.toml ./Cargo.toml

# Copy all source files from the backend directory
COPY backend/src ./src

# Copy migrations
COPY backend/migrations ./migrations

# Exclude the target directory to avoid copying build artifacts
RUN rm -rf ./target

# Build the Rust application
RUN cargo build --release

# Expose port 3002 for the REST server
EXPOSE 3002

# Set the entrypoint to the built executable
CMD ["sh", "-c", "sqlx migrate run && ./target/release/backend"]
