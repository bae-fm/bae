import BaeKit
import os.log

private let logger = Logger.bae("AppLaunch")

/// What launch brought up: the process-lifetime host, or the step that failed
/// and its error.
enum AppLaunch {
    /// A launch step that can fail.
    enum Step {
        /// Building bae's directory or the host.
        case startup
        /// Opening the library the launch chose.
        case opening

        /// The step as the log names it.
        var name: String {
            switch self {
            case .startup: "startup"
            case .opening: "opening the library"
            }
        }

        /// The launch screen's headline for the step that failed, in the
        /// person's language.
        var title: String {
            switch self {
            case .startup:
                localizedCoreString("ui.load_error.startup.title")
            case .opening:
                localizedCoreString("ui.load_error.library_open.title")
            }
        }
    }

    case ready(BridgeHost)
    case failed(Step, String)

    /// The launch that `error` stopped at `step`, which the log records.
    static func stopped(at step: Step, by error: any Error) -> AppLaunch {
        logger.error(
            "Launch stopped at \(step.name): \(String(describing: error))"
        )
        return .failed(step, String(describing: error))
    }
}
