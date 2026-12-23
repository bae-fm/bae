//! The per-source switches of Settings' Import section, which the Find online pane reads.

use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    strings::shipped_locales, text, BridgeError, BridgeErrorCategory, BridgeLookupCatalog,
};
use bae_gpui_bae_kit_services::{ConfigEdit, Library, LibrarySessionOpener, PreparedLibrary};
use bae_gpui_fake_core::{FakeAppHandle, FakeBridgeHost, FakeLibrary, OwedAnswers};
use gpui::TestAppContext;

/// The result of `future` once the fake has answered each call it makes.
async fn answered<T: 'static>(
    line: &OwedAnswers,
    future: impl Future<Output = T> + 'static,
    cx: &mut TestAppContext,
) -> T {
    let task = cx.foreground_executor().spawn(future);
    cx.run_until_parked();
    while line.hand_on_next() {
        cx.run_until_parked();
    }
    task.await
}

async fn open(
    library: FakeLibrary,
    cx: &mut TestAppContext,
) -> (OwedAnswers, Library<FakeAppHandle>) {
    let host = FakeBridgeHost::empty_device();
    let prepared = host.prepared(Arc::new(library));
    let opener = LibrarySessionOpener::new(cx.executor(), "en".into());
    let library =
        answered(
            &host.line,
            async move {
                opener.open_with(move || PreparedLibrary::open(&prepared, false), || true).await
            },
            cx,
        )
        .await
        .expect("the fake library opens");
    (host.line.clone(), library)
}

fn switch(source: BridgeLookupCatalog, enabled: bool) -> ConfigEdit {
    ConfigEdit::MetadataSourceEnabled { source, enabled }
}

/// A switch writes the value it is set to, never a flip, so two windows that disagree cannot
/// leave the setting inverted.
#[gpui::test]
async fn the_write_carries_the_value_it_is_set_to(cx: &mut TestAppContext) {
    let (line, library) = open(FakeLibrary::new("source-switches"), cx).await;
    let edits = [
        switch(BridgeLookupCatalog::Discogs, false),
        switch(BridgeLookupCatalog::MusicBrainz, true),
    ];

    for edit in &edits {
        answered(&line, library.edit_config(edit.clone()), cx).await.unwrap();
    }

    let written = line
        .calls()
        .into_iter()
        .filter(|call| call.name == "edit_config")
        .map(|call| call.arguments)
        .collect::<Vec<_>>();
    assert_eq!(written, edits.map(|edit| format!("{edit:?}")));
}

#[gpui::test]
async fn a_refused_write_is_thrown(cx: &mut TestAppContext) {
    let refusal =
        BridgeError::diagnostic(BridgeErrorCategory::Internal, "The fixture refused the write");
    let mut fixture = FakeLibrary::new("refused-switch");
    fixture.config_edit = Err(refusal.clone());
    let (line, library) = open(fixture, cx).await;

    let written =
        answered(&line, library.edit_config(switch(BridgeLookupCatalog::Discogs, false)), cx).await;

    assert_eq!(written, Err(refusal));
}

#[test]
fn the_source_switch_strings_ship_in_every_locale() {
    let words = |locale: &str| {
        let strings = crate::test_strings::strings_in(locale);
        [
            text!(strings, Localizable, "Search %@", "Discogs"),
            text!(strings, Localizable, "No source to search"),
            text!(strings, Localizable, "Add %@ to find more pressings", "Discogs"),
            text!(
                strings,
                Localizable,
                "Many regional releases, reissues and vinyl pressings are only on %@. Tokens are free: create one in your %@ account settings.",
                "Discogs",
                "Discogs"
            ),
        ]
        .map(|words| words.into_owned())
    };
    let english = words("en");
    for locale in shipped_locales().iter().filter(|locale| **locale != "en") {
        for (translated, english) in words(locale).iter().zip(&english) {
            assert_ne!(translated, english, "{locale} has no translation of {english}");
        }
    }
}
