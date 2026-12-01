import BaeKit
import SwiftUI

@testable import bae

// This file gives the composer detail's test a canned `Library` and a
// `LibraryBrowseSession` that reads it, so the test drives the production
// `LibraryView` body. The file also holds the playlists read of a library
// with no playlists, which the shots' backings share.

/// A shot's or test's library: its reads, the reads of a release's files,
/// and the browse session over the library.
struct LibraryBacking {
    let library: Library
    var storageReads = StorageReads()
    var albumDetailsReads = AlbumDetailsReads()
    let session: LibraryBrowseSession
}

extension View {
    /// Install `backing`'s library, file reads and browse session.
    func libraryEnvironment(_ backing: LibraryBacking) -> some View {
        environment(backing.library)
            .environment(backing.storageReads)
            .environment(backing.albumDetailsReads)
            .environment(backing.session)
    }
}
extension LibraryView {
    /// The playlists read of a library with none: the library window reads
    /// them whenever it opens, as the app's does.
    static let noPlaylists:
        @Sendable () -> PulledValues<BridgePlaylistListing> = {
            .fixed(
                BridgePlaylistListing(
                    listed: [],
                    addTargets: [],
                    total: 0,
                    addTargetCount: 0,
                    canCreate: true
                )
            )
        }

    /// A canned composer library, with a master list and one composer's
    /// detail (works, releases, recordings), and a `LibraryBrowseSession`
    /// that reads it, so the composer detail's test renders the master list
    /// and detail pane through the production `LibraryView` body. Images are absent, so
    /// every slot shows the placeholder treatment.
    @MainActor
    static func previewComposerBacking(
        uiStore: UiStore
    ) -> LibraryBacking {
        let composers = previewComposers()
        let works: [BridgeWorkSummary] = (0..<4)
            .map { (index: Int) -> BridgeWorkSummary in
                BridgeWorkSummary(
                    workId: "work-\(index)",
                    title: "Work Title \(index + 1)",
                    composerNames: "Composer Name 1",
                    linkedReleaseCount: Int64(1 + index),
                    representativeCover: nil,
                )
            }
        let composerDetail = BridgeComposerDetail(
            composer: composers[0],
            defaultWorkId: "work-0"
        )
        let rows = works.enumerated()
            .map { index, work in
                BridgeComposerDetailRow(
                    id: Int64(index),
                    heading: index == 0 ? .works : nil,
                    item: .work(work: work, part: false)
                )
            }
        let workDetail = previewWorkDetail(work: works[0])
        let library = Library(
            composerList: { _ in
                .fixed(composers, answers: UnansweredCount())
            },
            composerDetail: {
                .fixed(answers: UnansweredCount()) { _ in composerDetail }
            },
            composerPageList: { _ in
                .fixed(rows, answers: UnansweredCount())
            },
            workDetail: {
                .fixed(answers: UnansweredCount()) { _ in workDetail }
            },
            playlists: noPlaylists
        )
        let session = LibraryBrowseSession(
            library: library,
            uiStore: uiStore
        )
        session.selectComposer("composer-0")
        return LibraryBacking(library: library, session: session)
    }

    private static func previewComposers() -> [BridgeComposerSummary] {
        (0..<14)
            .map { (index: Int) -> BridgeComposerSummary in
                BridgeComposerSummary(
                    artistId: "composer-\(index)",
                    name: "Composer Name \(index + 1)",
                    countLine: BridgeCountLabel(
                        key: "core.library.work_count",
                        count: UInt64(2 + index % 6)
                    ),
                    linkedReleaseCount: Int64(3 + index % 4),
                    image: nil,
                )
            }
    }

    private static func previewWorkDetail(
        work: BridgeWorkSummary
    ) -> BridgeWorkDetail {
        BridgeWorkDetail(
            work: work,
            childWorks: [],
            releases: (0..<3)
                .map { (index: Int) -> BridgeWorkReleaseSummary in
                    BridgeWorkReleaseSummary(
                        releaseId: "release-\(index)",
                        albumId: "album-\(index)",
                        albumTitle: "Album Title \(index + 1)",
                        name: .named(name: "Album Title \(index + 1)"),
                        media: bridgeMediaTerms(
                            media: PreviewData.media(.vinyl, 2)
                        ),
                        cover: nil,
                    )
                },
            tracks: (0..<4)
                .map { (index: Int) -> BridgeListedTrack in
                    BridgeListedTrack(
                        trackId: "track-\(index)",
                        display: BridgeTrackDisplay(
                            title: "Track Title \(index + 1)",
                            artistLine: .named("Mara Quill"),
                            albumId: "album-0",
                            releaseId: "release-0",
                            albumTitle: "Album Title 1",
                            coverImage: nil
                        ),
                        durationClock: BridgeDurationClock.length(ms: 180_000),
                        rating: .hidden
                    )
                },
            childWorkCount: 0,
            releaseCount: 3,
            trackCount: 4,
        )
    }
}
