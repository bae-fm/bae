//! The crate's own test tools, shared by tests across its modules: files a
//! test makes misbehave and the import service a unit test starts. The
//! fixture files, the gate and the file-read counter are in `bae-import-base`.

pub(crate) mod files {
    //! Files a test makes misbehave.

    use bae_util::test_files::TestFolder;
    use std::path::Path;

    /// Keeps `path`, a file in `folder`, from opening until dropped, without
    /// touching its size or modification time: no permission to read it on
    /// Unix, an exclusive handle on Windows.
    pub(crate) struct UnopenableFile<'folder> {
        #[cfg(unix)]
        folder: &'folder TestFolder,
        #[cfg(unix)]
        path: std::path::PathBuf,
        #[cfg(windows)]
        _exclusive: std::fs::File,
        #[cfg(windows)]
        _folder: std::marker::PhantomData<&'folder TestFolder>,
    }

    impl<'folder> UnopenableFile<'folder> {
        pub(crate) fn block(folder: &'folder TestFolder, path: &Path) -> Self {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                folder.set_permissions(path, std::fs::Permissions::from_mode(0o000));
                Self { folder, path: path.to_path_buf() }
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                let exclusive =
                    folder.open_with(path, std::fs::OpenOptions::new().read(true).share_mode(0));
                Self { _exclusive: exclusive, _folder: std::marker::PhantomData }
            }
        }
    }

    #[cfg(unix)]
    impl Drop for UnopenableFile<'_> {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            self.folder.set_permissions(&self.path, std::fs::Permissions::from_mode(0o600));
        }
    }
}

pub(crate) mod import {
    //! The import service a unit test starts over a bare library store, from the
    //! parts the app's composition root would hand it: the catalog sessions, the
    //! remote image cache, the clock, ids and diagnostics, and the token that
    //! ends it with the library.

    use crate::{CatalogSessions, ImportServiceHandle};
    use bae_diagnostics::Diagnostics;
    use bae_local_cache::images::RemoteImageCache;
    use bae_store::Store;
    use coven::{ClockRef, IdSourceRef};
    use tokio_util::sync::CancellationToken;

    /// What an import service over one test store is started from. Every service
    /// started from it shares its catalog sessions, so a Discogs key one stores
    /// is the next one's too.
    pub(crate) struct TestImport {
        db: Store,
        catalogs: CatalogSessions,
        remote_images: RemoteImageCache,
        clock: ClockRef,
        ids: IdSourceRef,
        diagnostics: Diagnostics,
        closing: CancellationToken,
    }

    impl TestImport {
        /// Over `database` on `clock` and `ids`, asking `providers`, which were
        /// built on `http`, reporting to `diagnostics`.
        #[expect(
            clippy::disallowed_methods,
            reason = "test code: it takes the runtime the test runs on"
        )]
        pub(crate) fn new(
            db: Store,
            providers: bae_catalogs::providers::Providers,
            http: bae_util::http::Http,
            clock: ClockRef,
            ids: IdSourceRef,
            diagnostics: Diagnostics,
        ) -> Self {
            let remote_images = RemoteImageCache::for_test(http, db.clone(), diagnostics.clone());
            let catalogs = CatalogSessions::new(
                providers,
                db.clone(),
                bae_preferences::PreferencesRow::new(db.clone()),
                diagnostics.clone(),
                tokio::runtime::Handle::current(),
            );
            Self {
                db,
                catalogs,
                remote_images,
                clock,
                ids,
                diagnostics,
                closing: CancellationToken::new(),
            }
        }

        /// The catalog sessions the services ask through.
        pub(crate) fn catalogs(&self) -> &CatalogSessions {
            &self.catalogs
        }

        /// Start an import service, as opening the library does.
        #[expect(
            clippy::disallowed_methods,
            reason = "test code: it takes the runtime the test runs on"
        )]
        pub(crate) async fn start(&self) -> Result<ImportServiceHandle, crate::ImportError> {
            crate::ImportService::start(
                tokio::runtime::Handle::current(),
                self.db.clone(),
                bae_records::test_fixtures::test_records(&self.db),
                bae_records::test_fixtures::test_cover_lists(&self.db),
                self.catalogs.clone(),
                self.remote_images.clone(),
                bae_members::Profiles::new(self.db.clone(), self.db.test_sources().files().clone()),
                self.diagnostics.clone(),
                crate::tables::ImportTables::new(self.db.clone()),
                crate::import_list::ImportList::new(self.db.clone()),
                self.clock.clone(),
                self.ids.clone(),
                self.db.test_sources().files().clone(),
                std::num::NonZeroUsize::MIN,
                self.closing.child_token(),
            )
            .await
        }

        /// [`Self::start`] reading folders' tags through `file_tags`.
        #[expect(
            clippy::disallowed_methods,
            reason = "test code: it takes the runtime the test runs on"
        )]
        pub(crate) async fn start_reading_tags_with(
            &self,
            file_tags: std::sync::Arc<dyn crate::file_tag_reader::FileTagReader>,
        ) -> Result<ImportServiceHandle, crate::ImportError> {
            crate::ImportService::start_reading_tags_through(
                tokio::runtime::Handle::current(),
                self.db.clone(),
                bae_records::test_fixtures::test_records(&self.db),
                bae_records::test_fixtures::test_cover_lists(&self.db),
                self.catalogs.clone(),
                self.remote_images.clone(),
                bae_members::Profiles::new(self.db.clone(), self.db.test_sources().files().clone()),
                self.diagnostics.clone(),
                crate::tables::ImportTables::new(self.db.clone()),
                crate::import_list::ImportList::new(self.db.clone()),
                self.clock.clone(),
                self.ids.clone(),
                self.db.test_sources().files().clone(),
                std::num::NonZeroUsize::MIN,
                self.closing.child_token(),
                file_tags,
            )
            .await
        }

        /// Edit this library's preferences in one write of their row, as the
        /// settings screens do.
        pub(crate) async fn edit_preferences(
            &self,
            edit: impl FnOnce(&mut bae_preferences::Preferences) + Send + 'static,
        ) {
            bae_preferences::PreferencesRow::new(self.db.clone())
                .edit(move |prefs| {
                    edit(prefs);
                    Ok(())
                })
                .await
                .expect("the test's preferences are stored");
        }
    }
}
