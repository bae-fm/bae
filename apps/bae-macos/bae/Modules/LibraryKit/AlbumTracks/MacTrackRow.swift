import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import Combine
import MacComponents
import SwiftUI

/// One row of a track list, as drawn: an album's tracks, a playlist's, the
/// queue's, History's, search's, a work's recordings and a composer's track
/// credits. The place sets what it shows: the album page leads with the
/// track's position and shows no cover, a playlist's or History's row hangs
/// its number or time left of the cover, and the other lists have no lead.
/// Every row has the hover fill, the slot for the track's rating after it,
/// and, where the list lets the person pick tracks, the picked fill.
/// `TrackRowView` and the lists own what moves them.
public struct MacTrackRow: View {
    @CountsBody(MacTrackRow.self)
    private var countsBody

    @Environment(\.trackSaves)
    private var trackSaves

    /// What leads the row.
    public enum Lead {
        /// The track's position, Play under the pointer (Pause on the
        /// current track while it plays), and the speaker on the current
        /// track, in a column `width` wide.
        case position(
            text: String,
            width: CGFloat,
            onPlay: () -> Void,
            onTogglePlayPause: () -> Void
        )
        /// A number or time hanging in the margin left of the list's edge,
        /// right-aligned in a column `width` wide; `text` is nil for a row
        /// with no value in it, which still keeps the column's width.
        case hanging(text: String?, width: CGFloat)
        /// A track's position alone, in a column `width` wide, on a track
        /// that nothing plays.
        case number(text: String, width: CGFloat)
        case none
    }

    /// Where the row is in the owner's drag of a row.
    public enum Lift: Sendable {
        case resting
        /// Left faint in its place.
        case lifted
        /// The copy under the pointer.
        case dragging
    }

    /// Where the row is drawn, which sets what else it shows.
    public enum Place {
        /// The album page, whose header shows the cover.
        case album
        /// A list other than the album page: a playlist, the queue,
        /// History, search, a work's recordings or a composer's track
        /// credits.
        case listed(Listed)
    }

    /// What a row of a list other than the album page shows besides the
    /// album page's.
    public struct Listed {
        /// The cover; nil draws the placeholder.
        var cover: BridgeImageRef?
        /// The person the row names before its length, with their picture.
        var who: BridgeMemberRef?
        var lift = Lift.resting
        /// Lines the cover up with a page's edge instead of the row's inset,
        /// the fill reaching past it, as a page's rows do.
        var bleed = false
        /// What the row's Remove from queue button does, which shows at the
        /// row's end under the pointer; nil draws no button.
        var onRemove: (() -> Void)?
        /// Whether what draws the row reads it as one control, which its
        /// pieces name.
        var isOneControl = false
    }

    let lead: Lead
    let title: String
    /// The line under the title: the credit line and the album joined by a
    /// comma in a list, or the artist on an album page that shows one; `nil`
    /// for none.
    let subtitle: String?
    let duration: String
    /// The track the row shows, whose saves its length's place follows; nil
    /// for a track of an album the library lacks.
    let trackId: String?
    let place: Place
    /// What playback does with the track, on the current track's row; `nil`
    /// on every other row, and on each row of a list that marks none.
    let current: BridgeCurrentTrackState?
    /// Whether the pointer is over the row.
    var hover = false
    /// Whether the row is among the tracks picked together: it sits on the
    /// soft accent, and VoiceOver reads its texts as selected.
    var picked = false
    /// Sends each flash the row has, each of which fills it with the accent
    /// and fades out; `nil` for a row that never flashes.
    var flashes: AnyPublisher<Void, Never>?
    /// The person's rating of the track under the library's rating system,
    /// in the slot after the row: stars, one heart for a hearted track, or
    /// no slot at all. The slot stays empty for a track with nothing to show
    /// so every row's duration lines up.
    let rating: BridgeTrackRating

    /// The leading slot's least width: the play button and the playing
    /// glyph that take the number's place.
    static let leadingSlotMinWidth: CGFloat = 22
    /// The cover's size.
    public static let coverSize: CGFloat = 40
    /// A row with a cover is as tall as the album page's two-line row.
    public static let listedHeight: CGFloat = 52
    /// The space between a row's columns.
    public static let gap = ThemeSpace.group
    /// A row's inset from its fill's edges.
    public static let inset = ThemeSpace.related
    /// How far a hanging lead reaches into the margin left of its list: its
    /// width and the gap after it.
    public static func hang(leadWidth: CGFloat) -> CGFloat {
        leadWidth + gap
    }

    private static let durationWidth: CGFloat = 32
    private static let removeWidth: CGFloat = 20

