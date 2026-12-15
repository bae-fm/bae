//! A store kept between runs: created and grown once, closed, its folder and
//! device keychain kept, and opened again from a copy of both by its id, as a
//! test reopens a store another process made.
//!
//! The keychain is coven's in-memory one, never the person's: what a store
//! needs of it to open again (its device id and keys) goes to a file beside
//! the folder.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Instant;

use coven::{ClockRef, Coven, StoreId};

use crate::{configure_store, Schema, Store, TestSources};

/// A new store on `schema` in the coven folder `coven_dir`, and the keychain
/// entries it opens with saved at `keychain`. Close it before copying the
/// folder.
pub async fn create_kept(
    schema: Schema,
    coven_dir: &Path,
    keychain: &Path,
    clock: ClockRef,
) -> Store {
    let installation = Coven::in_memory(coven_dir.to_path_buf());
    let sources = TestSources::on(&clock);
    let handle = crate::test_devices::create_test_store(
        sources.builder(&installation),
        schema,
        "Test Library",
        "Test Device",
    )
    .await
    .expect("create the kept store");
    installation.save_device_keychain(keychain).expect("save the kept keychain");
    sources.store(handle)
}

/// The store `id` that `create_kept` made, in a copy of its closed folder at
/// `coven_dir`, over a copy of the keychain file saved at `keychain`.
pub async fn open_kept(
    schema: Schema,
    coven_dir: &Path,
    keychain: &Path,
    id: StoreId,
    clock: ClockRef,
) -> Store {
    let sources = TestSources::on(&clock);
    let (_, handle) =
        open_over_saved_keychain(schema, coven_dir, keychain, id, &sources, |builder| builder)
            .await;
    sources.store(handle)
}

/// Writes the rows of `start..end` into a store, with originals for the files
/// it names under the folder given: a kept seed's own rows.
pub type SeedFn =
    for<'a> fn(&'a Store, &'a Path, u64, u64) -> Pin<Box<dyn Future<Output = ()> + 'a>>;

/// Stores on one schema, grown by one seed function to each of `sizes`, made
/// once and kept under `target/bench-seed`, so that every run opens a copy.
pub struct KeptSeeds {
    pub schema: Schema,
    /// Raise this when `seed` writes different rows, so that KeptSeeds makes
    /// the seeds again.
    pub version: u32,
    /// The sizes go from smallest to largest; KeptSeeds makes each size's
    /// store from a copy of the store before it.
    pub sizes: &'static [u64],
    pub seed: SeedFn,
    /// Whose seed `seed` is: the path of the function, or of the constant
    /// whose closure writes the rows. A function pointer has no address that
    /// stays the same across builds, so this name stands for it in the name of
    /// the seeds' folder.
    pub seed_name: &'static str,
}

impl KeptSeeds {
    /// The folder holding the kept seeds for this schema, this seed and this
    /// coven: a change to the schema's SQL, to `version`, to `seed_name`, to
    /// `sizes` or to the coven pin names another folder, and KeptSeeds makes
    /// the seeds again in that folder.
    fn root(&self) -> PathBuf {
        use sha2::{Digest, Sha256};
        let mut key = Sha256::new();
        for sql in self.schema.sql() {
            key.update(sql.len().to_le_bytes());
            key.update(sql);
        }
        key.update(self.version.to_le_bytes());
        key.update(self.seed_name.len().to_le_bytes());
        key.update(self.seed_name);
        for size in self.sizes {
            key.update(size.to_le_bytes());
        }
        let mut pin: Vec<&str> = include_str!("../../../../Cargo.lock")
            .lines()
            .filter(|line| line.contains("bae-fm/coven"))
            .collect();
        pin.sort_unstable();
        pin.dedup();
        assert!(!pin.is_empty(), "Cargo.lock names no coven pin");
        for line in pin {
            key.update(line);
        }
        let key: String = key.finalize().iter().take(8).map(|byte| format!("{byte:02x}")).collect();
        bae_util::test_files::repo_root().join("target/bench-seed").join(key)
    }

