-- Create active_storage_attachments table
CREATE TABLE active_storage_attachments (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    record_type VARCHAR(255) NOT NULL,
    record_id BIGINT NOT NULL,
    blob_id BIGINT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (blob_id) REFERENCES active_storage_blobs(id) ON DELETE CASCADE
);

-- Create indexes
CREATE INDEX idx_active_storage_attachments_blob_id ON active_storage_attachments (blob_id);
CREATE UNIQUE INDEX idx_active_storage_attachments_unique ON active_storage_attachments (record_type, record_id, name, blob_id);
