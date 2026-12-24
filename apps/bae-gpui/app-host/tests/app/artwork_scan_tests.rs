use std::sync::{Arc, Barrier};

use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::FakeApp;

#[gpui::test]
async fn registers_once_per_library(_cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(FakeLibrary::new("second-library")));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();

    let first = app.host.libraries[0].artwork_analyzers();
    assert_eq!(first.len(), 1);
    assert!(app.host.libraries[1].artwork_analyzers().is_empty());
    let analyzer = &first[0];
    app.interaction(
        WorkBudget::discrete("Read two artwork images").allow_draws(0, "The analyzer uses no view"),
        |_| {
            let barrier = Barrier::new(2);
            let (first, second) = std::thread::scope(|scope| {
                let first = scope.spawn(|| {
                    barrier.wait();
                    analyzer
                        .analyze(
                            include_bytes!(
                                "../../../services/artwork/fixtures/duplicate-codes.png"
                            )
                            .to_vec(),
                        )
                        .unwrap()
                });
                let second = scope.spawn(|| {
                    barrier.wait();
                    analyzer
                        .analyze(
                            include_bytes!("../../../services/artwork/fixtures/oriented-code.jpg")
                                .to_vec(),
                        )
                        .unwrap()
                });
                (first.join().unwrap(), second.join().unwrap())
            });
            assert_eq!(first.barcodes, ["0123456789012"]);
            assert_eq!(second.barcodes, ["4006381333931"]);
            let first_words: Vec<_> =
                first.text_lines.iter().flat_map(|line| line.split_whitespace()).collect();
            let second_words: Vec<_> =
                second.text_lines.iter().flat_map(|line| line.split_whitespace()).collect();
            assert!(first_words.contains(&"LBL-1001"), "{first:?}");
            assert!(second_words.contains(&"QRS-2034"), "{second:?}");
            assert!(!first_words.contains(&"QRS-2034"));
            assert!(!second_words.contains(&"LBL-1001"));
        },
    );

    app.cx.update(|cx| {
        app.root
            .update(cx, |root, _, cx| root.switch_library("second-library".into(), cx))
            .unwrap()
            .unwrap();
    });
    app.settle().unwrap();
    assert_eq!(app.host.libraries[0].artwork_analyzers().len(), 1);
    assert_eq!(app.host.libraries[1].artwork_analyzers().len(), 1);
    app.finish();
}
