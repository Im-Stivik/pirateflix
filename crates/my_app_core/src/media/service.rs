use sqlx::Error;
use crate::media::model::{MediaBaseView, FullMediaView, AddMediaRequest};
use crate::media::repository::MediaRepository;

#[derive(Clone)]
pub struct MediaService {
    repo: MediaRepository,
}

impl MediaService {
    pub fn new(repo: MediaRepository) -> MediaService { Self { repo } }

    pub async fn list_all(&self) -> Result<Vec<MediaBaseView>, Error> {
        let media = self.repo.list_all().await?;

        let media = media.into_iter().map(MediaBaseView::from);

        Ok(media.collect())
    }

    pub async fn get_by_id(&self, id: i32) -> Option<FullMediaView> {
        let mut media = self.repo.get_by_id(id).await.unwrap().map(FullMediaView::from).unwrap();

        if media.media_type.clone() == "movie" {
            let file_object = self.repo.get_file_path_for_movie(id).await;

            media.file_path = Option::from(file_object.unwrap().unwrap().file_path);
        }

        Option::from(media)
    }

    pub async fn add_media(&self, req: AddMediaRequest) -> FullMediaView {
        let new_media = self.repo.add_media(req.media_type, req.title).await.unwrap();

        if new_media.media_type == "movie" {
            self.repo.add_path_for_movie(new_media.id, req.file_path.unwrap()).await
        }

        self.get_by_id(new_media.id).await.unwrap()
    }
}