mirror_enum! {
    #[cfg(desktop)]
    crate::types::BridgeServerStatus = bae_app_desktop::ServerStatus,
    from_core: pub(super) fn,
    variants: {
        Disabled,
        Running { url },
        Error { error: (crate::types::BridgeServerError) },
    },
}

mirror_enum! {
    #[cfg(desktop)]
    crate::types::BridgeServerError = bae_app_desktop::ServerError,
    from_core: pub(super) fn,
    variants: {
        InvalidConfig { detail },
        CredentialUnavailable { detail },
        PortInUse { detail },
        BindFailed { detail },
        ServerFailed { detail },
    },
}
