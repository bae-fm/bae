import BaeKit
import SwiftUI

/// The library screen: the view the person picked under its large title, the
/// bar's Activity button, More and the person's picture, and the mini player.
/// Search shows the view until the person types, then Search's results.
struct IosLibraryScreenContainer: View {
    @Bindable
    var browse: LibraryBrowse

    /// Add device, which the person's menu opens over the library screen.
    @State
    private var addDevice = AddDevicePairing()

    var body: some View {
        IosLibraryScreen(
            browse.view.title,
            searching: $browse.searching,
            searchText: $browse.searchText
        ) {
            IosActivityButtonContainer()
            IosMoreMenu {
                LibraryMoreMenu(browse: browse)
            }
            PersonPictureContainer(addDevice: addDevice)
        } viewMenu: {
            Picker(selection: $browse.view) {
                ForEach(LibraryView.allCases, id: \.self) { view in
                    view.title.tag(view)
                }
            } label: {
                EmptyView()
            }
            .pickerStyle(.inline)
        } content: {
            if browse.searching, !browse.searchText.isEmpty {
                SearchResultsContainer(text: browse.searchText)
            }
            else {
                switch browse.view {
                case .albums:
                    AlbumGridContainer(
                        criteria: [browse.albumSort],
                        groupByArtist: browse.groupByArtist
                    )
                case .artists:
                    ArtistListContainer(criteria: [browse.artistSort])
                case .composers:
                    ComposerListContainer(criteria: [browse.composerSort])
                }
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        .addDeviceSheet(addDevice)
    }
}

/// The library screen's More menu: the view's sort fields under Sort by,
/// Descending, Group by artist on Albums, Shuffle library, Libraries and
/// Settings.
private struct LibraryMoreMenu: View {
    @Bindable
    var browse: LibraryBrowse

    @Environment(Playback.self)
    private var playback
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        Section("Sort by") {
            sortFields
        }
        switch browse.view {
        case .albums:
            Toggle("Descending", isOn: $browse.albumSort.direction.isDescending)
            Toggle("Group by artist", isOn: $browse.groupByArtist)
        case .artists:
            Toggle("Descending", isOn: $browse.artistSort.direction.isDescending)
        case .composers:
            Toggle("Descending", isOn: $browse.composerSort.direction.isDescending)
        }
        Divider()
        Button {
            playback.playLibraryShuffled()
        } label: {
            Label("Shuffle library", systemImage: "shuffle")
        }
        Button("Libraries") {
            open(.libraries)
        }
        Button("Settings") {
            open(.settings)
        }
    }

    @ViewBuilder
    private var sortFields: some View {
        switch browse.view {
        case .albums:
            Picker(selection: $browse.albumSort.field) {
                Text("Title").tag(BridgeSortField.title)
                Text("Artist").tag(BridgeSortField.artist)
                Text("Year").tag(BridgeSortField.year)
                Text("Date added").tag(BridgeSortField.dateAdded)
            } label: {
                EmptyView()
            }
            .pickerStyle(.inline)
        case .artists:
            Picker(selection: $browse.artistSort.field) {
                Text("Name").tag(BridgeArtistSortField.name)
                Text("Albums").tag(BridgeArtistSortField.albumCount)
            } label: {
                EmptyView()
            }
            .pickerStyle(.inline)
        case .composers:
            Picker(selection: $browse.composerSort.field) {
                Text("Name").tag(BridgeComposerSortField.name)
                Text("Works").tag(BridgeComposerSortField.workCount)
                Text("Releases").tag(BridgeComposerSortField.linkedReleaseCount)
            } label: {
                EmptyView()
            }
            .pickerStyle(.inline)
        }
    }
}

/// The person's picture at the end of the library screen's bar, or their
/// initials while they have none, which opens the person's menu: Add
/// device, then Invite someone for an admin, then Playlists and History,
/// then Settings after a divider.
/// Nothing until the library reads who they are.
private struct PersonPictureContainer: View {
    let addDevice: AddDevicePairing

    @Environment(MembershipStore.self)
    private var membership
    @Environment(Sync.self)
    private var sync
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        if let profile = membership.selfProfile {
            IosPersonMenuButton(profile: profile) {
                Button("Add device") {
                    addDevice.open(sync: sync, store: membership)
                }
                if membership.selfIsAdmin {
                    Button("Invite someone") {
                        open(.people(inviting: true))
                    }
                }
                Divider()
                Button("Playlists") {
                    open(.playlists)
                }
                Button("History") {
                    open(.history)
                }
                Divider()
                Button("Settings") {
                    open(.settings)
                }
            }
        }
    }
}
