use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct MediaItem {
    pub id: i32,
    imdb_id: Option<String>,
    pub media_type: String,
    title: String,
    overview: Option<String>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    release_year: Option<i32>,
    rating: Option<f32>,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct EpisodeItem {
    pub id: i32,
    show_id: i32,
    season_number: i32,
    episode_number: i32,
    title: String,
}

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct EpisodeItemWithPath {
    pub id: i32,
    show_id: i32,
    season_number: i32,
    episode_number: i32,
    title: String,
    file_path: String,
}

#[derive(Debug, Clone, sqlx::FromRow, Deserialize)]
pub struct AddMovieRequest {
    pub title: String,
    pub file_path: String
}

#[derive(Debug, Clone, sqlx::FromRow, Deserialize)]
pub struct AddEpisodeSubRequest {
    pub title: String,
    pub episode_number: i32,
    pub season_number: i32,
    pub file_path: String,
}

#[derive(Debug, Clone, sqlx::FromRow, Deserialize)]
pub struct AddSeriesRequest {
    pub title: String,
    pub episodes: Vec<AddEpisodeSubRequest>
}

#[derive(Debug, Serialize)]
pub struct MediaBaseView {
    id: i32,
    media_type: String,
    title: String,
    poster_path: Option<String>
}


impl From<MediaItem> for MediaBaseView {
    fn from(m: MediaItem) -> Self {
        Self {
            id: m.id,
            media_type: m.media_type,
            title: m.title,
            poster_path: m.poster_path
        }
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct FullMediaView {
    pub id: i32,
    imdb_id: Option<String>,
    pub media_type: String,
    title: String,
    overview: Option<String>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    release_year: Option<i32>,
    rating: Option<f32>,
    pub file_path: Option<String>,
    pub episodes: Option<Vec<EpisodeItemWithPath>>,
}

impl From<MediaItem> for FullMediaView {
    fn from(m: MediaItem) -> Self {
        Self {
            id: m.id,
            imdb_id: m.imdb_id,
            media_type: m.media_type,
            title: m.title,
            overview: m.overview,
            poster_path: m.poster_path,
            backdrop_path: m.backdrop_path,
            release_year: m.release_year,
            rating: m.rating,
            file_path: None,
            episodes: None,
        }
    }
}
impl FullMediaView {
    pub fn get_type(&self) -> String {
        self.media_type.clone()
    }
}


#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct MediaFile {
    id: i32,
    media_id: i32,
    episode_id: Option<i32>,
    pub file_path: String,
    codec: Option<String>,
    size_bytes: Option<i64>
}
