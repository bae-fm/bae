import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The library screen: the view the person picked under its large title, the
/// bar's Activity button, More and the person's picture, and the mini player.
/// Search shows the view until the person types, then Search's results.
public struct IosLibraryScreenContainer: View {
    @CountsBody(IosLibraryScreenContainer.self)
    private var countsBody

    @Bindable
    var browse: LibraryBrowse

    public init(
        browse: LibraryBrowse
    ) {
        _browse = Bindable(wrappedValue: browse)
    }

    public var body: some View {
        IosLibraryScreen(
            browse.view.title,
            search: browse.search,
            staysAtTop: browse.view == .albums
        ) {
            IosActivityButtonContainer()
            IosMoreMenu {
                IosLibraryMoreMenu(browse: browse)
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
        } content: { [browse] in
            if browse.search.isOpen, !browse.search.text.isEmpty {
                IosSearchResults(text: browse.search.text)
            }
            else {
                switch browse.view {
                case .albums:
                    IosLibraryAlbums(
                        criteria: [browse.albumSort],
                        groupByArtist: browse.groupByArtist
                    )
                case .artists:
                    IosLibraryArtists(criteria: [browse.artistSort])
                case .composers:
                    IosLibraryComposers(criteria: [browse.composerSort])
                }
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
        .iosTrackMenuPresentation()
        .countsLayout(countsBody)
    }
}

/// The library screen's More menu: the view's sort fields, Descending and
/// Group by artist on Albums in one group, then Shuffle library, Libraries
/// and Settings.
private struct IosLibraryMoreMenu: View {
    @CountsBody(IosLibraryMoreMenu.self)
    private var countsBody

    @Bindable
    var browse: LibraryBrowse

    @Environment(Playback.self)
    private var playback
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        sortFields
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

    /// A toggle for each field rather than an inline picker, which the menu
    /// draws as a group of its own, with a divider before Descending.
    @ViewBuilder
    private var sortFields: some View {
        switch browse.view {
        case .albums:
            sortField("Title", .title, in: $browse.albumSort.field)
            sortField("Artist", .artist, in: $browse.albumSort.field)
            sortField("Year", .year, in: $browse.albumSort.field)
            sortField("Date added", .dateAdded, in: $browse.albumSort.field)
        case .artists:
            sortField("Name", .name, in: $browse.artistSort.field)
            sortField("Albums", .albumCount, in: $browse.artistSort.field)
        case .composers:
            sortField("Name", .name, in: $browse.composerSort.field)
            sortField("Works", .workCount, in: $browse.composerSort.field)
            sortField("Releases", .linkedReleaseCount, in: $browse.composerSort.field)
        }
    }

    /// `field`'s row, checked while `selection` holds it. A tap picks it.
    private func sortField<Field: Equatable>(
        _ title: LocalizedStringKey,
        _ field: Field,
        in selection: Binding<Field>
    ) -> some View {
        Toggle(
            title,
            isOn: Binding(
                get: { selection.wrappedValue == field },
                set: { _ in selection.wrappedValue = field }
            )
        )
    }
}

/// The person's picture at the end of the library screen's bar, or their
/// initials while they have none, which opens the person's menu: Add
/// device, then Invite someone for an admin, then Playlists and History,
/// then Settings after a divider.
/// Nothing until the library reads who they are.
private struct PersonPictureContainer: View {
    @CountsBody(PersonPictureContainer.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var membership
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        Group {
            if let profile = membership.selfProfile {
                IosPersonMenuButton(profile: profile) {
                    Button("Add device") {
                        open(.devices(adding: true))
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
        .countsLayout(countsBody)
    }
}
