import BaeKit
import BaeKitServices
import BaeKitStore
import ScratchDefaults
import SwiftUI

@testable import LibraryKit
@testable import LibraryScreen
@testable import MacServices

// This file gives the composer detail's test a canned `Library` and a
// `LibraryBrowseSession` that reads it, so the test drives the production
// `LibraryView` body. The file also holds the playlists read of a library
// with no playlists, which the shots' backings share.

/// A shot's or test's library: its reads, the reads of a release's files,
/// the person page's reads and writes, and the browse session over the
/// library.
public struct LibraryBacking {
    public let library: Library
    var storageReads = StorageReads()
    public var albumDetailsReads = AlbumDetailsReads()
    var personEditorReads = PersonEditorReads()
    var personWrites = PersonWrites()
    var personSources = PersonSources()
    public let session: LibraryBrowseSession

    /// A projection store over `library`, whose bugs go to core's reporter.
    @MainActor
    public func projectionStore() -> LibraryProjectionStore {
        LibraryProjectionStore(
            library: library,
            bugReporter: BugReports(CoreBugReporter())
        )
    }
}

extension View {
    /// Install `backing`'s library, file reads and browse session.
    public func libraryEnvironment(_ backing: LibraryBacking) -> some View {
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
    public static let noPlaylists:
        @Sendable () -> PulledValues<[BridgePlaylistListRow]> = {
            .fixed([])
        }

    /// The Add to playlist targets of a library with no playlists.
    public static let noPlaylistAddTargets:
        @Sendable () -> PulledValues<[BridgePlaylistCard]> = {
            .fixed([])
        }

    /// The read of whether the person can make a playlist, for a person with
    /// a profile.
    public static let canCreatePlaylist: @Sendable () -> PulledValues<Bool> = {
        .fixed(true)
    }

    /// A canned library whose Library shows `workPage`'s page in place of
    /// what it showed, and a `LibraryBrowseSession` that reads it, so the
    /// work page's shots render through the production `LibraryView` body.
    @MainActor
    public static func previewWorkBacking(
        uiStore: UiStore,
        workPage: WorkPageValue
    ) -> LibraryBacking {
        let library = Library(
            workPageReads: WorkPageReads(
                head: {
                    .fixed(answers: UnansweredCount()) { _ in workPage.work }
                },
                parts: {
                    .fixed(answers: UnansweredCount()) { _ in workPage.parts }
                },
                releases: {
                    .fixed(answers: UnansweredCount()) { _ in
                        workPage.releases
                    }
                },
                tracks: {
                    .fixed(answers: UnansweredCount()) { _ in workPage.tracks }
                },
                sections: {
                    .fixed(answers: UnansweredCount()) { _ in
                        workPage.sections
                    }
                }
            ),
            playlistReads: PlaylistReads(
                playlists: noPlaylists,
                playlistAddTargets: noPlaylistAddTargets,
                playlistsEmpty: { _ in .fixed(true) },
                canCreatePlaylist: canCreatePlaylist
            )
        )
        let session = LibraryBrowseSession(
            library: library,
            uiStore: uiStore,
            defaults: ScratchDefaults()
        )
        uiStore.openWork(workPage.work.workId)
        return LibraryBacking(library: library, session: session)
    }
}
