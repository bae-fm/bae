use super::EverySidedCarrierParams;
use bae_types::pressing::Medium;
use std::collections::BTreeSet;

/// The carriers the library plays side by side are those a medium names as
/// sided.
#[tokio::test]
async fn the_sided_carriers_are_the_sided_mediums() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let rows = db.read_rows(EverySidedCarrierParams {}).await.unwrap();
    let stored: BTreeSet<String> = rows.into_iter().map(|row| row.carrier).collect();
    let sided: BTreeSet<String> = Medium::ALL
        .iter()
        .filter(|medium| medium.is_sided())
        .map(|medium| medium.key().to_string())
        .collect();
    assert_eq!(stored, sided);
}
