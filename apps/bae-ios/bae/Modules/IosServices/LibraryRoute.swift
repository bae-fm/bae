import BaeKit
import SwiftUI

/// A screen the library pushes over its views.
public enum LibraryRoute: Hashable {
    case album(id: String)
    /// An album's page with the release a track is on shown and the page
    /// scrolled to the track.
    case albumTrack(albumId: String, releaseId: String, trackId: String)
    case artist(id: String)
    case composer(id: String)
    /// One section of a person's page, whole.
    case personSection(personId: String, kind: BridgePersonSectionKind)
    case work(id: String)
    /// The page of an album the library lacks, named by the id its catalogs'
    /// lists give it.
    case lackedAlbum(itemId: String)
    /// The page of a work the library lacks, named by its MusicBrainz id.
    case lackedWork(workKey: String)
    case libraries
    case history
    case playlists
    case playlist(id: String)
    case sync
    case settings
    case settingsPage(SettingsPage)
    case pinning
    /// People and devices, with the Invite a person sheet open over it when
    /// `inviting`.
    case people(inviting: Bool)
    case person(id: String)
    /// Your devices, with the Add a device sheet open over it when `adding`.
    case devices(adding: Bool)
    case listeningHistory
}

extension LibraryRoute {
    /// The words of the back button on a screen pushed over this one: the
    /// screen's own title, for a screen that has one.
    public var backTitle: Text? {
        switch self {
        case .libraries: Text("Libraries")
        case .history: Text("History")
        case .playlists: Text("Playlists")
        case .sync: Text("Sync")
        case .settings: Text("Settings")
        case .settingsPage(let page): page.title
        case .pinning: Text("Pinning")
        case .album, .albumTrack, .artist, .composer, .personSection, .work, .lackedAlbum,
            .lackedWork, .playlist:
            nil
        // These screens' titles are too long for the back button, which says
        // Back, as the boards draw it.
        case .people, .person, .devices, .listeningHistory: nil
        }
    }

    /// Whether this is a page of the album `id`.
    public func isPage(ofAlbum id: String) -> Bool {
        switch self {
        case .album(let albumId), .albumTrack(let albumId, _, _): albumId == id
        default: false
        }
    }

    /// Whether this is a screen of People and devices, which read the
    /// library's people while any of them is open.
    public var isPeopleScreen: Bool {
        switch self {
        case .people, .person, .devices, .listeningHistory: true
        default: false
        }
    }
}

/// What pushes a screen over the library's views. Each `OpenLibraryRoute`
/// of one place acts alike, through state that stays while the place shows,
/// so two of them are equal and SwiftUI draws again no view that reads one
/// when the place draws and makes another.
public struct OpenLibraryRoute: Equatable {
    private let push: ([LibraryRoute]) -> Void

    public init(_ push: @escaping ([LibraryRoute]) -> Void) {
        self.push = push
    }

    public func callAsFunction(_ route: LibraryRoute) {
        push([route])
    }

    /// Push `routes` in one write, so each screen's back button names the one
    /// before it. Separate calls in one event do not add up.
    public func callAsFunction(_ routes: [LibraryRoute]) {
        push(routes)
    }

    public static func == (_: Self, _: Self) -> Bool { true }
}

/// What closes the page of what a delete removed, with the screens opened over
/// it, and nothing when the person already left the page. Two are equal for the
/// reason two `OpenLibraryRoute`s are.
public struct CloseDeletedPage: Equatable {
    private let close: ((LibraryRoute) -> Bool) -> Void

    public init(_ close: @escaping ((LibraryRoute) -> Bool) -> Void) {
        self.close = close
    }

    /// Close the first screen that `isDeletedPage` accepts, and those over it.
    public func callAsFunction(where isDeletedPage: (LibraryRoute) -> Bool) {
        close(isDeletedPage)
    }

    public static func == (_: Self, _: Self) -> Bool { true }
}

extension EnvironmentValues {
    /// Push a screen over the library's views.
    @Entry
    public var openLibraryRoute = OpenLibraryRoute { _ in
        preconditionFailure("a library's screens run inside its navigation")
    }

    /// Close the page of what a delete removed.
    @Entry
    public var closeDeletedPage = CloseDeletedPage { _ in
        preconditionFailure("a library's screens run inside its navigation")
    }
}
