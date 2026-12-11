/// Whether this build is the notarized release that the release workflow
/// builds, or a dev build, which every other build is, Debug or Release. A dev
/// build accepts `--dev-reset` and never updates itself; the release does the
/// reverse. The build script gives a dev build the bridge's `dev-reset`
/// feature, and the Swift condition `BAE_DEV_RESET` follows it
/// (bae-bridge/build-macos.sh).
public enum BuildKind: Equatable, Sendable {
    case dev
    case release

    /// The build this process is.
    public static let current: BuildKind = {
        #if BAE_DEV_RESET
            .dev
        #else
            .release
        #endif
    }()
}
