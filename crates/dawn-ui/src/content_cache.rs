use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    rc::Rc,
};

#[derive(Default)]
pub(super) struct ContentCache {
    key: String,
    items: Rc<Vec<catalog::ContentItem>>,
    media: BTreeMap<(String, String), Option<PathBuf>>,
    deployed: BTreeSet<String>,
}

impl DawnAppView {
    pub(super) fn cached_content_catalog(&self) -> Rc<Vec<catalog::ContentItem>> {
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
        let mut cache = self.content_cache.borrow_mut();
        if cache.key != key {
            let items = self.state.content_catalog();
            cache.media.clear();
            cache.deployed.clear();
            for item in &items {
                for media in item
                    .presentation
                    .avatar
                    .iter()
                    .chain(&item.presentation.gallery)
                {
                    cache.media.insert(
                        (item.id.clone(), media.path.clone()),
                        self.state.content_item_media(item, media),
                    );
                }
                if let (Some(hash), Some(game)) = (&item.archive_hash, self.state.game()) {
                    if dawn_sdk::sdk_archive_installed(
                        std::path::Path::new(&game.data_dir),
                        &item.id,
                        hash,
                    ) {
                        cache.deployed.insert(hash.clone());
                    }
                }
            }
            cache.items = Rc::new(items);
            cache.key = key;
        }
        cache.items.clone()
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
