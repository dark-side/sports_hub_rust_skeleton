use axum::{extract::{Path, State}, Json};
use std::sync::Arc;
use validator::Validate;

use crate::{
    database::Database,
    errors::{AppError, Result},
    models::{ArticleResponse, CreateArticleRequest, UpdateArticleRequest},
};

pub async fn get_all_articles(
    State(db): State<Arc<Database>>,
) -> Result<Json<Vec<ArticleResponse>>> {
    let articles = db.get_all_articles().await?;
    
    let mut article_responses = Vec::new();
    
    for article in articles {
        let comments_content = db.get_comments_content_for_article(article.id).await?;
        let comments_count = db.get_comments_count_for_article(article.id).await?;
        let (article_likes, article_dislikes) = db.get_likes_for_article(article.id).await?;
        let image_url = db.get_image_url_for_article(article.id).await?;
        
        article_responses.push(ArticleResponse {
            id: article.id,
            title: article.title,
            short_description: article.short_description,
            description: article.description,
            image_url,
            article_likes,
            article_dislikes,
            comments_count,
            comments_content,
            created_at: article.created_at,
            updated_at: article.updated_at,
        });
    }
    
    Ok(Json(article_responses))
}

pub async fn get_article_by_id(
    State(db): State<Arc<Database>>,
    Path(id): Path<i32>,
) -> Result<Json<ArticleResponse>> {
    let article = db
        .get_article_by_id(id)
        .await?
        .ok_or_else(|| AppError::NotFound("Article not found".to_string()))?;
    
    let comments_content = db.get_comments_content_for_article(article.id).await?;
    let comments_count = db.get_comments_count_for_article(article.id).await?;
    let (article_likes, article_dislikes) = db.get_likes_for_article(article.id).await?;
    let image_url = db.get_image_url_for_article(article.id).await?;
    
    let article_response = ArticleResponse {
        id: article.id,
        title: article.title,
        short_description: article.short_description,
        description: article.description,
        image_url,
        article_likes,
        article_dislikes,
        comments_count,
        comments_content,
        created_at: article.created_at,
        updated_at: article.updated_at,
    };
    
    Ok(Json(article_response))
}

pub async fn create_article(
    State(db): State<Arc<Database>>,
    Json(payload): Json<CreateArticleRequest>,
) -> Result<Json<ArticleResponse>> {
    // Note: In production, authentication should be handled via middleware
    // For now, we'll skip authentication to get the basic functionality working
    
    // Validate request
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;
    
    let article = db
        .create_article(
            payload.title.as_deref(),
            payload.short_description.as_deref(),
            payload.description.as_deref(),
        )
        .await?;
    
    let article_response = ArticleResponse {
        id: article.id,
        title: article.title,
        short_description: article.short_description,
        description: article.description,
        image_url: None,
        article_likes: 0,
        article_dislikes: 0,
        comments_count: 0,
        comments_content: vec![],
        created_at: article.created_at,
        updated_at: article.updated_at,
    };
    
    Ok(Json(article_response))
}

pub async fn update_article(
    State(db): State<Arc<Database>>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateArticleRequest>,
) -> Result<Json<ArticleResponse>> {
    // Note: In production, authentication should be handled via middleware
    // Check if article exists
    let existing_article = db
        .get_article_by_id(id)
        .await?
        .ok_or_else(|| AppError::NotFound("Article not found".to_string()))?;
    
    // Update article with new values or keep existing ones
    let title = payload.title.as_deref().or(existing_article.title.as_deref());
    let short_description = payload.short_description.as_deref().or(existing_article.short_description.as_deref());
    let description = payload.description.as_deref().or(existing_article.description.as_deref());
    
    let article = db.update_article(id, title, short_description, description).await?;
    
    let comments_content = db.get_comments_content_for_article(article.id).await?;
    let comments_count = db.get_comments_count_for_article(article.id).await?;
    let (article_likes, article_dislikes) = db.get_likes_for_article(article.id).await?;
    let image_url = db.get_image_url_for_article(article.id).await?;
    
    let article_response = ArticleResponse {
        id: article.id,
        title: article.title,
        short_description: article.short_description,
        description: article.description,
        image_url,
        article_likes,
        article_dislikes,
        comments_count,
        comments_content,
        created_at: article.created_at,
        updated_at: article.updated_at,
    };
    
    Ok(Json(article_response))
}
