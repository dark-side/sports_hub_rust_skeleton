use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: i32,
    pub email: String,
    pub encrypted_password: String,
    pub reset_password_token: Option<String>,
    pub reset_password_sent_at: Option<NaiveDateTime>,
    pub remember_created_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Article {
    pub id: i32,
    pub title: Option<String>,
    pub short_description: Option<String>,
    pub description: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Comment {
    pub id: i32,
    pub content: Option<String>,
    pub article_id: i64,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Like {
    pub id: i32,
    pub likes: Option<i32>,
    pub dislikes: Option<i32>,
    pub likeable_type: String,
    pub likeable_id: i64,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct JwtDenylist {
    pub id: i32,
    pub jti: Option<String>,
    pub exp: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ActiveStorageBlob {
    pub id: i32,
    pub key: String,
    pub filename: String,
    pub content_type: Option<String>,
    pub metadata: Option<String>,
    pub service_name: String,
    pub byte_size: i64,
    pub checksum: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ActiveStorageAttachment {
    pub id: i32,
    pub name: String,
    pub record_type: String,
    pub record_id: i64,
    pub blob_id: i64,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ActiveStorageVariantRecord {
    pub id: i32,
    pub blob_id: i64,
    pub variation_digest: String,
}

// Request DTOs
#[derive(Debug, Deserialize, Validate)]
pub struct UserRegistrationRequest {
    pub user: UserRegistration,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UserRegistration {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 6))]
    pub password: String,
    pub password_confirmation: String,
}

impl UserRegistration {
    pub fn validate_passwords(&self) -> std::result::Result<(), validator::ValidationErrors> {
        if self.password != self.password_confirmation {
            let mut errors = validator::ValidationErrors::new();
            let mut error = validator::ValidationError::new("password_confirmation");
            error.message = Some("Passwords do not match".into());
            errors.add("password_confirmation", error);
            return Err(errors);
        }
        
        Ok(())
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct UserSignInRequest {
    pub user: UserSignIn,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UserSignIn {
    #[validate(email)]
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct UserSignOutRequest {
    pub user: UserSignOut,
}

#[derive(Debug, Deserialize)]
pub struct UserSignOut {
    pub email: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateArticleRequest {
    #[validate(length(min = 1))]
    pub title: Option<String>,
    pub short_description: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateArticleRequest {
    pub title: Option<String>,
    pub short_description: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateCommentRequest {
    #[validate(length(min = 1))]
    pub content: Option<String>,
    pub article_id: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCommentRequest {
    pub content: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateLikeRequest {
    pub likes: Option<i32>,
    pub dislikes: Option<i32>,
    pub likeable_type: String,
    pub likeable_id: i64,
}

// Response DTOs
#[derive(Debug, Serialize)]
pub struct UserRegistrationResponse {
    pub id: i32,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct UserSignInResponse {
    pub id: i32,
    pub email: String,
    pub authentication_token: String,
}

#[derive(Debug, Serialize)]
pub struct UserSignOutResponse {
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ArticleResponse {
    pub id: i32,
    pub title: Option<String>,
    pub short_description: Option<String>,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub article_likes: i32,
    pub article_dislikes: i32,
    pub comments_count: i64,
    pub comments_content: Vec<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub details: Option<String>,
}

impl From<&str> for ErrorResponse {
    fn from(error: &str) -> Self {
        Self {
            error: error.to_string(),
            details: None,
        }
    }
}

impl From<String> for ErrorResponse {
    fn from(error: String) -> Self {
        Self {
            error,
            details: None,
        }
    }
}
