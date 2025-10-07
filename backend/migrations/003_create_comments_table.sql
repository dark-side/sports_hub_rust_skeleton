-- Create comments table
CREATE TABLE comments (
    id SERIAL PRIMARY KEY,
    content TEXT,
    article_id BIGINT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (article_id) REFERENCES articles(id) ON DELETE CASCADE
);

-- Create index for article_id
CREATE INDEX idx_comments_article_id ON comments (article_id);
