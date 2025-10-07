-- Create likes table
CREATE TABLE likes (
    id SERIAL PRIMARY KEY,
    likes INTEGER DEFAULT 0,
    dislikes INTEGER DEFAULT 0,
    likeable_type VARCHAR(255) NOT NULL,
    likeable_id BIGINT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Create index for polymorphic relationship
CREATE INDEX idx_likes_likeable ON likes (likeable_type, likeable_id);
