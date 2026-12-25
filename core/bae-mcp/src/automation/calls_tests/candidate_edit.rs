//! A candidate read gives the draft's form as stored, whether or not an
//! import takes it, and says why one doesn't. A change of a label or barcode
//! row names it by the id the read gives.

use super::*;

/// Call `tool` on the candidate `key`, whose draft takes the value.
async fn call(fixture: &Fixture, key: &str, tool: AutomationTool, mut input: Value) {
    input["candidate_key"] = Value::String(key.to_string());
    fixture.automation.call_tool(tool, input).await.expect("the draft takes the value");
}

/// The candidate `key`'s form, as `import_candidate_get` answers it.
async fn read_edit(fixture: &Fixture, key: &str) -> Value {
    let read = serde_json::to_value(fixture.get_candidate(key).await.expect("the read"))
        .expect("the candidate serializes");
    read["edit"].clone()
}

#[tokio::test]
async fn a_form_an_import_refuses_reads_with_its_values_and_the_reason() {
    let fixture = automation_over().await;
    let key = scan(&fixture, "Album").await;
    for (tool, input) in [
        (
            AutomationTool::ImportCandidateEditFieldSet,
            serde_json::json!({ "field": "album_title", "value": "  " }),
        ),
        (
            AutomationTool::ImportCandidateEditFieldSet,
            serde_json::json!({ "field": "pressing_year", "value": " 1991 " }),
        ),
        (
            AutomationTool::ImportCandidateLabelChange,
            serde_json::json!({
                "change": { "kind": "add", "name": "Label Name", "catalog_number": "CAT-1" },
            }),
        ),
        (
            AutomationTool::ImportCandidateBarcodeChange,
            serde_json::json!({ "change": { "kind": "add", "code": "0123456789012" } }),
        ),
        (
            AutomationTool::ImportCandidateBarcodeChange,
            serde_json::json!({ "change": { "kind": "add", "code": "" } }),
        ),
        (
            AutomationTool::ImportCandidatePressingFactSet,
            serde_json::json!({
                "fact": { "kind": "medium_count", "medium": "dvd", "count": 2 },
            }),
        ),
    ] {
        call(&fixture, &key, tool, input).await;
    }

    let edit = read_edit(&fixture, &key).await;
    assert_eq!(edit["error"], "Album title is required");
    assert_eq!(edit["album_title"], "  ");
    assert_eq!(edit["album_year"], "");
    assert_eq!(edit["pressing"]["year"], " 1991 ");
    assert_eq!(edit["pressing"]["labels"][0]["name"], "Label Name");
    assert_eq!(edit["pressing"]["labels"][0]["catalog_number"], "CAT-1");
    assert_eq!(edit["pressing"]["barcodes"][0]["code"], "0123456789012");
    assert_eq!(edit["pressing"]["barcodes"][1]["code"], "");
    assert_eq!(edit["pressing"]["facts"]["media"].as_array().unwrap().len(), 1);
    assert_eq!(edit["tracks"].as_array().unwrap().len(), 1, "{edit}");

    let listed = serde_json::to_value(fixture.list_candidates().await).unwrap();
    assert_eq!(listed[0]["edit"], edit);
}

#[tokio::test]
async fn a_change_reaches_the_row_whose_id_the_read_gives() {
    let fixture = automation_over().await;
    let key = scan(&fixture, "Album").await;
    let labels = AutomationTool::ImportCandidateLabelChange;
    let barcodes = AutomationTool::ImportCandidateBarcodeChange;
    for name in ["Label One", "Label Two"] {
        let change = serde_json::json!({ "kind": "add", "name": name, "catalog_number": "" });
        call(&fixture, &key, labels, serde_json::json!({ "change": change })).await;
    }
    for code in ["0123456789012", "5012345678900"] {
        let change = serde_json::json!({ "kind": "add", "code": code });
        call(&fixture, &key, barcodes, serde_json::json!({ "change": change })).await;
    }

    let added = read_edit(&fixture, &key).await;
    let id = |list: &str, at: usize| added["pressing"][list][at]["id"].clone();
    for (tool, change) in [
        (
            labels,
            serde_json::json!({
                "kind": "catalog_number", "id": id("labels", 1), "catalog_number": "CAT-2",
            }),
        ),
        (labels, serde_json::json!({ "kind": "remove", "id": id("labels", 0) })),
        (
            barcodes,
            serde_json::json!({
                "kind": "code", "id": id("barcodes", 1), "code": "4006381333931",
            }),
        ),
        (barcodes, serde_json::json!({ "kind": "remove", "id": id("barcodes", 0) })),
    ] {
        call(&fixture, &key, tool, serde_json::json!({ "change": change })).await;
    }

    let changed = read_edit(&fixture, &key).await;
    assert_eq!(
        changed["pressing"]["labels"],
        serde_json::json!([{
            "id": id("labels", 1),
            "name": "Label Two",
            "catalog_number": "CAT-2",
            "musicbrainz_label_id": null,
            "discogs_label_id": null,
        }])
    );
    assert_eq!(
        changed["pressing"]["barcodes"],
        serde_json::json!([{ "id": id("barcodes", 1), "code": "4006381333931" }])
    );
}
