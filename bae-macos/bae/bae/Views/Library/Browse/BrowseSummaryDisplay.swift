import BaeKit

/// The fields the composer and artist master lists render for a summary: an
/// image and a name.
public protocol BrowseSummaryDisplay {
    var image: BridgeImageRef? { get }
    var name: String { get }
}

extension BridgeComposerSummary: BrowseSummaryDisplay {}

extension BridgeArtistSummary: BrowseSummaryDisplay {}
