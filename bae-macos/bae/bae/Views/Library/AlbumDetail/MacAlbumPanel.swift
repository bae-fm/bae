import BaeKit
import SwiftUI

/// The expanded album-detail card; `AlbumDetailView` owns the state and
/// supplies every callback.
struct MacAlbumPanel: View {
    @CountsBody(MacAlbumPanel.self)
    private var countsBody

    /// The album page as its four reads returned it; the release picker
    /// names each release from here.
    let detail: AlbumDetail
    let onBrowseImages: () -> Void
    /// Show the release with this id, which the person picked in the release
    /// picker.
    let onSelectRelease: (String) -> Void
    let currentTrackId: String?
    /// The release of the track playing now, which the release picker marks.
    let currentReleaseId: String?
    let isPlaying: Bool
    let onClose: () -> Void
    /// Open the page of an artist the head names.
    let onOpenArtist: (BridgePersonLink) -> Void
    let onPlay: () -> Void
    /// Open the release's Details sheet.
    let onShowDetails: () -> Void
    let onShuffle: () -> Void
    let onPlayFromTrack: (String) -> Void
    let onTogglePlayPause: () -> Void
    let onAddNext: (String) -> Void
    let onAddToQueue: (String) -> Void
    let onAddNextAlbum: () -> Void
    let onAddAlbumToQueue: () -> Void
    /// Open the release editor: cover, fields, album and catalog search.
    let onEdit: () -> Void
    let onOpenStorage: () -> Void
    let onExportRelease: () -> Void
    let onSaveReleaseAs: () -> Void
    let onSetPrimaryRelease: () -> Void
    let onDeleteRelease: () -> Void
    let onDeleteAlbum: () -> Void
    let onExportTrack: (String) -> Void
    /// Rate the album with these stars, or clear its rating with none.
    let onRateAlbum: (BridgeStars?) -> Void
    /// Rate a track with these stars, or clear its rating with none.
    let onRateTrack: (String, BridgeStars?) -> Void
    /// Turn the person's heart on the album on or off, returning once the
    /// write does.
    let onSetAlbumHearted: (Bool) async -> Void
    /// Turn the person's heart on a track on or off, returning once the write
    /// does.
    let onSetTrackHearted: (String, Bool) async -> Void
    var playlists = TrackPlaylistChoices.none
    /// How the person picks several tracks in the list, or `nil` when the
    /// list does not allow picking.
    var picking: TrackPicking?
    /// Draw the help tag of Not on this device, which a shot cannot get from
    /// the system.
    var showsUnplayableHelp = false
    /// Whether the panel draws its own frame. When it does not, it reports
    /// its frame (`MacAlbumPanelFrameKey`) for its host to draw: the album
    /// grid's slot draws it at the slot's frame on every frame of the
    /// detail's opening and closing.
    var drawsFrame = true

    /// The heart the person chose for the album, until its write returns.
    @State
    private var pendingHeart = PendingHeart()

    /// The album cover's side.
    private static let coverSize: CGFloat = 340

    private var album: BridgeAlbum { detail.album }