    public init(
        lead: Lead,
        title: String,
        subtitle: String?,
        duration: String,
        trackId: String?,
        place: Place,
        current: BridgeCurrentTrackState?,
        hover: Bool = false,
        picked: Bool = false,
        flashes: AnyPublisher<Void, Never>? = nil,
        rating: BridgeTrackRating
    ) {
        self.lead = lead
        self.title = title
        self.subtitle = subtitle
        self.duration = duration
        self.trackId = trackId
        self.place = place
        self.current = current
        self.hover = hover
        self.picked = picked
        self.flashes = flashes
        self.rating = rating
    }

    public var body: some View {
        Group {
            // VoiceOver reads a row's pieces in the board's order: number, title,
            // artists, length. Read loose, they sort by position, and the
            // title, which sits higher than the centred number, comes before
            // it. A sort priority orders only the elements of its container,
            // so priorities on the pieces inside one container per row order
            // the pieces and leave the order of rows alone.
            //
            // A row read as one control has no container of its own: with one
            // inside it, the control keeps the name it had as it was built.
            if let listed, listed.isOneControl {
                row
            }
            else if showsCover {
                row
                    .accessibilityElement(children: .contain)
            }
            else {
                ratedRow.accessibilityElement(children: .contain)
            }
        }
        .countsLayout(countsBody)
    }

    /// The album page's row, with the slot for the stars beside it, outside
    /// its fill.
    @ViewBuilder
    private var ratedRow: some View {
        if case .hidden = rating {
            row
        }
        else {
            HStack(spacing: ThemeSpace.compact) {
                row
                ratingSlot
            }
        }
    }

    private var row: some View {
        HStack(spacing: Self.gap) {
            leadView
            if showsCover {
                Artwork(
                    imageRef: listed?.cover,
                    pointSize: Self.coverSize,
                    cornerRadius: nil
                )
                .equatable()
                .frame(width: Self.coverSize, height: Self.coverSize)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
            }
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                Text(title)
                    .themeText(.rowTitle)
                    .foregroundStyle(
                        current == nil ? Theme.textPrimary : Theme.accent
                    )
                    .lineLimit(1)
                    .accessibilitySortPriority(3)
                if let subtitle {
                    Text(subtitle)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                        .lineLimit(1)
                        .accessibilitySortPriority(2)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if let who = listed?.who {
                MacPersonTag(person: who)
                    .accessibilityElement(children: .contain)
                    .accessibilitySortPriority(1.5)
            }
            Text(duration)
                .themeText(.detail)
                .monospacedDigit()
                .foregroundStyle(Theme.textSecondary)
                .frame(
                    minWidth: showsCover ? Self.durationWidth : nil,
                    alignment: .trailing
                )
                .modifier(
                    TrackSaveRing(
                        save: trackId.flatMap { trackSaves?.source(for: $0) }
                    )
                )
                .accessibilitySortPriority(1)
            if showsCover {
                ratingSlot
            }
            if let onRemove = listed?.onRemove {
                // Always in the row, so the pointer entering never changes
                // its layout.
                MacIconButton(
                    symbol: "xmark",
                    label: "Remove from queue",
                    iconSize: .small,
                    hitSize: Self.removeWidth,
                    role: .destructive,
                    action: onRemove
                )
                .opacity(hover ? 1 : 0)
                .allowsHitTesting(hover)
                .accessibilityHidden(!hover)
                .accessibilitySortPriority(-1)
            }
        }
        .padding(.leading, isHanging ? 0 : Self.inset)
        .padding(.trailing, Self.inset)
        .frame(
            height: showsCover ? Self.listedHeight : nil
        )
        .frame(maxHeight: showsCover ? nil : .infinity)
        .background {
            ZStack {
                // The raised row's shadow, 0 8px 24px on the board, under its
                // face while the owner drags it.
                ShadowedFace(
                    cornerRadius: ThemeRadius.control,
                    blur: 24,
                    offset: 8
                )
                .opacity(lift == .dragging ? 1 : 0)
                RoundedRectangle(cornerRadius: ThemeRadius.control)
                    .fill(fill)
                if let flashes {
                    FlashFill(
                        flashes: flashes,
                        cornerRadius: ThemeRadius.control
                    )
                }
            }
        }
        .opacity(lift == .dragging ? 0.75 : 1)
        // The row a move left in its place fades under a veil of the pane's
        // surface, the ground it lies on. Changing the row's opacity instead,
        // while the drag's gesture is live, makes SwiftUI lay the window out
        // on every run loop turn for seconds.
        // The veil's own opacity does the same, so the veil joins the row's
        // tree only while the row is lifted.
        .overlay {
            if lift == .lifted {
                Rectangle()
                    .fill(Theme.surface.opacity(0.55))
                    .allowsHitTesting(false)
            }
        }
        // The fill bleeds past the text column so the text stays aligned with
        // the header above the list: on the album page and a page's rows by
        // the inset, and in a hanging row by the lead and its gap.
        .padding(.leading, leadingBleed)
        .padding(.trailing, bleed || !showsCover ? -Self.inset : 0)
        .accessibilityAddTraits(picked ? .isSelected : [])
    }
}

extension MacTrackRow {
    /// A track of an album's list.
    public init(
        track: Track,
        /// The artist to show, or `nil` for none — core's decision.
        artist: String?,
        /// The widest position label in the release, so every row's number
        /// column is as wide and no label wraps.
        positionWidth: CGFloat,
        hover: Bool = false,
        picked: Bool = false,
        flashes: AnyPublisher<Void, Never>? = nil,
        rating: BridgeTrackRating,
        onPlay: @escaping () -> Void,
        onTogglePlayPause: @escaping () -> Void
    ) {
        self.init(
            lead: .position(
                text: track.positionText,
                width: max(positionWidth, Self.leadingSlotMinWidth),
                onPlay: onPlay,
                onTogglePlayPause: onTogglePlayPause
            ),
            title: track.title,
            subtitle: artist,
            duration: track.durationLabel,
            trackId: track.id,
            place: .album,
            current: track.current,
            hover: hover,
            picked: picked,
            flashes: flashes,
            rating: rating
        )
    }

