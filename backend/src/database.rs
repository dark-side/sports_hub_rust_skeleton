use sqlx::{Pool, Postgres, Row, query};
use tracing::{warn, info, debug};

//#[derive(Clone)]
pub struct Database {
    pub pool: Pool<Postgres>,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        info!("Initializing database connection");
        let pool = Pool::<Postgres>::connect(database_url).await?;
        info!("Database connection established");
        Ok(Self { pool })
    }

    pub async fn create_user(&self, username: &str, email: &str) -> Result<i32, sqlx::Error> {
        info!("Creating user with username: {}", username);
        let result = query("INSERT INTO users (username, email) VALUES ($1, $2) RETURNING id")
            .bind(username)
            .bind(email)
            .fetch_one(&self.pool)
            .await?;
        let user_id: i32 = result.get("id");
        debug!("User with username: {} created successfully with ID: {}", username, user_id);
        Ok(user_id)
    }

    pub async fn get_user(&self, user_id: i32) -> Result<Option<(i32, String, String)>, sqlx::Error> {
        info!("Fetching user with ID: {}", user_id);
        let result = query("SELECT id, username, email FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await?;
        debug!("User with ID: {} {}fetched", user_id, if result.is_some() { "" } else { "not " });
        Ok(result.map(|row| (row.get("id"), row.get("username"), row.get("email"))))
    }

    pub async fn update_user(&self, user_id: i32, username: &str, email: &str) -> Result<(), sqlx::Error> {
        info!("Updating user with ID: {}", user_id);
        query("UPDATE users SET username = $1, email = $2 WHERE id = $3")
            .bind(username)
            .bind(email)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        debug!("User with ID: {} updated successfully", user_id);
        Ok(())
    }

    pub async fn delete_user(&self, user_id: i32) -> Result<(), sqlx::Error> {
        info!("Deleting user with ID: {}", user_id);
        query("DELETE FROM users WHERE id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        debug!("User with ID: {} deleted successfully", user_id);
        Ok(())
    }

    pub async fn run_migrations(&self, migrations: &str) -> Result<(), sqlx::Error> {
        warn!("Creating migrations: {}", migrations);
        query(migrations)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
