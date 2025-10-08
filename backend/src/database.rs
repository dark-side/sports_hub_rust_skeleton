use sqlx::{Pool, Postgres, Row, query, query_as};
use tracing::{warn, info};
use chrono::{Utc, NaiveDateTime};

use crate::{
    models::{User, Article, Comment, ActiveStorageBlob, ActiveStorageAttachment, Like},
    errors::Result,
};

pub struct Database {
    pub pool: Pool<Postgres>,
}

impl Database {
    pub async fn new(database_url: &str) -> std::result::Result<Self, sqlx::Error> {
        info!("Initializing database connection");
        let pool = Pool::<Postgres>::connect(database_url).await?;
        info!("Database connection established");
        Ok(Self { pool })
    }

    pub async fn run_migrations(&self, migrations: &str) -> std::result::Result<(), sqlx::Error> {
        warn!("Creating migrations: {}", migrations);
        query(migrations)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // New authentication methods
    pub async fn create_user_with_auth(&self, email: &str, encrypted_password: &str) -> Result<User> {
        let now = Utc::now().naive_utc();
        let user = query_as::<_, User>(
            "INSERT INTO users (email, encrypted_password, created_at, updated_at) 
             VALUES ($1, $2, $3, $3) RETURNING *"
        )
        .bind(email)
        .bind(encrypted_password)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(user)
    }

    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<User>> {
        let user = query_as::<_, User>("SELECT * FROM users WHERE email = $1")
            .bind(email)
            .fetch_optional(&self.pool)
            .await?;
        
        Ok(user)
    }

    pub async fn get_user_by_id(&self, id: i32) -> Result<Option<User>> {
        let user = query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .ok();
        
        Ok(user)
    }

    // JWT blacklist methods
    pub async fn blacklist_token(&self, jti: &str, exp: NaiveDateTime) -> Result<()> {
        query("INSERT INTO jwt_denylists (jti, exp, created_at, updated_at) VALUES ($1, $2, $3, $3)")
            .bind(jti)
            .bind(exp)
            .bind(Utc::now().naive_utc())
            .execute(&self.pool)
            .await?;
        
        Ok(())
    }

    pub async fn is_token_blacklisted(&self, jti: &str) -> Result<bool> {
        let result = query("SELECT id FROM jwt_denylists WHERE jti = $1")
            .bind(jti)
            .fetch_optional(&self.pool)
            .await?;
        
        Ok(result.is_some())
    }

    // Article methods
    pub async fn create_article(&self, title: Option<&str>, short_description: Option<&str>, description: Option<&str>) -> Result<Article> {
        let article = query_as::<_, Article>(
            "INSERT INTO articles (title, short_description, description, created_at, updated_at) 
             VALUES ($1, $2, $3, $4, $4) RETURNING *"
        )
        .bind(title)
        .bind(short_description)
        .bind(description)
        .bind(Utc::now().naive_utc())
        .fetch_one(&self.pool)
        .await?;
        
        Ok(article)
    }

    pub async fn get_article_by_id(&self, id: i32) -> Result<Option<Article>> {
        let article = query_as::<_, Article>("SELECT * FROM articles WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        
        Ok(article)
    }

    pub async fn get_all_articles(&self) -> Result<Vec<Article>> {
        let articles = query_as::<_, Article>("SELECT * FROM articles ORDER BY created_at DESC")
            .fetch_all(&self.pool)
            .await?;
        
        Ok(articles)
    }

    pub async fn update_article(&self, id: i32, title: Option<&str>, short_description: Option<&str>, description: Option<&str>) -> Result<Article> {
        let article = query_as::<_, Article>(
            "UPDATE articles SET title = $1, short_description = $2, description = $3, updated_at = $4 
             WHERE id = $5 RETURNING *"
        )
        .bind(title)
        .bind(short_description)
        .bind(description)
        .bind(Utc::now().naive_utc())
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(article)
    }

    // Comment methods
    pub async fn get_comments_for_article(&self, article_id: i32) -> Result<Vec<Comment>> {
        let comments = sqlx::query_as::<_, Comment>(
            "SELECT id, content, article_id, created_at, updated_at FROM comments WHERE article_id = $1"
        )
        .bind(i64::from(article_id))
        .fetch_all(&self.pool)
        .await?;
        
        Ok(comments)
    }

    pub async fn get_comments_content_for_article(&self, article_id: i32) -> Result<Vec<String>> {
        let rows = query("SELECT content FROM comments WHERE article_id = $1 ORDER BY created_at ASC")
            .bind(i64::from(article_id))
            .fetch_all(&self.pool)
            .await?;
        
        let comments: Vec<String> = rows
            .iter()
            .filter_map(|row| row.get::<Option<String>, _>("content"))
            .collect();
        
        Ok(comments)
    }

    pub async fn get_comments_count_for_article(&self, article_id: i32) -> Result<i64> {
        let row = query("SELECT COUNT(*) as count FROM comments WHERE article_id = $1")
            .bind(i64::from(article_id))
            .fetch_one(&self.pool)
            .await?;
        
        Ok(row.get("count"))
    }

    // Like methods
    pub async fn get_likes_for_article(&self, article_id: i32) -> Result<(i32, i32)> {
        let row = query(
            "SELECT COALESCE(SUM(likes), 0) as total_likes, COALESCE(SUM(dislikes), 0) as total_dislikes 
             FROM likes WHERE likeable_type = 'Article' AND likeable_id = $1"
        )
        .bind(i64::from(article_id))
        .fetch_optional(&self.pool)
        .await?;
        
        match row {
            Some(row) => {
                let likes: i64 = row.get("total_likes");
                let dislikes: i64 = row.get("total_dislikes");
                #[allow(clippy::cast_possible_truncation)]
                Ok((likes as i32, dislikes as i32))
            }
            None => Ok((0, 0))
        }
    }

    // File storage methods
    pub async fn create_blob(&self, key: &str, filename: &str, content_type: Option<&str>, 
                           service_name: &str, byte_size: i64, checksum: Option<&str>) -> Result<ActiveStorageBlob> {
        let blob = query_as::<_, ActiveStorageBlob>(
            "INSERT INTO active_storage_blobs (key, filename, content_type, service_name, byte_size, checksum, created_at) 
             VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING *"
        )
        .bind(key)
        .bind(filename)
        .bind(content_type)
        .bind(service_name)
        .bind(byte_size)
        .bind(checksum)
        .bind(Utc::now().naive_utc())
        .fetch_one(&self.pool)
        .await?;
        
        Ok(blob)
    }

    pub async fn get_blob_by_id(&self, id: i32) -> Result<Option<ActiveStorageBlob>> {
        let blob = query_as::<_, ActiveStorageBlob>("SELECT * FROM active_storage_blobs WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        
        Ok(blob)
    }

    pub async fn create_attachment(&self, name: &str, record_type: &str, record_id: i64, blob_id: i64) -> Result<ActiveStorageAttachment> {
        let attachment = query_as::<_, ActiveStorageAttachment>(
            "INSERT INTO active_storage_attachments (name, record_type, record_id, blob_id, created_at) 
             VALUES ($1, $2, $3, $4, $5) RETURNING *"
        )
        .bind(name)
        .bind(record_type)
        .bind(record_id)
        .bind(blob_id)
        .bind(Utc::now().naive_utc())
        .fetch_one(&self.pool)
        .await?;
        
        Ok(attachment)
    }

    pub async fn get_attachment_for_article(&self, article_id: i32, name: &str) -> Result<Option<(ActiveStorageAttachment, ActiveStorageBlob)>> {
        let row = query(
            "SELECT a.*, b.* FROM active_storage_attachments a 
             JOIN active_storage_blobs b ON a.blob_id = b.id 
             WHERE a.record_type = 'Article' AND a.record_id = $1 AND a.name = $2"
        )
        .bind(i64::from(article_id))
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;
        
        match row {
            Some(row) => {
                let attachment = ActiveStorageAttachment {
                    id: row.get("id"),
                    name: row.get("name"),
                    record_type: row.get("record_type"),
                    record_id: row.get("record_id"),
                    blob_id: row.get("blob_id"),
                    created_at: row.get("created_at"),
                };
                
                let blob = ActiveStorageBlob {
                    id: row.get(11), // Offset for blob fields
                    key: row.get(12),
                    filename: row.get(13),
                    content_type: row.get(14),
                    metadata: row.get(15),
                    service_name: row.get(16),
                    byte_size: row.get(17),
                    checksum: row.get(18),
                    created_at: row.get(19),
                };
                
                Ok(Some((attachment, blob)))
            }
            None => Ok(None)
        }
    }

    pub async fn get_image_url_for_article(&self, article_id: i32) -> Result<Option<String>> {
        if let Some((_, blob)) = self.get_attachment_for_article(article_id, "image").await? {
            // Generate URL similar to Rails Active Storage format
            let base_url = std::env::var("BASE_URL").expect("BASE_URL environment variable must be set");
            let url = format!("{}/rails/active_storage/blobs/redirect/{}/{}", 
                            base_url, blob.key, blob.filename);
            Ok(Some(url))
        } else {
            Ok(None)
        }
    }

    // Comment methods
    pub async fn create_comment(&self, content: Option<&str>, article_id: i64) -> Result<Comment> {
        let comment = query_as::<_, Comment>(
            "INSERT INTO comments (content, article_id, created_at, updated_at) 
             VALUES ($1, $2, $3, $3) RETURNING *"
        )
        .bind(content)
        .bind(article_id)
        .bind(Utc::now().naive_utc())
        .fetch_one(&self.pool)
        .await?;
        
        Ok(comment)
    }

    pub async fn get_comment_by_id(&self, id: i32) -> Result<Option<Comment>> {
        let comment = query_as::<_, Comment>("SELECT * FROM comments WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        
        Ok(comment)
    }

    pub async fn update_comment(&self, id: i32, content: Option<&str>) -> Result<Comment> {
        let comment = query_as::<_, Comment>(
            "UPDATE comments SET content = $1, updated_at = $2 WHERE id = $3 RETURNING *"
        )
        .bind(content)
        .bind(Utc::now().naive_utc())
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(comment)
    }

    pub async fn delete_comment(&self, id: i32) -> Result<()> {
        query("DELETE FROM comments WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        
        Ok(())
    }

    // Like methods
    pub async fn create_like(&self, likes: Option<i32>, dislikes: Option<i32>, 
                            likeable_type: &str, likeable_id: i64) -> Result<Like> {
        let like = query_as::<_, Like>(
            "INSERT INTO likes (likes, dislikes, likeable_type, likeable_id, created_at, updated_at) 
             VALUES ($1, $2, $3, $4, $5, $5) RETURNING *"
        )
        .bind(likes)
        .bind(dislikes)
        .bind(likeable_type)
        .bind(likeable_id)
        .bind(Utc::now().naive_utc())
        .fetch_one(&self.pool)
        .await?;
        
        Ok(like)
    }

    pub async fn get_like_by_id(&self, id: i32) -> Result<Option<Like>> {
        let like = query_as::<_, Like>("SELECT * FROM likes WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        
        Ok(like)
    }

    pub async fn update_like(&self, id: i32, likes: Option<i32>, dislikes: Option<i32>) -> Result<Like> {
        let like = query_as::<_, Like>(
            "UPDATE likes SET likes = $1, dislikes = $2, updated_at = $3 WHERE id = $4 RETURNING *"
        )
        .bind(likes)
        .bind(dislikes)
        .bind(Utc::now().naive_utc())
        .bind(id)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(like)
    }

    pub async fn delete_like(&self, id: i32) -> Result<()> {
        query("DELETE FROM likes WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        
        Ok(())
    }
}
