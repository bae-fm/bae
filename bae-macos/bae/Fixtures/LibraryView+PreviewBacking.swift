import BaeKit
import SwiftUI

@testable import bae

// This file gives the composer detail's test a canned `Library` and a
// `LibraryBrowseSession` that reads it, so the test drives the production
// `LibraryView` body. The file also holds the playlists read of a library
// with no playlists, which the shots' backings share.

/// A shot's or test's library: its reads, the reads of a release's files,
/// the person page's reads and writes, and the browse session over the
/// library.
struct LibraryBacking {
    let library: Library
    var storageReads = StorageReads()
    var albumDetailsReads = AlbumDetailsReads()
    var personEditorReads = PersonEditorReads()
    var personWrites = PersonWrites()
    var personSources = PersonSources()
    let session: LibraryBrowseSession
}

extension View {
    /// Install `backing`'s library, file reads and browse session.
    func libraryEnvironment(_ backing: LibraryBacking) -> some View {
        environment(backing.library)
            .environment(backing.storageReads)
            .environment(backing.albumDetailsReads)
            .environment(backing.personEditorReads)
            .environment(backing.personWrites)
            .environment(backing.personSources)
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

    /// A canned composer library, with a master list and `workDetail` open
    /// in the detail pane, and a `LibraryBrowseSession` that reads it, so the
    /// work track menu's shot renders the master list and detail pane
    /// through the production `LibraryView` body. The composers have no
    /// pictures, so their rows show the placeholder treatment.
    @MainActor
    static func previewComposerBacking(
        uiStore: UiStore,
        workDetail: BridgeWorkDetail
    ) -> LibraryBacking {
        let composers = previewComposers()
        let library = Library(
            composerList: { _ in
                .fixed(composers, answers: UnansweredCount())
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
        session.selectWork(workDetail.work.workId)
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
}
