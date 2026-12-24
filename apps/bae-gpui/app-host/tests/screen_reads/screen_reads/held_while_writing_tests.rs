use bae_gpui_bae_kit::HeldWhileWriting;

#[test]
fn start_then_end() {
    let mut held = None;
    HeldWhileWriting::start(&mut held, "a");
    assert_eq!(held.as_ref().map(HeldWhileWriting::value), Some(&"a"));
    HeldWhileWriting::end(&mut held);
    assert!(held.is_none());
}

#[test]
fn overlapping_writes() {
    let mut held = None;
    HeldWhileWriting::start(&mut held, "a");
    HeldWhileWriting::start(&mut held, "b");
    assert_eq!(held.as_ref().map(HeldWhileWriting::value), Some(&"b"));

    HeldWhileWriting::end(&mut held);
    assert_eq!(held.as_ref().map(HeldWhileWriting::value), Some(&"b"));
    HeldWhileWriting::end(&mut held);
    assert!(held.is_none());
}

#[test]
fn retried_write() {
    let mut held = None;
    HeldWhileWriting::show(&mut held, "a");
    HeldWhileWriting::start(&mut held, "a");
    HeldWhileWriting::end(&mut held);
    assert!(held.is_none());

    HeldWhileWriting::show(&mut held, "b");
    HeldWhileWriting::start(&mut held, "b");
    HeldWhileWriting::start(&mut held, "a");
    HeldWhileWriting::end(&mut held);
    assert_eq!(held.as_ref().map(HeldWhileWriting::value), Some(&"a"));
    HeldWhileWriting::end(&mut held);
    assert!(held.is_none());
}

#[test]
fn show_keeps_count() {
    let mut held = None;
    HeldWhileWriting::show(&mut held, "a");
    assert_eq!(held.as_ref().map(HeldWhileWriting::value), Some(&"a"));
    assert!(!HeldWhileWriting::start(&mut held, "a"));
    assert!(!HeldWhileWriting::start(&mut held, "a"));
    HeldWhileWriting::show(&mut held, "b");

    assert!(!HeldWhileWriting::end(&mut held));
    assert_eq!(held.as_ref().map(HeldWhileWriting::value), Some(&"b"));
    assert!(HeldWhileWriting::end(&mut held));
    assert!(held.is_none());
}
