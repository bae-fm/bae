use std::{
    borrow::Cow,
    io,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeCoverImageSource, BridgePictureFit,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_views::view_work_counter::{ElementWork, ViewWorkCounter};
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_test_support::Settling;
use gpui::{
    px, size, AppContext, AtlasKey, AtlasTextureId, AtlasTile, DevicePixels, HeadlessAppContext,
    HeadlessAtlas, NoopTextSystem, PlatformAtlas, PlatformHeadlessRenderer, Scene, Size,
};
use image::RgbaImage;

use super::{cover, png, CoverFixture, LogoFixture, CALL};

#[derive(Default)]
struct Atlas {
    storage: HeadlessAtlas,
    uploads: Mutex<Vec<AtlasKey>>,
}

impl PlatformAtlas for Atlas {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> gpui::Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> gpui::Result<Option<AtlasTile>> {
        self.storage.get_or_insert_with(key.clone(), &mut || {
            let image = build()?;
            if image.is_some() {
                self.uploads.lock().unwrap().push(key.clone());
            }
            Ok(image)
        })
    }

    fn remove(&self, key: &AtlasKey) {
        self.storage.remove(key);
    }

    fn remove_where(&self, predicate: &mut dyn FnMut(&AtlasKey) -> bool) {
        self.storage.remove_where(predicate);
    }

    fn texture_bytes(&self, id: AtlasTextureId) -> usize {
        self.storage.texture_bytes(id)
    }

    fn take_glyphs_invalidated(&self) -> bool {
        self.storage.take_glyphs_invalidated()
    }

    fn contains(&self, key: &AtlasKey) -> bool {
        self.storage.contains(key)
    }
}

struct Renderer(Arc<Atlas>);

impl PlatformHeadlessRenderer for Renderer {
    fn render_scene_to_image(
        &mut self,
        _: &Scene,
        _: Size<DevicePixels>,
    ) -> gpui::Result<RgbaImage> {
        Err(io::Error::other("The atlas test records texture inserts").into())
    }

    fn render_scene(&mut self, _: &Scene, _: Size<DevicePixels>) -> gpui::Result<()> {
        Ok(())
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.0.clone()
    }
}

fn record_uploads(
    atlas: &Atlas,
    cx: &mut HeadlessAppContext,
    window: gpui::AnyWindowHandle,
    work: &ViewWorkCounter,
) -> usize {
    let inserted = std::mem::take(&mut *atlas.uploads.lock().unwrap());
    cx.update_window(window, |_, window, cx| {
        for key in inserted {
            if matches!(key, AtlasKey::Image(_) | AtlasKey::Svg(_)) {
                ViewWorkCounter::element(window, cx, "Pictures and marks", ElementWork::Upload);
            }
        }
    })
    .unwrap();
    work.take()
        .values()
        .map(|window| {
            window
                .element_work
                .get(&("Pictures and marks", ElementWork::Upload))
                .copied()
                .unwrap_or(0)
        })
        .sum()
}

#[test]
fn recycled_and_moving_pictures_reuse_atlas_entries() {
    let atlas = Arc::new(Atlas::default());
    let mut cx =
        HeadlessAppContext::with_platform(Arc::new(NoopTextSystem::new()), Arc::new(()), {
            let atlas = atlas.clone();
            move || Ok(Some(Box::new(Renderer(atlas.clone()))))
        });
    let line = OwedAnswers::default();
    line.hold(CALL);
    let fake = Arc::new(FakeImages::new(line.clone()));
    let store = ImageStore::new(fake.clone(), cx.background_executor().clone());
    let decodes = Arc::new(AtomicUsize::new(0));
    store.observe_decodes({
        let decodes = decodes.clone();
        move |_| {
            decodes.fetch_add(1, Ordering::Relaxed);
        }
    });
    let (settling, work) = cx.update(|cx| {
        cx.set_reduce_motion(false);
        (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx))
    });
    let old = cover("old", "1");
    let new: ImageContent =
        BridgeCoverImageSource::Embedded { candidate_key: vec![1], hash: "new".into() }.into();
    let cover_window = cx
        .open_window(size(px(160.), px(160.)), |_, cx| {
            cx.new(|cx| CoverFixture {
                images: store.clone(),
                source: Some(old.clone()),
                focus: cx.focus_handle(),
                clicks: 0,
                strings: Strings::new(
                    LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
                        .resolve(),
                    MessageBugs::new(|detail| panic!("{detail}")),
                ),
            })
        })
        .unwrap();
    cx.run_until_parked();
    assert_eq!(record_uploads(&atlas, &mut cx, cover_window.into(), &work), 1);
    cx.advance_clock(Duration::from_millis(1300));
    cx.update_window(cover_window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    assert_eq!(record_uploads(&atlas, &mut cx, cover_window.into(), &work), 0);
    assert_eq!(decodes.load(Ordering::Relaxed), 0);

    fake.answer_image(&new, 240, BridgePictureFit::Cover, Ok(Some(png())));
    cx.update(|cx| {
        cover_window.update(cx, |view, _, cx| {
            view.source = Some(new.clone());
            cx.notify();
        })
    })
    .unwrap();
    settling.wait_for_shot(&mut cx, None, |_| store.unanswered_images()).unwrap();
    assert_eq!(decodes.load(Ordering::Relaxed), 1);
    let image = store.cached_image(&new, 240, BridgePictureFit::Cover).unwrap();
    assert!(cx
        .update_window(cover_window.into(), |_, window, _| { window.has_image_atlas_entry(&image) })
        .unwrap());
    assert_eq!(record_uploads(&atlas, &mut cx, cover_window.into(), &work), 1);
    fake.answer_image(&old, 240, BridgePictureFit::Cover, Ok(Some(png())));
    line.release(CALL);
    settling.wait_for_shot(&mut cx, None, |_| store.unanswered_images()).unwrap();
    assert_eq!(record_uploads(&atlas, &mut cx, cover_window.into(), &work), 0);
    assert_eq!(decodes.load(Ordering::Relaxed), 1);

    let logo_window = cx
        .open_window(size(px(200.), px(200.)), |_, cx| {
            cx.new(|_| LogoFixture { show: true, bob: true, top: px(0.) })
        })
        .unwrap();
    cx.run_until_parked();
    assert_eq!(record_uploads(&atlas, &mut cx, logo_window.into(), &work), 3);
    cx.advance_clock(Duration::from_millis(3650));
    let frames = cx
        .update_window(logo_window.into(), |_, window, cx| window.simulate_next_frame(cx))
        .unwrap();
    assert!(frames > 0);
    assert_eq!(record_uploads(&atlas, &mut cx, logo_window.into(), &work), 0);
    assert_eq!(decodes.load(Ordering::Relaxed), 1);
}