    /// The kept seed of size `n`, a folder holding the closed store's folder
    /// (`app`), its keychain file and its id. `kept` makes the folder when it
    /// is missing and moves it into place only once it is complete.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: keeps the seeds under target/bench-seed, folders no library reads: a seed's closed store is copied only through coven"
    )]
    async fn kept(&self, n: u64) -> PathBuf {
        // Tests of one process start together and each finds the seed missing:
        // the first makes it while the others wait for it, instead of every
        // test creating a store at once.
        static SEEDING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
        let _seeding = SEEDING.lock().await;
        let root = self.root();
        let mut previous: Option<(u64, PathBuf)> = None;
        for size in self.sizes.iter().copied().take_while(|size| *size <= n) {
            let dir = root.join(size.to_string());
            if !dir.exists() {
                let started = Instant::now();
                // Test processes run at once and each makes the seed it finds
                // missing, so each builds in a folder of its own.
                static BUILDS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
                let building = root.join(format!(
                    "{size}.building.{}.{}",
                    std::process::id(),
                    BUILDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                ));
                if building.exists() {
                    std::fs::remove_dir_all(&building).expect("clear an unfinished seed");
                }
                std::fs::create_dir_all(&building).expect("create the seed folder");
                let app = building.join("app");
                std::fs::create_dir_all(&app).expect("create the coven folder");
                let keychain = building.join("keychain");
                let (store, from) = match &previous {
                    Some((from, before)) => {
                        coven::copy_tree(before, &building);
                        let id = read_store_id(before);
                        let store = open_kept(self.schema, &app, &keychain, id, kept_clock()).await;
                        (store, *from)
                    }
                    None => (create_kept(self.schema, &app, &keychain, kept_clock()).await, 0),
                };
                (self.seed)(&store, &root.join("originals"), from, size).await;
                store.close().await.expect("close the seeded store");
                std::fs::write(building.join("store-id"), store.store_id().to_string())
                    .expect("write the store id");
                if std::fs::rename(&building, &dir).is_ok() {
                    eprintln!("SEEDED n={size} in {:.1} s", started.elapsed().as_secs_f64());
                } else {
                    // Another process kept this seed first.
                    assert!(dir.exists(), "keep the seed");
                    std::fs::remove_dir_all(&building).expect("drop the duplicate seed");
                }
            }
            previous = Some((size, dir));
        }
        previous.expect("sizes holds n").1
    }

    /// A copy of the kept seed of size `n`, opened. The `TestFolder` owns the
    /// copy, so it must outlive the store.
    pub async fn seeded_copy(&self, n: u64) -> (Store, bae_util::test_files::TestFolder) {
        let seed = self.kept(n).await;
        let tmp = bae_util::test_files::TestFolder::new();
        coven::copy_tree(&seed, tmp.path());
        let id = parse_store_id(&tmp.read_text("store-id"));
        let store =
            open_kept(self.schema, &tmp.join("app"), &tmp.join("keychain"), id, kept_clock()).await;
        (store, tmp)
    }
}

/// The store every test starts from: the one `Store::new_test_within` opens
/// in a copy of a blank store of `schema` (`blank_store_in`), in `directory`.
pub(crate) async fn open_blank_copy(
    schema: Schema,
    directory: &Path,
    sources: &TestSources,
) -> coven::CovenHandle {
    blank_store_in(schema, directory, sources, |builder| builder).await.1
}

/// A copy of the blank store of `schema`, opened in a new installation at
/// `coven_app_dir` that `sources` makes over the blank store's saved keychain,
/// through a builder on `sources` that `configure` gives what the test needs
/// beyond bae's store, such as its storage. The blank store is created and
/// closed once for this schema and coven pin under `target/bench-seed`, so
/// every test process, each of nextest's included, copies it instead of
/// creating a store. Every copy is the same store, with the same ids and keys:
/// a test that needs two stores in one installation, identities of its own, or
/// a store's creation itself creates each store with `create_test_store`.
pub async fn blank_store_in(
    schema: Schema,
    coven_app_dir: &Path,
    sources: &TestSources,
    configure: impl FnOnce(coven::CovenBuilder) -> coven::CovenBuilder,
) -> (Coven, coven::CovenHandle) {
    fn nothing_to_seed<'a>(
        _: &'a Store,
        _: &'a Path,
        _: u64,
        _: u64,
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(async {})
    }
    let blank = KeptSeeds {
        schema,
        version: 2,
        sizes: &[0],
        seed: nothing_to_seed,
        seed_name: concat!(module_path!(), "::nothing_to_seed"),
    };
    let seed = blank.kept(0).await;
    coven::copy_tree(&seed.join("app"), coven_app_dir);
    open_over_saved_keychain(
        schema,
        coven_app_dir,
        &seed.join("keychain"),
        read_store_id(&seed),
        sources,
        configure,
    )
    .await
}

/// The store `id` in a new installation at `coven_app_dir` that `sources`
/// makes over the device keychain saved at `keychain`, opened through a
/// builder on `sources` that `configure` gives what the caller needs beyond
/// bae's store.
async fn open_over_saved_keychain(
    schema: Schema,
    coven_app_dir: &Path,
    keychain: &Path,
    id: StoreId,
    sources: &TestSources,
    configure: impl FnOnce(coven::CovenBuilder) -> coven::CovenBuilder,
) -> (Coven, coven::CovenHandle) {
    let installation =
        sources.installation_over_saved_keychain(coven_app_dir.to_path_buf(), keychain);
    let handle = configure(configure_store(sources.builder(&installation), schema))
        .open(id, |_| ())
        .await
        .expect("open the kept store");
    (installation, handle)
}

fn kept_clock() -> ClockRef {
    std::sync::Arc::new(coven::FixedClock::new(super::fixed_now().into()))
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: reads the store id a seed folder under target/bench-seed holds, no library's file"
)]
fn read_store_id(seed: &Path) -> StoreId {
    parse_store_id(&std::fs::read_to_string(seed.join("store-id")).expect("read the store id"))
}

fn parse_store_id(text: &str) -> StoreId {
    StoreId(uuid::Uuid::parse_str(text.trim()).expect("parse the store id"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_that_differ_in_their_seed_function_are_kept_apart() {
        fn first<'a>(
            _: &'a Store,
            _: &'a Path,
            _: u64,
            _: u64,
        ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
            Box::pin(async {})
        }
        fn second<'a>(
            _: &'a Store,
            _: &'a Path,
            _: u64,
            _: u64,
        ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
            Box::pin(async {})
        }
        let kept = |seed: SeedFn, seed_name| KeptSeeds {
            schema: Schema::new(&[]),
            version: 1,
            sizes: &[1],
            seed,
            seed_name,
        };
        assert_ne!(kept(first, "first").root(), kept(second, "second").root());
    }
}
