//! The one place bae takes a builder from a coven installation.

/// A builder over `installation` that reads `clock` and writes ids from
/// `ids`: the pair one process makes once, where the app's composition makes
/// it, so every library the process builds, opens or restores stamps and
/// names its rows the same way. Taking a builder any other way would leave
/// coven's own random ids in a library the app writes; clippy
/// refuses every `Coven::builder` call in bae outside this function.
#[expect(
    clippy::disallowed_methods,
    reason = "coven builder: this is the one place bae takes a builder, with the clock and the ids together"
)]
pub fn store_builder(
    installation: &coven::Coven,
    clock: coven::ClockRef,
    ids: coven::IdSourceRef,
) -> coven::CovenBuilder {
    let builder = installation.builder().clock(clock).id_source(ids);
    // Apple's default for an app's files, stated so that they stay readable
    // and writable while the phone is locked, whatever the default becomes.
    // A simulator asks for none. It is never locked, so a class does nothing
    // there, and its files are on a volume of the Mac's: coven refuses a store
    // that asks for a class on a volume that keeps none.
    #[cfg(all(target_os = "ios", not(target_abi = "sim")))]
    let builder =
        builder.file_protection(coven::FileProtection::CompleteUntilFirstUserAuthentication);
    builder
}
