import BaeKit
import SwiftUI

/// An open library: its environment over the library screen and the
/// screens it pushes, with the session's alerts over all of them.
struct LibraryOpenScreen: View {
    let service: AppService

    @State
    private var path: [LibraryRoute] = []
    @State
    private var browse = LibraryBrowse()

    var body: some View {
        service.installEnvironment(
            NavigationStack(path: $path) {
                IosLibraryScreenContainer(browse: browse)
                    .navigationDestination(for: LibraryRoute.self) { route in
                        destination(route)
                    }
            }
            .environment(\.openLibraryRoute, { path.append($0) })
            .overlay {
                PlayFailureAlertContainer()
                SessionAlertContainer()
            }
        )
    }

    @ViewBuilder
    private func destination(_ route: LibraryRoute) -> some View {
        let back = backLabel(to: route)
        switch route {
        case .album(let id): AlbumPageContainer(albumId: id, back: back)
        case .artist(let id): ArtistPageContainer(artistId: id, back: back)
        case .composer(let id): ComposerPageContainer(composerId: id, back: back)
        case .work(let id): WorkPageContainer(workId: id, back: back)
        case .libraries: LibrariesScreenContainer(back: back)
        }
    }

    /// The back button's words on `route`'s screen: the view it goes back
    /// to when it is the first screen pushed over the library, else Back.
    private func backLabel(to route: LibraryRoute) -> Text {
        guard let index = path.firstIndex(of: route), index > 0 else {
            return browse.view.title
        }
        return Text("Back")
    }
}
