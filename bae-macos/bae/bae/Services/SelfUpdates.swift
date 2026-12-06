import Sparkle

/// What bae asks of its updater at launch.
@MainActor
protocol LaunchUpdater {
    func startUpdater()
    func checkForUpdatesInBackground()
}

extension SPUStandardUpdaterController: LaunchUpdater {
    func checkForUpdatesInBackground() {
        updater.checkForUpdatesInBackground()
    }
}

/// Starts `updater` and has it check at once, only in a build whose Info.plist
/// sets `BaeSelfUpdates`: the notarized release, which the release workflow
/// marks. Every other build leaves its updater unstarted. Sparkle schedules and
/// runs no check from an unstarted updater, whatever `SUEnableAutomaticChecks`
/// says, and its `canCheckForUpdates` stays false.
@MainActor
func startSelfUpdates(
    of updater: some LaunchUpdater,
    infoDictionary: [String: Any]?
) {
    guard infoDictionary?["BaeSelfUpdates"] as? Bool == true else { return }
    updater.startUpdater()
    updater.checkForUpdatesInBackground()
}
