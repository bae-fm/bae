use super::*;
impl AppServices {
    delegate_async!(manager, standing => standing() -> Result<bae_app_base::LibraryStanding, bae_app_base::LibraryError>);
}
