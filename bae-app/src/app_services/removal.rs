use super::*;
impl AppServices {
    delegate_async!(manager, standing => standing() -> Result<bae_library::LibraryStanding, bae_library::LibraryError>);
}
