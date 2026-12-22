use std::sync::Arc;

use bae_gpui_bae_kit::BridgePeopleList;
use bae_gpui_bae_kit_services::{PeopleLists, WorkPageReads};
use bae_gpui_fake_core::{FakePeople, OwedAnswers};

#[test]
fn people_reads_require_a_fixture() {
    let people = FakePeople::new(OwedAnswers::default(), Arc::default());
    let work = people.subscribe_work_head("work-1".into()).err().unwrap();
    assert!(work.to_string().contains("subscribe_work_head(work-1)"));

    let merge = people
        .people_count(BridgePeopleList::PersonMerge {
            person_id: "person-1".into(),
            text: String::new(),
        })
        .err()
        .unwrap();
    assert!(merge.to_string().contains("PersonMerge"));
    assert!(merge.to_string().contains("person-1"));
}
