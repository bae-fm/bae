import BaeKit
import SwiftUI

/// The open album's head: its title, then the artist and the year on one line,
/// then the release's lines in detail type when given, then the album page's
/// release picker and buttons unless the header has no actions, as the
/// Details sheet draws it.
struct MacAlbumHeader: View {
    let title: String
    let artist: String
    let year: Int32?
    /// What the release states, for its edition, copy and audio lines.
    var release: BridgeReleaseHead?
    /// The picker and buttons under the lines; `nil` for a header with no
    /// actions.
    private let actions: MacAlbumActions?

    /// A header with no actions.
    init(
        title: String,
        artist: String,
        year: Int32?,
        release: BridgeReleaseHead? = nil
    ) {
        self.title = title
        self.artist = artist
        self.year = year
        self.release = release
        self.actions = nil
    }

    /// A header with the album page's actions.
    init(
        title: String,
        artist: String,
        year: Int32?,
        release: BridgeReleaseHead? = nil,
        detail: AlbumDetail,
        currentReleaseId: String?,
        onSelectRelease: @escaping (String) -> Void,
        onPlay: @escaping () -> Void,
        onShowDetails: @escaping () -> Void,
        rating: BridgeAlbumRating,
        showsUnplayableHelp: Bool = false,
        @MacMenuBuilder menu: @escaping () -> [MacMenuEntry]
    ) {
        self.title = title
        self.artist = artist
        self.year = year
        self.release = release
        self.actions = MacAlbumActions(
            detail: detail,
            currentReleaseId: currentReleaseId,
            onSelectRelease: onSelectRelease,
            onPlay: onPlay,
            onShowDetails: onShowDetails,
            rating: rating,
            showsUnplayableHelp: showsUnplayableHelp,
            menu: menu
        )
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(verbatim: title)
                .themeText(.hero)
                .lineLimit(1)
            HStack(spacing: ThemeSpace.related) {
                Text(verbatim: artist)
                    .foregroundStyle(Theme.textSecondary)
                if let year {
                    Text(verbatim: FactList.glyph)
                        .foregroundStyle(Theme.textTertiary)
                    Text(PressingText.year(year))
                        .foregroundStyle(Theme.textTertiary)
                }
            }
            .themeText(.heading)
            .lineLimit(1)
            if let release {
                MacReleaseLines(release: release)
            }
            actions
        }
    }
}

/// The release's edition, copy and audio lines, each drawn only when the
/// release states one of its values.
private struct MacReleaseLines: View {
    let release: BridgeReleaseHead

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            if let edition = release.edition {
                Text(
                    verbatim: FactList.joined([
                        [edition.label?.text, edition.catalogNumber?.text]
                            .compactMap { $0 }.joined(separator: " "),
                        edition.country?.text,
                    ])
                )
            }
            if let copy = release.copy {
                Text(
                    verbatim: FactList.joined([
                        copy.medium?.text, copy.length?.text,
                    ])
                )
            }
            if let audio = release.audio {
                Text(verbatim: audio.text)
            }
        }
        .themeText(.detail)
        .foregroundStyle(Theme.textTertiary)
    }
}

/// The album page's release picker when the album has several releases, then
/// Play, Details and ⋯ with the person's rating after it: when only another
/// device holds the release's files, the words Not on this device stand where
/// Play stood, and their help tag names the device. Under Stars the
/// number and one star, under Heart a filled heart when the person hearted
/// the album, and under None nothing.
private struct MacAlbumActions: View {
    /// The album and its releases as its detail read returned them.
    let detail: AlbumDetail
    /// The release of the track playing now, which the release picker marks.
    let currentReleaseId: String?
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
        currentReleaseId: String?,
        onSelectRelease: @escaping (String) -> Void,
        onPlay: @escaping () -> Void,
        onShowDetails: @escaping () -> Void,
        rating: BridgeAlbumRating,
        showsUnplayableHelp: Bool = false,
        @MacMenuBuilder menu: @escaping () -> [MacMenuEntry]
    ) {
        self.detail = detail
        self.currentReleaseId = currentReleaseId
        self.onSelectRelease = onSelectRelease
        self.onPlay = onPlay
        self.onShowDetails = onShowDetails
        self.rating = rating
        self.showsUnplayableHelp = showsUnplayableHelp
        self.menu = menu
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            if detail.showsReleaseChoices {
                MacReleasePicker(
                    detail: detail,
                    currentReleaseId: currentReleaseId,
                    onSelect: onSelectRelease
                )
                // The room the header gives the picker, as the board's
                // wrapper does.
                .padding(.top, ThemeSpace.inline)
                .padding(.bottom, ThemeSpace.line)
            }
            HStack(spacing: ThemeSpace.related) {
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
