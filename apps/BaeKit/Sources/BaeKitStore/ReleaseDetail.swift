import BaeKit
import Foundation

/// The release the album page shows, in the words the Mac page draws, built
/// from the `BridgeRelease` its read returned.
public struct ReleaseDetail: Identifiable, Sendable {
    public let id: String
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
    /// when it can: the device its audio is on ("Only on Ana's Mac"), or its
    /// originals missing here.
    public var unplayableLine: String?
    /// The release's own cover, or nil when it has none.
    public let cover: BridgeImageRef?
    /// The Discogs page the release's data notice opens, or nil when the page
    /// shows no notice.
    public let discogsPage: URL?

    public init(
        bridge: BridgeRelease,
        reportingTo bugReporter: BugReports
    ) {
        id = bridge.id
        displayName = bridge.name.text(reportingTo: bugReporter)
        editionLine = PressingText.line(
            bridge.editionTerms,
            reportingTo: bugReporter
        )
        copyLine = PressingText.copyLine(
            media: bridge.mediaTerms,
            details: bridge.pressingDetails,
            length: bridge.totalDuration,
            reportingTo: bugReporter
        )
        cover = bridge.cover
        discogsPage = bridge.discogsPage
        unplayableLine =
            bridgeReleasePlayabilityLine(
                playability: bridge.playability
            )?
            .localizedLine
    }
}
