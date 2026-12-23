#![cfg(all(debug_assertions, target_os = "linux"))]

mod settings;

use bae_gpui_app_host::{stage, test_strings, FakeApp};
