use super::error::ContentAppError;
use super::ports::{ContentRepository, ContentSummary};
use crate::modules::content::domain::{Content, ContentKind, ContentMode, Section};

pub struct ContentService<'a, R> {
    repo: &'a R,
}

impl<'a, R: ContentRepository> ContentService<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        Self { repo }
    }

    pub async fn create(
        &self,
        title: &str,
        kind: ContentKind,
        mode: Option<ContentMode>,
        by: u64,
    ) -> Result<u64, ContentAppError> {
        let content = Content::new_draft(title, kind, mode)?;
        self.repo.insert(&content, by).await
    }

    pub async fn get(&self, id: u64) -> Result<Content, ContentAppError> {
        self.repo.find(id).await?.ok_or(ContentAppError::NotFound)
    }

    pub async fn list(&self) -> Result<Vec<ContentSummary>, ContentAppError> {
        self.repo.list().await
    }

    pub async fn save_draft(&self, id: u64, title: &str, sections: Vec<Section>) -> Result<Content, ContentAppError> {
        let mut content = self.get(id).await?;
        content.rename(title)?;
        content.replace_sections(sections)?;
        self.repo.update(&content).await?;
        Ok(content)
    }

    pub async fn mark_ready(&self, id: u64) -> Result<Content, ContentAppError> {
        let mut content = self.get(id).await?;
        content.mark_ready()?;
        self.repo.update(&content).await?;
        Ok(content)
    }

    pub async fn archive(&self, id: u64) -> Result<(), ContentAppError> {
        let mut content = self.get(id).await?;
        content.archive();
        self.repo.update(&content).await
    }

    pub async fn duplicate(&self, id: u64, by: u64) -> Result<u64, ContentAppError> {
        let content = self.get(id).await?;
        self.repo.insert(&content.duplicate(), by).await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::modules::content::domain::{ContentError, ContentStatus, SubtestType};

    #[derive(Default)]
    struct FakeRepo(Mutex<Vec<Content>>);

    impl ContentRepository for FakeRepo {
        async fn insert(&self, content: &Content, _by: u64) -> Result<u64, ContentAppError> {
            let mut all = self.0.lock().unwrap();
            let id = all.len() as u64 + 1;
            all.push(Content {
                id: Some(id),
                ..content.clone()
            });
            Ok(id)
        }

        async fn find(&self, id: u64) -> Result<Option<Content>, ContentAppError> {
            Ok(self.0.lock().unwrap().iter().find(|c| c.id == Some(id)).cloned())
        }

        async fn update(&self, content: &Content) -> Result<(), ContentAppError> {
            let mut all = self.0.lock().unwrap();
            let slot = all
                .iter_mut()
                .find(|c| c.id == content.id)
                .ok_or(ContentAppError::NotFound)?;
            *slot = content.clone();
            Ok(())
        }

        async fn list(&self) -> Result<Vec<ContentSummary>, ContentAppError> {
            Ok(self
                .0
                .lock()
                .unwrap()
                .iter()
                .map(|c| ContentSummary {
                    id: c.id.unwrap(),
                    title: c.title.clone(),
                    kind: c.kind,
                    status: c.status,
                })
                .collect())
        }
    }

    #[tokio::test]
    async fn buat_lalu_ambil() {
        let repo = FakeRepo::default();
        let service = ContentService::new(&repo);
        let id = service
            .create("TO 1", ContentKind::Tryout, Some(ContentMode::Latihan), 1)
            .await
            .unwrap();
        assert_eq!(service.get(id).await.unwrap().status, ContentStatus::Draft);
        assert_eq!(service.list().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn konten_kosong_tidak_bisa_ready() {
        let repo = FakeRepo::default();
        let service = ContentService::new(&repo);
        let id = service
            .create("TO 1", ContentKind::Tryout, Some(ContentMode::Latihan), 1)
            .await
            .unwrap();
        let result = service.mark_ready(id).await;
        assert!(matches!(
            result,
            Err(ContentAppError::Domain(ContentError::NotReady(_)))
        ));
    }

    #[tokio::test]
    async fn arsip_tidak_bisa_disimpan_lagi() {
        let repo = FakeRepo::default();
        let service = ContentService::new(&repo);
        let id = service
            .create("TO 1", ContentKind::Tryout, Some(ContentMode::Latihan), 1)
            .await
            .unwrap();
        service.archive(id).await.unwrap();
        let section = Section {
            subtest: SubtestType::Pu,
            duration_minutes: 10,
            questions: vec![],
        };
        let result = service.save_draft(id, "TO 1", vec![section]).await;
        assert!(matches!(result, Err(ContentAppError::Domain(ContentError::Archived))));
    }

    #[tokio::test]
    async fn konten_tidak_ada() {
        let repo = FakeRepo::default();
        assert!(matches!(
            ContentService::new(&repo).get(99).await,
            Err(ContentAppError::NotFound)
        ));
    }
}
