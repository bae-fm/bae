import Foundation

/// Fat per-release projection for the album detail view. Composes a
/// [`ReleaseSummary`] (the slim fields) with the per-release data only the
/// detail view needs, all built from the one `BridgeRelease` a detail read
/// returned.
public struct ReleaseDetail: Identifiable, Sendable {
    public let summary: ReleaseSummary
    /// What a list of the album's releases calls this one, in the current
    /// locale.
    public var displayName: String
    /// What is printed on the release: its year when it differs from the
    /// album's, each label with its catalog numbers, then its country, as core
    /// words them: "Harbor Records HR-1042 · US". Empty when the release states none of
    /// it.
    public var editionLine: String
    /// What the person has: the media and details, then the play time, as in
    /// "2×LP · Remastered · 52 min". Empty when the release states none of
    /// it.
    public var copyLine: String
    /// Why this device can't play the release, in the current locale, or nil
    /// when it can: the device its audio is on ("On Ana's Mac"), or its
    /// originals missing here.
    public var unplayableLine: String?
    /// Where the release stands in this device's download queue, and what
    /// holds the queue back; nil when core offers no download control.
    public var downloadStatus: BridgeReleaseDownloadStatus?
    /// Where the release stands in moving to This Mac, in the same queue; nil
    /// when it is not moving to This Mac.
    public var moveToThisDevice: BridgeMoveToThisDeviceStatus?

    public var id: String {
        summary.id
    }

    /// Storage transitions the user can take right now, pre-computed by core
    /// from the release's state and whether the library syncs. Carried on the
    /// wrapped `summary`; the "Manage storage…" sheet renders one button per action
    /// and never derives availability.
    public var storageActions: [BridgeReleaseStorageAction] {
        summary.storageActions
    }

    public init(bridge: BridgeRelease) {
        summary = ReleaseSummary(from: bridge)
        displayName = bridge.name.text
        editionLine = PressingText.line(bridge.editionTerms)
        copyLine = PressingText.copyLine(
            media: bridge.mediaTerms,
            details: bridge.pressingDetails,
            length: bridge.totalDuration
        )
        downloadStatus = bridge.downloadStatus
        moveToThisDevice = bridge.moveToThisDevice
        unplayableLine =
            bridgeReleasePlayabilityLine(
                playability: bridge.playability
            )?
            .localizedLine
    }
}
