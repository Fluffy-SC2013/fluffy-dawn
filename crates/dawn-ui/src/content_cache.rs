use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::Arc,
};

#[derive(Default)]
pub(super) struct ContentCache {
    key: String,
    pub(super) items: Arc<Vec<catalog::ContentItem>>,
    media: BTreeMap<(String, String), Option<PathBuf>>,
    deployed: BTreeSet<String>,
}

impl DawnAppView {
    pub(super) fn prepare_catalog(&mut self, cx: &mut Context<Self>) -> bool {
        // Only in-memory identities here: no filesystem access on animation frames.
        let key = format!(
            "{}|{:?}|{}|{:?}|{:?}",
            self.state.scan.scanned_at_ms,
            self.state.settings.active_instance,
            self.state.settings.locale,
            self.state.settings.dismissed_mods,
            self.state
                .library
                .iter()
                .map(|p| &p.archive_hash)
                .collect::<Vec<_>>()
        );
        if self.content_cache.borrow().key == key {
            return true;
        }
        if self.pending_catalog.as_ref() == Some(&key) {
            return false;
        }
        self.pending_catalog = Some(key.clone());
        let state = self.state.clone();
        let task = cx.background_executor().spawn(async move {
            let items = state.content_catalog();
            let mut cache = ContentCache::default();
            for item in &items {
                for media in item
                    .presentation
                    .avatar
                    .iter()
                    .chain(&item.presentation.gallery)
                {
                    cache.media.insert(
                        (item.id.clone(), media.path.clone()),
                        state.content_item_media(item, media),
                    );
                }
                if let (Some(hash), Some(game)) = (&item.archive_hash, state.game()) {
                    if dawn_sdk::sdk_archive_installed(
                        std::path::Path::new(&game.data_dir),
                        &item.id,
                        hash,
                    ) {
                        cache.deployed.insert(hash.clone());
                    }
                }
            }

            cache.items = Arc::new(items);
            cache.key = key;
            cache
        });
        cx.spawn(async move |this, cx| {
            let cache = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.pending_catalog.as_ref() == Some(&cache.key) {
                    this.pending_catalog = None;
                    this.content_cache.replace(cache);
                    cx.notify();
                }
            });
        })
        .detach();
        false
    }
    pub(super) fn cached_content_media(
        &self,
        item: &catalog::ContentItem,
        media: &dawn_sdk::Media,
    ) -> Option<PathBuf> {
        self.content_cache
            .borrow()
            .media
            .get(&(item.id.clone(), media.path.clone()))
            .cloned()
            .flatten()
    }
    pub(super) fn cached_archive_deployed(&self, hash: &str) -> bool {
        self.content_cache.borrow().deployed.contains(hash)
    }
}
