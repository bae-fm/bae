import Foundation

/// The log the app writes for the run, for a failure to say what the app did.
@MainActor
enum LaunchLog {
    /// What `part` reads of the log, or why the test host could not read it.
    static func read(_ part: (String) -> String) -> String {
        guard let path = RunningApp.host.launchLogPath else {
            return "The test host has no log path."
        }
        RunningApp.host.flushLaunchLog()
        do {
            return part(try String(contentsOfFile: path, encoding: .utf8))
        }
        catch {
            return "The test host could not read its log at \(path). \(error)"
        }
    }
}
