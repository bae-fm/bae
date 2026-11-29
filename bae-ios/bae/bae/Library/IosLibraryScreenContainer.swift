import BaeKit
import SwiftUI

/// The library screen: the view the person picked under its large title, the
/// bar's Activity button, More and the person's picture, and the mini player.
struct IosLibraryScreenContainer: View {
    @Bindable
    var browse: LibraryBrowse

    var body: some View {
        IosLibraryScreen(browse.view.title) {
            IosActivityButtonContainer()
            IosMoreMenu {
                LibraryMoreMenu(browse: browse)
            }
            PersonPictureContainer()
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
            switch browse.view {
            case .albums:
                AlbumGridContainer(
                    criteria: browse.albumCriteria,
                    groupByArtist: browse.groupByArtist
                )
            case .artists:
                ArtistListContainer(criteria: browse.artistCriteria)
            case .composers:
                ComposerListContainer(criteria: browse.composerCriteria)
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
    }
}

/// The library screen's More menu: the view's sort fields under Sort by,
/// Descending, Group by artist on Albums, Shuffle library, and Libraries.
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
            Toggle("Descending", isOn: $browse.albumsDescending)
            Toggle("Group by artist", isOn: $browse.groupByArtist)
        case .artists:
            Toggle("Descending", isOn: $browse.artistsDescending)
        case .composers:
            Toggle("Descending", isOn: $browse.composersDescending)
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
    }

    @ViewBuilder
    private var sortFields: some View {
        switch browse.view {
        case .albums:
            Picker(selection: $browse.albumSort) {
                Text("Title").tag(BridgeSortField.title)
                Text("Artist").tag(BridgeSortField.artist)
                Text("Year").tag(BridgeSortField.year)
                Text("Date added").tag(BridgeSortField.dateAdded)
            } label: {
                EmptyView()
            }
            .pickerStyle(.inline)
        case .artists:
            Picker(selection: $browse.artistSort) {
                Text("Name").tag(BridgeArtistSortField.name)
                Text("Albums").tag(BridgeArtistSortField.albumCount)
            } label: {
                EmptyView()
            }
            .pickerStyle(.inline)
        case .composers:
            Picker(selection: $browse.composerSort) {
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
/// initials while they have none; nothing until the library reads who they
/// are.
private struct PersonPictureContainer: View {
    @Environment(MembershipStore.self)
    private var membership

    /// The picture's side, as the board draws it.
    private static var side: CGFloat { 32 }

    var body: some View {
        if let profile = membership.selfProfile {
            ZStack {
                Circle().fill(Theme.accentStrong)
                Text(verbatim: profile.initials)
                    .font(.system(size: Self.side * 0.4, weight: ThemeText.strong.weight))
                    .foregroundStyle(Theme.accent)
                if let version = profile.avatarVersion {
                    Artwork(.avatar(person: profile.id, version: version), round: true)
                }
            }
            .frame(width: Self.side, height: Self.side)
            .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(Text(verbatim: profile.name))
            .accessibilityAddTraits(.isImage)
        }
    }
}
