use bae_app_base::test_libraries::{connect_storage, own_profile, storage_library};
use bae_members::profiles::AvatarError;

/// A PNG of `width` by `height` pixels in one color.
fn solid_png(width: u32, height: u32, color: [u8; 3]) -> Vec<u8> {
    png(image::RgbImage::from_pixel(width, height, image::Rgb(color)))
}

fn png(image: image::RgbImage) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[test]
fn a_profile_names_each_new_avatar_at_once() {
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let directory = bae_util::test_files::TestFolder::new();
    let (library, storage) = runtime.block_on(storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    let profiles = library.profiles().clone();
    runtime.block_on(connect_storage(library.manager(), library.store(), &storage));
    let (open, services) = crate::start_services(&runtime, &library);

    runtime.block_on(async {
        let profile = own_profile(library.profiles()).await;
        assert_eq!(library.profiles().avatar(profile.id).await.unwrap(), None);
        let first_source = solid_png(16, 16, [120, 40, 200]);
        let second_source = solid_png(16, 16, [20, 160, 90]);
        let first_jpeg = bae_util::stored_image::stored_jpeg(&first_source).unwrap();
        let second_jpeg = bae_util::stored_image::stored_jpeg(&second_source).unwrap();
        // Coven sends a file a row references with the write that references it,
        // paused uploads or not, so the files stay on this device only for as
        // long as the test holds the provider's creates.
        let gate = std::sync::Arc::new(tokio::sync::Semaphore::new(0));
        storage.gate_creations(gate.clone()).await;
        open.profiles().set_avatar_image(open.diagnostics(), Some(first_source)).await.unwrap();
        let avatar = async || profiles.profile(profile.id).await.unwrap().unwrap().avatar;
        let first = avatar().await.expect("the first avatar");
        assert_eq!(library.profiles().avatar(profile.id).await.unwrap().unwrap(), first_jpeg);
        open.profiles().set_avatar_image(open.diagnostics(), Some(second_source)).await.unwrap();
        let second = avatar().await.expect("the second avatar");
        // The profile row references each new avatar's coven file from the write
        // that sets it; a new avatar is a new file.
        assert_ne!(first.file, second.file);
        // Its version is the file's, naming this device too while the file is on
        // it only.
        assert!(second.version.starts_with(&format!("{}@", second.file.0)), "{}", second.version);
        assert_eq!(library.profiles().avatar(profile.id).await.unwrap().unwrap(), second_jpeg);
        gate.add_permits(tokio::sync::Semaphore::MAX_PERMITS);
        let listing = services.subscribe_members_view();
        let stored_version = second.file.0.to_string();
        bae_app_base::followed::pulled_matching(&listing, |listed| {
            listed
                .own
                .as_ref()
                .and_then(|own| own.profile.as_ref())
                .filter(|candidate| candidate.id == profile.id.0.to_string())
                .and_then(|candidate| candidate.avatar_version.as_deref())
                == Some(stored_version.as_str())
        })
        .await;
        let stored = avatar().await.expect("the stored avatar");
        assert_eq!(stored.file, second.file, "the upload changes no row");
        assert_eq!(
            stored.version, stored_version,
            "the version moves to the file's alone as the file is stored"
        );
        assert_eq!(library.profiles().avatar(profile.id).await.unwrap().unwrap(), second_jpeg);
        open.profiles().set_avatar_image(open.diagnostics(), None).await.unwrap();
        assert_eq!(library.profiles().avatar(profile.id).await.unwrap(), None);
        assert_eq!(avatar().await, None);
        open.close().await.unwrap();
    });
}

/// A camera-sized photo is stored as a cover is: a JPEG downscaled to fit the
/// stored edge, its aspect kept. Its pixels vary everywhere, so neither the
/// PNG source nor the JPEG compresses it away.
#[test]
fn an_oversized_avatar_is_stored_as_a_downscaled_jpeg() {
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let directory = bae_util::test_files::TestFolder::new();
    let (library, storage) = runtime.block_on(storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    runtime.block_on(connect_storage(library.manager(), library.store(), &storage));
    let (open, _) = crate::start_services(&runtime, &library);

    runtime.block_on(async {
        let profile = own_profile(library.profiles()).await;
        let edge = bae_util::stored_image::STORED_MAX_EDGE;
        let photo = png(image::RgbImage::from_fn(edge * 5, edge * 10 / 3, |x, y| {
            let mixed = x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(2_246_822_519);
            let [r, g, b, _] = mixed.to_le_bytes();
            image::Rgb([r, g, b])
        }));

        open.profiles().set_avatar_image(open.diagnostics(), Some(photo)).await.unwrap();

        let stored = library.profiles().avatar(profile.id).await.unwrap().unwrap();
        assert_eq!(image::guess_format(&stored).unwrap(), image::ImageFormat::Jpeg);
        let decoded = image::load_from_memory(&stored).unwrap();
        assert_eq!(
            (decoded.width(), decoded.height()),
            (edge, edge * 2 / 3),
            "downscaled to fit the stored edge, aspect kept"
        );
        open.close().await.unwrap();
    });
}

/// A picked PNG is stored as a cover or an artist picture would be: the
/// stored bytes are the JPEG bae makes of any image it stores.
#[test]
fn a_png_avatar_is_stored_as_covers_are() {
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let directory = bae_util::test_files::TestFolder::new();
    let (library, storage) = runtime.block_on(storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    runtime.block_on(connect_storage(library.manager(), library.store(), &storage));
    let (open, _) = crate::start_services(&runtime, &library);

    runtime.block_on(async {
        let profile = own_profile(library.profiles()).await;
        let picked = solid_png(16, 16, [120, 40, 200]);

        open.profiles().set_avatar_image(open.diagnostics(), Some(picked.clone())).await.unwrap();

        let stored = library.profiles().avatar(profile.id).await.unwrap().unwrap();
        assert_eq!(stored, bae_util::stored_image::stored_jpeg(&picked).unwrap());
        assert_eq!(image::guess_format(&stored).unwrap(), image::ImageFormat::Jpeg);
        open.close().await.unwrap();
    });
}

/// Bytes that are no image make no avatar: the setting is refused and the
/// profile keeps none.
#[test]
fn an_undecodable_avatar_is_refused() {
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let directory = bae_util::test_files::TestFolder::new();
    let (library, storage) = runtime.block_on(storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    runtime.block_on(connect_storage(library.manager(), library.store(), &storage));
    let (open, _) = crate::start_services(&runtime, &library);

    runtime.block_on(async {
        let profile = own_profile(library.profiles()).await;

        let error = open
            .profiles()
            .set_avatar_image(open.diagnostics(), Some(b"not an image".to_vec()))
            .await
            .expect_err("bytes that are no image make no avatar");

        assert!(
            matches!(error, AvatarError::Resize(bae_diagnostics::ResizeError::Image { .. })),
            "{error}"
        );
        assert_eq!(library.profiles().avatar(profile.id).await.unwrap(), None);
        open.close().await.unwrap();
    });
}
