use bae_gpui_bae_kit::BridgeStorageFailure;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;
use serde_json::Value;

use super::s3_form_window::{typed, S3FormWindow};

/// The role, name and value of each node the screen reader reads, in order.
fn read(form: &mut S3FormWindow) -> Vec<Value> {
    let nodes = form.window.component.input.read_in_order();
    nodes.into_iter().map(|mut node| node["aria"].take()).collect()
}

async fn reads_each_field(refused: bool) {
    let mut form = S3FormWindow::open(typed()).await;
    if refused {
        form.refuse(BridgeStorageFailure::RegionMismatch);
    }
    form.window.component.counted(
        WorkBudget::discrete("Activate accessibility")
            .allow_draws(1, "GPUI publishes the accessibility tree"),
        |input| input.activate_accessibility(),
    );

    let read = read(&mut form);
    let fields: Vec<_> = read
        .iter()
        .filter(|node| node["role"] == "TextInput" || node["role"] == "PasswordInput")
        .map(|node| node["label"].as_str().expect("a field has a name"))
        .collect();
    assert_eq!(fields, ["Endpoint", "Region", "Bucket", "Access key ID", "Secret access key"]);

    let row = read.iter().position(|node| node["role"] == "Group").expect("each row is a group");
    let next = |from: usize| {
        from + 1 + read[from + 1..].iter().position(|node| node["role"] == "Group").expect("a row")
    };
    let region = next(row);
    let parts: Vec<_> = read[region + 1..next(region)]
        .iter()
        .filter_map(|node| node["label"].as_str().or_else(|| node["value"].as_str()))
        .collect();
    let mut expected = vec!["Region", "Region"];
    if refused {
        expected.push("The region or endpoint does not match this S3 storage.");
    }
    assert_eq!(parts, expected, "{read:?}");
    form.finish();
}

#[gpui::test]
async fn reads_each_field_with_its_label(_cx: &mut TestAppContext) {
    reads_each_field(false).await;
}

#[gpui::test]
async fn reads_each_field_with_its_label_and_error(_cx: &mut TestAppContext) {
    reads_each_field(true).await;
}
