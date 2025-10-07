-- Create active_storage_blobs table
CREATE TABLE active_storage_blobs (
    id SERIAL PRIMARY KEY,
    key VARCHAR(255) NOT NULL,
    filename VARCHAR(255) NOT NULL,
    content_type VARCHAR(255),
    metadata TEXT,
    service_name VARCHAR(255) NOT NULL,
    byte_size BIGINT NOT NULL,
    checksum VARCHAR(255),
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Create unique index for key
CREATE UNIQUE INDEX idx_active_storage_blobs_key ON active_storage_blobs (key);