    /// A track of a list other than the album page: its cover, its title over
    /// its credit line and album, its length and rating, with `lead` before
    /// the cover.
    public init(
        listed track: BridgeListedTrack,
        lead: Lead = .none,
        current: BridgeCurrentTrackState?,
        hover: Bool = false,
        picked: Bool = false,
        who: BridgeMemberRef? = nil,
        lift: Lift = .resting,
        bleed: Bool = false,
        onRemove: (() -> Void)? = nil,
        isOneControl: Bool = false
    ) {
        self.init(
            lead: lead,
            title: track.display.title,
            subtitle: track.creditAndAlbumLine,
            duration: track.durationLabel,
            trackId: track.trackId,
            place: .listed(
                Listed(
                    cover: track.display.coverImage,
                    who: who,
                    lift: lift,
                    bleed: bleed,
                    onRemove: onRemove,
                    isOneControl: isOneControl
                )
            ),
            current: current,
            hover: hover,
            picked: picked,
            rating: track.rating
        )
    }

    /// The slot for the track's rating, empty when there is nothing to show.
    @ViewBuilder
    private var ratingSlot: some View {
        switch rating {
        case .hidden:
            EmptyView()
        case .stars(let mine):
            Stars(value: mine?.number ?? 0, size: 10)
                .opacity(mine == nil ? 0 : 1)
                .accessibilityHidden(mine == nil)
        case .heart(let hearted):
            Heart(on: true, size: 10)
                .opacity(hearted ? 1 : 0)
                .accessibilityHidden(!hearted)
        }
    }

    private var listed: Listed? {
        if case .listed(let listed) = place { return listed }
        return nil
    }

    private var showsCover: Bool { listed != nil }

    private var lift: Lift { listed?.lift ?? .resting }

    private var bleed: Bool { listed?.bleed ?? false }

    private var isHanging: Bool {
        if case .hanging = lead { return true }
        return false
    }

    /// How far the fill reaches past the row's layout on its leading side
    /// (negative: past it).
    private var leadingBleed: CGFloat {
        if case .hanging(_, let width) = lead {
            return -Self.hang(leadWidth: width)
        }
        return bleed || !showsCover ? -Self.inset : 0
    }

    @ViewBuilder
    private var leadView: some View {
        switch lead {
        case .position(let text, let width, let onPlay, let onTogglePlayPause):
            MacTrackLead(
                text: text,
                current: current,
                hover: hover,
                width: width,
                onPlay: onPlay,
                onTogglePlayPause: onTogglePlayPause
            )
        case .hanging(let text, let width):
            if let text {
                Text(text)
                    .themeText(.detail)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
                    .lineLimit(1)
                    .frame(width: width, alignment: .trailing)
                    .accessibilitySortPriority(4)
            }
            else {
                Color.clear.frame(width: width, height: 0)
            }
        case .number(let text, let width):
            Text(text)
                .themeText(.detail)
                .monospacedDigit()
                .foregroundStyle(Theme.textTertiary)
                .lineLimit(1)
                .frame(width: width, alignment: .trailing)
                .accessibilitySortPriority(MacTrackLead.sortPriority)
        case .none:
            EmptyView()
        }
    }

    private var fill: AnyShapeStyle {
        if lift == .dragging {
            return AnyShapeStyle(Theme.surfaceElevated)
        }
        if picked {
            return AnyShapeStyle(Theme.accentSoft)
        }
        return AnyShapeStyle(hover ? Theme.hover : .clear)
    }
}
