use super::*;

/// Signals with `barcode` and `text`, and nothing else read.
fn signals(barcode: BarcodeSignal, text: TextSignal) -> Signals {
    Signals {
        pane: PaneSignals {
            origin: bae_catalogs::AudioOrigin::default(),
            disc_id: DiscIdSignal::Absent,
            barcode,
            text,
            isrcs: Vec::new(),
            track_titles: Vec::new(),
        },
        text_pool: Vec::new(),
    }
}

#[test]
fn signals_still_scanning_are_not_settled() {
    let settled_text = || TextSignal::Settled { catalogs: Vec::new(), free_text: Vec::new() };
    let scanning_text = || TextSignal::Scanning { catalogs: Vec::new(), free_text: Vec::new() };
    let scanning_barcode = BarcodeSignal::Scanning { codes: Vec::new() };
    assert_eq!(SettledSignals::of(signals(scanning_barcode, settled_text())), None);
    assert_eq!(SettledSignals::of(signals(BarcodeSignal::Absent, scanning_text())), None);

    let settled = signals(BarcodeSignal::Absent, settled_text());
    assert_eq!(
        SettledSignals::of(settled.clone()).map(SettledSignals::into_signals),
        Some(settled)
    );
}
