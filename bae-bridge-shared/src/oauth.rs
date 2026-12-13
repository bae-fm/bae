#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDropboxAccess {
    AppFolder,
    FullDropbox,
}

mirror_enum! {
    BridgeDropboxAccess = coven::DropboxAccess,
    from_core: fn,
    into_core: fn,
    variants: { AppFolder, FullDropbox },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeOAuthAccess {
    Dropbox { access: BridgeDropboxAccess },
    OneDrive,
}

mirror_enum! {
    BridgeOAuthAccess = coven::OAuthAccess,
    from_core: pub fn,
    into_core: pub fn,
    variants: { Dropbox(access: (BridgeDropboxAccess)), OneDrive },
}
