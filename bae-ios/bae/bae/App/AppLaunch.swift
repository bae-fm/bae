import BaeKit

/// What launch brought up: the process-lifetime host and what launch found
/// wrong that no library changes, or why bae could not start.
enum AppLaunch {
    case ready(BridgeHost, LaunchProblems)
    /// Building bae's directory or the host failed; none when core says the
    /// failure has nothing to show.
    case failed(DisplayError?)
}
