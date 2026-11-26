use sqlx::{Error, SqlitePool};
use crate::media::model::{MediaFile, MediaItem};

#[derive(Clone)]
pub struct MediaRepository {
    pool: SqlitePool,
}

impl MediaRepository {
    pub fn new(pool: SqlitePool) -> Self { Self { pool } }

    pub async fn list_all(&self) -> Result<Vec<MediaItem>, Error> {
        sqlx::query_as("select * from media_items").fetch_all(&self.pool).await
    }

    pub async fn get_by_id(&self, id: i32) -> Result<Option<MediaItem>, Error> {
        sqlx::query_as("select * from media_items where id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn add_media(&self, media_type: String, title: String) -> Result<MediaItem, Error> {
        sqlx::query_as(
            "INSERT INTO media_items (media_type, title) VALUES ($1, $2)
                 RETURNING *",
        )
            .bind(media_type)
            .bind(title)
            .fetch_one(&self.pool).await.map_err(|e| e.into())
    }

    pub async fn add_path_for_movie(&self, movie_id: i32, file_path: String) {
        sqlx::query(
            "INSERT INTO media_files (media_id, file_path) VALUES ($1, $2)"
        )
            .bind(movie_id)
            .bind(file_path)
            .fetch_optional(&self.pool).await.unwrap();
    }

    pub async fn get_file_path_for_movie(&self, movie_id: i32) -> Result<Option<MediaFile>, Error> {
        sqlx::query_as(
            "SELECT * FROM media_files WHERE media_id = $1"
        )
            .bind(movie_id)
            .fetch_optional(&self.pool).await
    }
}