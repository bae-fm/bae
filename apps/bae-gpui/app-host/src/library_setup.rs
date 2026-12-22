use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};

mod bootstrap_code_form_tests;
mod bootstrap_following_tests;
mod create_library_form_tests;
mod fake_bridge_host_tests;
mod library_removals_tests;
mod library_settings_tab_tests;
mod open_failure_offer_tests;
mod reset_failure_offer_tests;
mod welcome_library_row_tests;
mod welcome_listings_tests;

fn strings() -> Strings {
    Strings::new(
        LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    )
}
