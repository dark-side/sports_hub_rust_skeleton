-- Create jwt_denylists table
CREATE TABLE jwt_denylists (
    id SERIAL PRIMARY KEY,
    jti VARCHAR(255),
    exp TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Create index for jti
CREATE INDEX idx_jwt_denylists_jti ON jwt_denylists (jti);
