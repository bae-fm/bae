import SwiftUI

/// A screen the library pushes over its views.
enum LibraryRoute: Hashable {
    case album(id: String)
    case artist(id: String)
    case composer(id: String)
    case work(id: String)
    case libraries
    case history
    case playlists
    case playlist(id: String)
    case sync
    case settings
    case settingsPage(SettingsPage)
    case pinning
}

extension LibraryRoute {
    /// The words of the back button on a screen pushed over this one: the
    /// screen's own title, for a screen that has one.
    var backTitle: Text? {
        switch self {
        case .libraries: Text("Libraries")
        case .history: Text("History")
        case .playlists: Text("Playlists")
        case .sync: Text("Sync")
        case .settings: Text("Settings")
        case .settingsPage(let page): page.title
        case .pinning: Text("Pinning")
        case .album, .artist, .composer, .work, .playlist: nil
        }
    }
}

extension EnvironmentValues {
    /// Push a screen over the library's views.
    @Entry
    var openLibraryRoute: (LibraryRoute) -> Void = { _ in
        preconditionFailure("a library's screens run inside its navigation")
    }
}
