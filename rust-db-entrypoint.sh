#!/bin/bash
set -e

# Run the default PostgreSQL entrypoint
docker-entrypoint.sh postgres &

# Wait for PostgreSQL to start
until pg_isready -h localhost -p 5432 -U "$POSTGRES_USER"; do
    sleep 1
done

# Check if the users table exists
if ! psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -c '\dt' | grep -q users; then
    echo "Creating users table..."
    psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" < /docker-entrypoint-initdb.d/001_create_users_table.sql
fi

# Bring PostgreSQL to the foreground
wait
