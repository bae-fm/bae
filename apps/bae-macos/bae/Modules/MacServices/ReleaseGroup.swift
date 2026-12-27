import BaeKit
import BaeKitServices
import Foundation

/// An album, as one or both sources describe it, with the pressings they
/// surfaced for it. Mirrors `BridgeReleaseGroup` — the grouping, the
/// cross-source merge and the pressing pairing all happen in the core; the UI
/// iterates the groups and their pressings and renders.
public struct ReleaseGroup: Equatable, Identifiable, Sendable {
    public let id: String
    /// The album's title as each of its records states it, each distinct
    /// title once.
    let titles: [String]
    /// The album's artist as each of its records states it, each distinct
    /// credit once, worded.
    let artists: [String]
    let coverArt: BridgeRemoteCover?
    /// Every source carrying this group, in the one order surfaces name
    /// sources in.
    public let sources: [BridgeReleaseGroupSource]
    /// The card's rows, album by album: one section with no heading, or one
    /// per album where core split a card holding two albums of one catalog.
    public let sections: [PressingSection]
    /// Whether the card offers a row; without one it shows only while the rows
    /// set aside do.
    public let offersRows: Bool

    /// Every title the album has, in one line.
    public var title: String {
        PressingText.alternatives(titles)
    }

    /// Every artist the album names, in one line; `nil` where none is named.
    public var artist: String? {
        artists.isEmpty ? nil : PressingText.alternatives(artists)
    }

    public var coverImageContent: ImageContent? {
        coverArt.map { .remote($0.image) }
    }

    public init(
        bridge: BridgeReleaseGroup,
        reportingTo bugReporter: BugReports
    ) {
        id = bridge.id
        titles = bridge.titles
        artists = bridge.artists.map(\.text)
        coverArt = bridge.coverArt
        sources = bridge.sources
        sections = bridge.sections.map {
            PressingSection(bridge: $0, reportingTo: bugReporter)
        }
        offersRows = bridge.offersRows
    }
}

/// One album's rows on a card. Mirrors `BridgePressingSection`.
public struct PressingSection: Equatable, Sendable {
    /// The album the rows are pressings of, where core split the card's rows
    /// by album.
    public let album: BridgeAlbumHeading?
    /// The rows offered: one per physical pressing, each carrying every
    /// source that lists it.
    public let pressings: [Pressing]
    /// The rows of this album a run's agreement set aside, shown behind the
    /// list's "more" disclosure.
    public let narrowedOut: [Pressing]
    /// Whether the album offers a row.
    public let offersRows: Bool
    /// The Discogs page that has the data of the offered rows from Discogs;
    /// `nil` where none has a record from Discogs.
    private let discogsPage: URL?
    /// The same page over the offered rows and the rows set aside.
    private let discogsPageWithNarrowedOut: URL?

    /// The page the section's Discogs data notice opens, or `nil` for no
    /// notice, while the section shows its offered rows and, with
    /// `showsNarrowedOut`, the rows set aside.
    public func discogsPage(showsNarrowedOut: Bool) -> URL? {
        showsNarrowedOut ? discogsPageWithNarrowedOut : discogsPage
    }

    init(
        bridge: BridgePressingSection,
        reportingTo bugReporter: BugReports
    ) {
        album = bridge.album
        pressings = bridge.pressings.compactMap {
            Pressing(bridge: $0, reportingTo: bugReporter)
        }
        narrowedOut = bridge.narrowedOut.compactMap {
            Pressing(bridge: $0, reportingTo: bugReporter)
        }
        offersRows = bridge.offersRows
        discogsPage = bridge.discogsPage
        discogsPageWithNarrowedOut = bridge.discogsPageWithNarrowedOut
    }
}
