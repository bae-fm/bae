use std::any::type_name;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit_services::KeyedDetailDelivery;
use bae_gpui_storage_manager::{GpuiFileRow, GpuiProgressRing};
use bae_gpui_work_budgets::{WorkBudget, GLIDE_AT_60_HZ_DRAWS};
use gpui::TestAppContext;

use super::inspector_window::{details, file, inspector, push_share, sending, InspectorTest};

#[gpui::test]
async fn a_late_file_answer_shows_nothing(_cx: &mut TestAppContext) {
    let mut test = InspectorTest::open(inspector(Vec::new(), vec![file("one"), file("two")])).await;
    let (line, storage) = (test.view.app.host.line.clone(), test.storage.clone());
    let selected = test.inspector.clone();
    let answer =
        |id: &str| Ok(KeyedDetailDelivery { id: Some(id.into()), value: Some(details(id)) });
    let budget = WorkBudget::discrete("Select a second file before the first one answers")
        .allow_draws(6, "GPUI draws each press and release and the second file's details");
    test.view.counted(budget, |input| {
        let hand_on = |input: &mut HarnessWindow| {
            input.visual.run_until_parked();
            while line.hand_on_next() {
                input.visual.run_until_parked();
            }
        };
        input.click("file:one");
        input.click("file:two");
        storage.file_read().owe(answer("one"));
        hand_on(input);
        assert!(input.visual.debug_bounds("storage-file-close").is_none());
        assert!(selected.read_with(&input.visual, |inspector, _| inspector.file().is_none()));
        storage.file_read().owe(answer("two"));
    });
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_some());
    test.view.input("Close the details", |window| window.click("storage-file-close"));
    assert!(test.view.input.visual.debug_bounds("storage-file-close").is_none());
    drop(selected);
    test.finish();
}

#[gpui::test]
async fn a_pushed_share_renders_that_ring_alone(_cx: &mut TestAppContext) {
    let files = vec![sending("one"), sending("two"), file("three")];
    let mut test = InspectorTest::open(inspector(Vec::new(), files)).await;
    test.view.app.cx.update(|cx| cx.set_reduce_motion(false));
    let pane = test.view.window.update(&mut test.view.app.cx, |view, _, _| view.pane.clone());
    let pane = pane.unwrap();
    let (rows, rings) = pane.read_with(&test.view.app.cx, |pane, cx| {
        let row = |file| pane.file_row(file).expect("the list shows the file").clone();
        let rows = ["one", "two", "three"].map(|file| row(file).entity_id());
        let ring = |file| row(file).read(cx).ring().expect("a sent file has a ring").entity_id();
        (rows, [ring("one"), ring("two")])
    });
    let shares = test.shares.clone();
    push_share(&shares, "one", 0.25);
    test.view.app.settle().unwrap();

    let counts = test.view.app.counted(
        WorkBudget::discrete("Glide one file's ring")
            .allow_draws(GLIDE_AT_60_HZ_DRAWS, "A quarter-second glide includes its endpoints"),
        |_| push_share(&shares, "one", 0.75),
    );
    let renders = |view: &str, id| {
        counts
            .values()
            .filter_map(|window| window.renders.get(view))
            .filter_map(|views| views.get(&id))
            .sum::<usize>()
    };
    assert!(renders(type_name::<GpuiProgressRing>(), rings[0]) > 1);
    assert_eq!(renders(type_name::<GpuiProgressRing>(), rings[1]), 0);
    assert_eq!(renders(type_name::<GpuiFileRow>(), rows[1]), 0);
    assert_eq!(renders(type_name::<GpuiFileRow>(), rows[2]), 0);
    drop(pane);
    test.finish();
}

#[gpui::test]
async fn an_arrow_selects_the_next_file(_cx: &mut TestAppContext) {
    let mut test = InspectorTest::open(inspector(Vec::new(), vec![file("one"), file("two")])).await;
    let (line, storage) = (test.view.app.host.line.clone(), test.storage.clone());
    let selected = test.inspector.clone();
    let answer =
        |id: &str| Ok(KeyedDetailDelivery { id: Some(id.into()), value: Some(details(id)) });
    let select = |test: &mut InspectorTest, label, act: &dyn Fn(&mut HarnessWindow), id: &str| {
        let budget = WorkBudget::discrete(label)
            .allow_draws(4, "GPUI draws the selection and then the file's details");
        test.view.counted(budget, |input| {
            act(input);
            storage.file_read().owe(answer(id));
            input.visual.run_until_parked();
            while line.hand_on_next() {
                input.visual.run_until_parked();
            }
        });
    };
    let shown = |test: &InspectorTest| {
        selected.read_with(&test.view.app.cx, |inspector, _| {
            inspector.file().map(|file| file.id.clone())
        })
    };
    select(&mut test, "Click the first file", &|input| input.click("file:one"), "one");
    select(&mut test, "Press the down arrow", &|input| input.shortcut("down"), "two");
    assert_eq!(shown(&test).as_deref(), Some("two"));
    select(&mut test, "Press the up arrow", &|input| input.shortcut("up"), "one");
    assert_eq!(shown(&test).as_deref(), Some("one"));

    test.view.input.activate_accessibility();
    let tree = test.view.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    for name in ["one.flac, 34.1 MB", "two.flac, 34.1 MB"] {
        assert!(
            nodes
                .values()
                .any(|node| node["aria"]["role"] == "Button" && node["aria"]["label"] == name),
            "no row named {name} in {tree}"
        );
    }
    drop(selected);
    test.finish();
}
