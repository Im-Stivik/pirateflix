use axum::{extract::{State}, routing::get, Json, Router};
use my_app_core::App;
use std::sync::Arc;
use axum::extract::Path;
use axum::routing::post;
use my_app_core::media::model::{FullMediaView, MediaBaseView, AddMediaRequest};

pub fn build_router(app: Arc<App>) -> Router {
    Router::new().
        route("/media", get(list_media))
        .route("/media/{id}", get(get_media_by_id))
        .route("/media", post(add_media))
        .with_state(app)
}

async fn list_media(State(app): State<Arc<App>>) -> Json<Vec<MediaBaseView>> {
    let media = app.media.list_all().await.unwrap();
    Json(media)
}

async fn get_media_by_id(
    State(app): State<Arc<App>>,
    Path(id): Path<i32>,
) -> Json<FullMediaView>{
    Json(app.media.get_by_id(id).await.unwrap())
}

async fn add_media(
    State(app): State<Arc<App>>,
    Json(input): Json<AddMediaRequest>
) -> Json<FullMediaView> {
    Json(app.media.add_media(input).await)
}