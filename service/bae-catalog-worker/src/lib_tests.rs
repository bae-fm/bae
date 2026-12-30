use super::{keep_panics, PANICKED};

/// A panic's message may quote a request, and the failure's text is kept.
#[test]
fn a_panic_is_kept_as_its_place_alone() {
    keep_panics();

    let panicked = std::panic::catch_unwind(|| panic!("artist alpha"));

    assert!(panicked.is_err());
    let kept = PANICKED.with_borrow(String::clone);
    assert!(kept.starts_with("the module panicked at "), "{kept}");
    assert!(kept.contains("lib_tests.rs:"), "{kept}");
    assert!(!kept.contains("artist alpha"), "{kept}");
}