    /// The release the page shows, as its detail read chose it.
    private var selectedRelease: ReleaseDetail { detail.shownRelease }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .top, spacing: ThemeSpace.page) {
                albumArt
                    .frame(width: Self.coverSize, height: Self.coverSize)
                    .clipShape(
                        RoundedRectangle(cornerRadius: ThemeRadius.cover)
                    )
                    // The board's cover shadow is 0 12px 20px.
                    .background {
                        ShadowedFace(
                            cornerRadius: ThemeRadius.cover,
                            blur: 20,
                            offset: 12
                        )
                    }
                    .contentShape(Rectangle())
                    .onTapGesture(perform: onBrowseImages)
                VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                    MacAlbumHeaderContainer { albumHeadDetail in
                        MacAlbumHeader(
                            title: album.title,
                            artists: album.artistLine,
                            year: album.year,
                            onOpenArtist: onOpenArtist,
                            detail: detail,
                            currentReleaseId: currentReleaseId,
                            albumHeadDetail: albumHeadDetail,
                            onSelectRelease: onSelectRelease,
                            onPlay: onPlay,
                            onShowDetails: onShowDetails,
                            rating: shownRating,
                            showsUnplayableHelp: showsUnplayableHelp
                        ) {
                            albumMenuItems
                        }
                    }
                    MacTrackColumns(
                        groups: detail.trackGroups,
                        isCompilation: album.isCompilation,
                        currentTrackId: currentTrackId,
                        isPlaying: isPlaying,
                        onPlayFromTrack: onPlayFromTrack,
                        onTogglePlayPause: onTogglePlayPause,
                        onAddNext: onAddNext,
                        onAddToQueue: onAddToQueue,
                        onExportTrack: onExportTrack,
                        onRateTrack: onRateTrack,
                        onSetTrackHearted: onSetTrackHearted,
                        playlists: playlists,
                        picking: picking
                    )
                    .padding(.top, ThemeSpace.edge)
                }
            }
        }
        .padding(ThemeSpace.page)
        .modifier(MacAlbumPanelFraming(drawsFrame: drawsFrame))
        .overlay(alignment: .topTrailing) {
            MacCloseButton(onClose: onClose)
                .padding(ThemeSpace.edge)
                // VoiceOver would read the button after the album title,
                // which stands level with it; the board reads Close first.
                // The priority orders the panel's elements, which the panel
                // contains.
                .accessibilitySortPriority(1)
        }
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    private var albumMenuItems: AlbumMenu {
        AlbumMenu(
            offersSetAsPrimary: detail.shownReleaseCanBecomePrimary,
            rating: shownRating,
            onRate: onRateAlbum,
            onSetHearted: { pendingHeart.choose($0, write: onSetAlbumHearted) },
            onShuffle: onShuffle,
            onAddNext: onAddNextAlbum,
            onAddToQueue: onAddAlbumToQueue,
            onEdit: onEdit,
            onOpenStorage: onOpenStorage,
            onExport: onExportRelease,
            onSaveAs: onSaveReleaseAs,
            onSetPrimaryRelease: onSetPrimaryRelease,
            onDeleteRelease: onDeleteRelease,
            onDeleteAlbum: onDeleteAlbum
        )
    }

    /// The album's rating, with the heart the person just chose in place of
    /// the one the read holds until the write returns.
    private var shownRating: BridgeAlbumRating {
        guard let choice = pendingHeart.choice,
            case .heart(_, let hearters) = detail.rating
        else { return detail.rating }
        return .heart(hearted: choice, hearters: hearters)
    }

    private var albumArt: some View {
        Artwork(
            imageRef: selectedRelease.cover,
            pointSize: Self.coverSize,
            cornerRadius: nil
        )
    }
}
/// The panel's frame as it looks in one environment: its fill, its border
/// and its corners.
struct MacAlbumPanelFrame: Equatable {
    let fill: CGColor
    let border: CGColor
    let borderWidth: CGFloat
    let cornerRadius: CGFloat

    init(in environment: EnvironmentValues) {
        fill =
            Theme.surfaceElevated.resolve(in: environment)
            .resolve(in: environment).cgColor
        border = Theme.hairline.resolve(in: environment).cgColor
        borderWidth = 1
        cornerRadius = ThemeRadius.panel
    }
}

/// The frame of a panel that does not draw its own.
struct MacAlbumPanelFrameKey: PreferenceKey {
    static let defaultValue: MacAlbumPanelFrame? = nil

    static func reduce(
        value: inout MacAlbumPanelFrame?,
        nextValue: () -> MacAlbumPanelFrame?
    ) {
        value = nextValue() ?? value
    }
}

/// Draws the panel's frame, or reports it to the host that draws it.
private struct MacAlbumPanelFraming: ViewModifier {
    let drawsFrame: Bool

    @Environment(\.self)
    private var environment

    func body(content: Content) -> some View {
        let frame = MacAlbumPanelFrame(in: environment)
        let shape = RoundedRectangle(cornerRadius: frame.cornerRadius)
        content
            .background {
                if drawsFrame {
                    shape.fill(Color(cgColor: frame.fill))
                }
            }
            .overlay {
                if drawsFrame {
                    shape.strokeBorder(
                        Color(cgColor: frame.border),
                        lineWidth: frame.borderWidth
                    )
                }
            }
            .preference(
                key: MacAlbumPanelFrameKey.self,
                value: drawsFrame ? nil : frame
            )
    }
}

/// The board's panel shadow: 0 18px 28px.
enum ThemeShadow {
    static let panelBlur: CGFloat = 28
    static let panelOffset: CGFloat = 18
}
