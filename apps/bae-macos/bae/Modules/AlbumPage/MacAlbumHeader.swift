import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The open album's head: its title, then the artist and the year on one line,
/// then what stands under them: the album page's release picker and buttons,
/// or, in the Details sheet, the release's lines in detail type and no
/// buttons.
struct MacAlbumHeader: View {
    @CountsBody(MacAlbumHeader.self)
    private var countsBody

    /// What stands under the title, artist and year. The page has actions and,
    /// when Detail is More, the release's edition and copy lines; the Details
    /// sheet has release lines and no actions.
    private enum Under {
        case page(MacAlbumActions, lines: [String])
        case details(BridgeReleaseHead, pointerOver: String?)
        case notInLibrary
        case inLibrary(view: () -> Void)
    }

    let title: String
    /// The album's artists, each that has a page a link.
    let artists: BridgeCreditLine
    let year: Int32?
    /// Open the page of the artist the person chose.
    let onOpenArtist: (BridgePersonLink) -> Void
    private let under: Under

    /// The Details sheet's header, with the release's lines and no actions.
    init(
        title: String,
        artists: BridgeCreditLine,
        year: Int32?,
        release: BridgeReleaseHead,
        pointerOver: String? = nil,
        onOpenArtist: @escaping (BridgePersonLink) -> Void
    ) {
        self.title = title
        self.artists = artists
        self.year = year
        self.onOpenArtist = onOpenArtist
        self.under = .details(release, pointerOver: pointerOver)
    }

    /// The header of the page of an album the library lacked when it opened. Where the
    /// album page has Play, it says that the library lacks the album, or once
    /// `onViewInLibrary` can open it there, links to it.
    init(
        notInLibraryTitle title: String,
        artists: BridgeCreditLine,
        year: Int32?,
        onOpenArtist: @escaping (BridgePersonLink) -> Void,
        onViewInLibrary: (() -> Void)?
    ) {
        self.title = title
        self.artists = artists
        self.year = year
        self.onOpenArtist = onOpenArtist
        self.under = onViewInLibrary.map(Under.inLibrary) ?? .notInLibrary
    }

    /// A header with the album page's actions.
    init(
        title: String,
        artists: BridgeCreditLine,
        year: Int32?,
        onOpenArtist: @escaping (BridgePersonLink) -> Void,
        detail: AlbumDetail,
        albumHeadDetail: BridgeAlbumHeadDetail,
        onSelectRelease: @escaping (String) -> Void,
        onPlay: @escaping () -> Void,
        onShowDetails: @escaping () -> Void,
        rating: BridgeAlbumRating,
        showsUnplayableHelp: Bool = false,
        @MacMenuBuilder menu: @escaping () -> [MacMenuEntry]
    ) {
        self.title = title
        self.artists = artists
        self.year = year
        self.onOpenArtist = onOpenArtist
        self.under = .page(
            MacAlbumActions(
                detail: detail,
                onSelectRelease: onSelectRelease,
                onPlay: onPlay,
                onShowDetails: onShowDetails,
                rating: rating,
                showsUnplayableHelp: showsUnplayableHelp,
                menu: menu
            ),
            lines: Self.releaseLines(
                detail.shownRelease,
                at: albumHeadDetail
            )
        )
    }

    /// The lines the head shows under the artist and year at `level`: none at
    /// Less; at More the release's edition line, then its copy line, each only
    /// when the release has something to say for it.
    static func releaseLines(
        _ release: ReleaseDetail,
        at level: BridgeAlbumHeadDetail
    ) -> [String] {
        switch level {
        case .less: []
        case .more:
            [release.editionLine, release.copyLine].filter { !$0.isEmpty }
        }
    }

    private var pointerOver: String? {
        guard case .details(_, let pointerOver) = under else { return nil }
        return pointerOver
    }

    var body: some View {
        LeadingColumn(spacing: ThemeSpace.inline) {
            Text(verbatim: title)
                .themeText(.hero)
                .lineLimit(1)
            LeadingRow(spacing: ThemeSpace.group, fill: 0) {
                MacHeadArtists(
                    artists: artists,
                    pointerOver: pointerOver,
                    onOpen: onOpenArtist
                )
                if let year {
                    Text(verbatim: FactList.glyph)
                        .foregroundStyle(Theme.textTertiary)
                    Text(PressingText.year(year))
                        .foregroundStyle(Theme.textTertiary)
                }
            }
            .themeText(.heading)
            .lineLimit(1)
            switch under {
            case .page(let actions, let lines):
                MacHeadLines(lines: lines)
                actions
            case .details(let release, _):
                MacReleaseLines(release: release)
            case .notInLibrary:
                Text(
                    "Not in your library",
                    tableName: "Person",
                    bundle: .baeKit
                )
                .foregroundStyle(Theme.textSecondary)
                .modifier(WhereActionsStand())
            case .inLibrary(let view):
                MacLinkText(
                    text: String(localized: "View in library"),
                    tint: Theme.accent,
                    action: view
                )
                .modifier(WhereActionsStand())
            }
        }
        .countsLayout(countsBody)
    }
}

/// The line where the album page's actions stand, as its Not on this device does.
private struct WhereActionsStand: ViewModifier {
    func body(content: Content) -> some View {
        content
            .themeText(.body)
            .frame(minHeight: 28)
            .padding(.top, ThemeSpace.group)
    }
}

/// The album's artists as one line in heading type: each artist that has a
/// page a link in the accent, with the words between them in primary text.
private struct MacHeadArtists: View {
    @CountsBody(MacHeadArtists.self)
    private var countsBody

