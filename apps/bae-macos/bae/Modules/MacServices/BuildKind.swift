/// Whether the app was built from a release target or a dev target. A release
/// build updates itself and rejects `--dev-reset`. The bridge's `dev-reset`
/// feature enables the Swift condition `BAE_DEV_RESET` in a dev build.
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
