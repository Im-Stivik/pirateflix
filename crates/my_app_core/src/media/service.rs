use sqlx::Error;
use crate::media::model::{MediaBaseView, FullMediaView, AddMovieRequest, AddSeriesRequest};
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

        else if media.media_type.clone() == "series" {
            let episodes = self.repo.get_episodes_for_series(media.id).await.unwrap();
            media.episodes = Option::from(episodes)
        }

        Option::from(media)
    }

    pub async fn add_movie(&self, req: AddMovieRequest) -> FullMediaView {
        let new_media = self.repo.add_media("movie".to_string(), req.title).await.unwrap();

        self.repo.add_path_for_media(new_media.id, None, req.file_path).await;

        self.get_by_id(new_media.id).await.unwrap()
    }

    pub async fn add_series(&self, req: AddSeriesRequest) -> FullMediaView {
        let new_media = self.repo.add_media("series".to_string(), req.title).await.unwrap();

        for episode in req.episodes {
            let episode_result = self.repo.add_episode_for_series(new_media.id, episode.episode_number, episode.season_number, episode.title).await.unwrap();
            self.repo.add_path_for_media(new_media.id, Option::from(episode_result.id), episode.file_path).await
        }

        self.get_by_id(new_media.id).await.unwrap()
    }
}