use super::*;

#[test]
fn a_name_is_blank_by_the_rule_that_refuses_it() {
    assert!(entered_name_is_blank(String::new()));
    assert!(entered_name_is_blank(" \t\n".to_string()));
    assert!(!entered_name_is_blank("  Evening ".to_string()));
}