    let artists: BridgeCreditLine
    let pointerOver: String?
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        LinkedNamesText(
            line: artists,
            text: .heading,
            linkColor: Theme.accent,
            wordColor: Theme.textPrimary,
            pointerOver: pointerOver,
            onOpen: onOpen
        )
        .countsLayout(countsBody)
    }
}

/// The lines the page's head shows under the artist and year when Appearance's
/// Detail setting is More, in detail type as the Details sheet shows them.
private struct MacHeadLines: View {
    @CountsBody(MacHeadLines.self)
    private var countsBody

    let lines: [String]

    var body: some View {
        Group {
            if !lines.isEmpty {
                VStack(alignment: .leading, spacing: ThemeSpace.line) {
                    ForEach(lines, id: \.self) { line in
                        Text(verbatim: line)
                            .themeText(.detail)
                            .foregroundStyle(Theme.textTertiary)
                            .lineLimit(1)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }
}

/// The release's edition, copy and audio lines, each drawn only when the
/// release states one of its values.
private struct MacReleaseLines: View {
    @CountsBody(MacReleaseLines.self)
    private var countsBody

    let release: BridgeReleaseHead

    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            if let edition = release.edition {
                Text(verbatim: edition.text(reportingTo: bugReports))
            }
            if let copy = release.copy {
                Text(
                    verbatim: FactList.joined([
                        copy.medium?.text(reportingTo: bugReports),
                        copy.length?.text,
                    ])
                )
            }
            if let audio = release.audio {
                Text(verbatim: audio.text)
            }
        }
        .themeText(.detail)
        .foregroundStyle(Theme.textTertiary)
        .countsLayout(countsBody)
    }
}

/// The album page's release picker when the album has several releases, then
/// Play, Details and ⋯ with the person's rating after it: when only another
/// device holds the release's files, the words Not on this device stand where
/// Play stood, and their help tag names the device. Under Stars the
/// number and one star, under Heart a filled heart when the person hearted
/// the album, and under None nothing.
private struct MacAlbumActions: View {
    @CountsBody(MacAlbumActions.self)
    private var countsBody

    /// The album and its releases as its detail read returned them.
    let detail: AlbumDetail
    /// Show the release with this id, which the person picked in the release
    /// picker.
    let onSelectRelease: (String) -> Void
    let onPlay: () -> Void
    /// Open the release's Details sheet.
    let onShowDetails: () -> Void
    /// The album's rating under the library's rating system, which the
    /// heart the person just chose can replace.
    let rating: BridgeAlbumRating
    /// The items of the ⋯ menu.
    let menu: () -> [MacMenuEntry]
    /// Draw the help tag of Not on this device, which a shot cannot get from
    /// the system.
    let showsUnplayableHelp: Bool

    init(
        detail: AlbumDetail,
        onSelectRelease: @escaping (String) -> Void,
        onPlay: @escaping () -> Void,
        onShowDetails: @escaping () -> Void,
        rating: BridgeAlbumRating,
        showsUnplayableHelp: Bool = false,
        @MacMenuBuilder menu: @escaping () -> [MacMenuEntry]
    ) {
        self.detail = detail
        self.onSelectRelease = onSelectRelease
        self.onPlay = onPlay
        self.onShowDetails = onShowDetails
        self.rating = rating
        self.showsUnplayableHelp = showsUnplayableHelp
        self.menu = menu
    }

    var body: some View {
        LeadingColumn(spacing: ThemeSpace.inline) {
            if detail.showsReleaseChoices {
                MacReleasePicker(
                    detail: detail,
                    onSelect: onSelectRelease
                )
                // The room the header gives the picker, as the board's
                // wrapper does.
                .padding(.top, ThemeSpace.inline)
                .padding(.bottom, ThemeSpace.line)
            }
            LeadingRow(spacing: ThemeSpace.related) {
                playOrWhy
                MacButton("Details", action: onShowDetails)
                MacMoreMenu(
                    look: .boxed,
                    label: Text("Album options"),
                    items: menu
                )
                ratingMark
            }
            .padding(.top, ThemeSpace.group)
        }
        .countsLayout(countsBody)
    }

    /// The release the page shows, as its detail read chose it.
    private var selectedRelease: ReleaseDetail { detail.shownRelease }

    /// Play, or when this Mac can't play the release, the words Not on this
    /// device with a help tag that names the device its audio is on.
    @ViewBuilder
    private var playOrWhy: some View {
        if let unplayable = selectedRelease.unplayableLine {
            MacHelpTag(text: unplayable, showing: showsUnplayableHelp) {
                Text("Not on this device")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                    .frame(minHeight: 28)
            }
        }
        else {
            MacButton("Play", kind: .primary, action: onPlay)
        }
    }

    /// The person's own rating after the ⋯, read-only.
    @ViewBuilder
    private var ratingMark: some View {
        switch rating {
        case .stars(mine: let mine?, raters: _):
            Stars(rating: mine, size: 13)
                .padding(.leading, ThemeSpace.inline)
        case .heart(hearted: true, hearters: _):
            Heart(on: true, size: 13)
                .padding(.leading, ThemeSpace.inline)
        case .stars, .heart, .hidden:
            EmptyView()
        }
    }
}

/// Reads Appearance's Detail setting where the album head is drawn, so that
/// no view above the head redraws when the setting changes, and gives it to
/// `header`, which builds the `MacAlbumHeader`, as a plain value.
struct MacAlbumHeaderContainer<Header: View>: View {
    @CountsBody(MacAlbumHeaderContainer.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore

    @ViewBuilder
    let header: (BridgeAlbumHeadDetail) -> Header

    var body: some View {
        header(configStore.config.albumHeadDetail)
            .countsLayout(countsBody)
    }
}
