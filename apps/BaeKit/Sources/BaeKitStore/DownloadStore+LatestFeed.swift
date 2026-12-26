import BaeKit

extension DownloadStore {
    /// Start the streams for releases moving to This Mac and their current files.
    public nonisolated func feedMovesToThisDevice(
        from appHandle: AppHandle,
        bugReporter: BugReports
    ) -> [LatestFeed] {
        switch appHandle.transfers().feedMoveToThisDeviceTransfers() {
        case .streams(let releases, let files):
            return [
                moveToThisDeviceTransfers.fed(
                    bugReporter: bugReporter,
                    operation: "read the moves to this device"
                ) {
                    releases
                },
                moveFileShares.fed(
                    bugReporter: bugReporter,
                    operation: "read the move file shares"
                ) { files },
            ]
        }
    }
}
