-- Create active_storage_variant_records table
CREATE TABLE active_storage_variant_records (
    id SERIAL PRIMARY KEY,
    blob_id BIGINT NOT NULL,
    variation_digest VARCHAR(255) NOT NULL,
    FOREIGN KEY (blob_id) REFERENCES active_storage_blobs(id) ON DELETE CASCADE
);

-- Create unique index
CREATE UNIQUE INDEX idx_active_storage_variant_records_unique ON active_storage_variant_records (blob_id, variation_digest);
