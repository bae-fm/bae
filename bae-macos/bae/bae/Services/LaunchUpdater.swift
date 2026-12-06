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

/// Starts `updater` and has it check at once, only in a release build. A dev
/// build leaves its updater unstarted. Sparkle schedules and runs no check from
/// an unstarted updater, whatever `SUEnableAutomaticChecks` says, and its
/// `canCheckForUpdates` stays false.
@MainActor
func startSelfUpdates(of updater: some LaunchUpdater, build: BuildKind) {
    guard build == .release else { return }
    updater.startUpdater()
    updater.checkForUpdatesInBackground()
}
