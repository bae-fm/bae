import BaeKit
import SwiftUI

/// What leads a track row's words.
enum IosTrackRowLead {
    /// Nothing: the cover leads, or the words on a row with no cover.
    case none
    /// The track's number, as the album page leads its rows, starting at its
    /// column's start: on the current
    /// track the speaker while it plays and play while it is paused.
    case position(String)
    /// The time the track played, right-aligned in a column before the cover,
    /// as History leads its rows.
    case time(String)
}

/// The row every iOS track list draws: an album's tracks, a playlist's, the
/// queue's, History's, search's and a work's recordings. A place sets what
/// the row shows (`lead`, `cover`, `line`, `who`, `current`); its menu is the
/// same everywhere (`IosTrackMenuActions`) and opens with a long press over
/// the screen's dimmed scrim, with the row on a rounded highlight set in from
/// its edges, and VoiceOver offers its actions on the row. On a row that
/// `moves`, moving the finger while it still holds the row closes the menu,
/// and the list's own move takes the row. `tap` plays the track
/// or opens its album, as the list says. The title is in the accent on the
/// `current` track. No line divides the rows. `dragging` draws the row a move
/// is writing, raised over the rows on the elevated fill.
struct IosTrackRow: View {
    private let lead: IosTrackRowLead
    private let cover: IosLibraryRowArt
    private let title: String
    private let line: String?
    private let duration: String
    private let who: BridgePersonRef?
    private let isCurrent: Bool
    private let isPlaying: Bool
    private let isDragging: Bool
    private let moves: Bool
    private let menu: IosTrackMenuActions?
    private let tap: () -> Void

    @Environment(\.trackMenuPresenter)
    private var presenter
    /// This row, as the menu's presenter names the row it shows.
    @State
    private var rowId = UUID()
    /// Where the row is on the screen, which the menu reads when a press
    /// opens it. Not state: the row never draws it.
    @State
    private var place = RowPlace()

    /// - Parameters:
    ///   - cover: `.cover` draws the album's cover before the words; `.none`
    ///     draws none, as the album page does.
    ///   - line: The words under the title.
    ///   - duration: The track's length; empty draws none.
    ///   - who: The person who played the track, drawn before the length.
    ///   - moves: Whether the person can move the row, which the list does:
    ///     moving the finger on a held row closes its menu.
    ///   - menu: What a long press opens; nil opens none, for a track the
    ///     library no longer holds.
    init(
        lead: IosTrackRowLead = .none,
        cover: IosLibraryRowArt,
        title: String,
        line: String?,
        duration: String,
        who: BridgePersonRef? = nil,
        current: Bool = false,
        playing: Bool = false,
        dragging: Bool = false,
        moves: Bool = false,
        menu: IosTrackMenuActions?,
        tap: @escaping () -> Void
    ) {
        self.lead = lead
        self.cover = cover
        self.title = title
        self.line = line
        self.duration = duration
        self.who = who
        self.isCurrent = current
        self.isPlaying = playing
        self.isDragging = dragging
        self.moves = moves
        self.menu = menu
        self.tap = tap
    }

    /// A row's height: a field's height and the space around it.
    static var height: CGFloat { ThemeSize.hitTarget + ThemeSpace.related }

    /// How long a finger holds a row before its menu opens, in seconds: less
    /// than the half second after which the list lifts a row to move it, so
    /// that the menu is open when the lift starts.
    private static let menuPress: Double = 0.35

    /// The width of the time column, which a list heading over History's rows
    /// sets its words after.
    static let timeColumn: CGFloat = 56

    var body: some View {
        let isOpen = presenter?.open?.row == rowId
        let row = Button {
            // The finger that opened the menu lifts over the row: not a tap.
            if presenter?.open?.row != rowId { tap() }
        } label: {
            content
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: Self.height)
        .background {
            if isOpen {
                RoundedRectangle(cornerRadius: ThemeRadius.card)
                    .fill(Theme.surfaceElevated)
                    .padding(.horizontal, ThemeSpace.related)
            }
        }
        .background(isDragging ? Theme.surfaceElevated : Theme.background)
        .shadow(color: isDragging ? Theme.shadow : .clear, radius: 12, y: 4)
        .onGeometryChange(for: CGRect.self) {
            $0.frame(in: .global)
        } action: {
            place.frame = $0
        }
        if let menu {
            row
                .simultaneousGesture(
                    LongPressGesture(minimumDuration: Self.menuPress)
                        .onEnded { _ in
                            presenter?.show(row: rowId, actions: menu, frame: place.frame)
                        }
                )
                .simultaneousGesture(
                    DragGesture(minimumDistance: 10, coordinateSpace: .global)
                        .onChanged { _ in
                            presenter?.close(row: rowId)
                        },
                    including: moves && isOpen ? .gesture : .none
                )
                .accessibilityActions { IosTrackMenuItems(actions: menu, divided: false) }
        }
        else {
            row
        }
    }

    private var content: some View {
        HStack(spacing: gap) {
            leadView
            if case .cover(let image) = cover {
                Artwork(image)
                    .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
            }
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .themeText(.body)
                    .foregroundStyle(isCurrent ? Theme.accent : Theme.textPrimary)
                if let line {
                    Text(verbatim: line)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .lineLimit(1)
            .padding(.vertical, hasCover ? 0 : ThemeSpace.fieldInset)
            .frame(maxWidth: .infinity, alignment: .leading)
            if let who {
                Avatar(
                    initials: who.initials,
                    picture: who.avatarVersion.map { (who.person, $0) },
                    size: Self.whoSide
                )
            }
            if !duration.isEmpty {
                Text(verbatim: duration)
                    .themeText(.detail)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .padding(.vertical, hasCover ? ThemeSpace.compact : 0)
        .frame(minHeight: Self.height)
        .contentShape(.rect)
    }

    @ViewBuilder
    private var leadView: some View {
        switch lead {
        case .none:
            EmptyView()
        case .position(let position):
            Group {
                if isCurrent {
                    Image(systemName: isPlaying ? "speaker.wave.2.fill" : "play.fill")
                        .themeIcon(.medium)
                        .foregroundStyle(Theme.accent)
                        .accessibilityLabel(isPlaying ? Text("Now playing") : Text("Paused"))
                }
                else {
                    Text(verbatim: position)
                        .themeText(.body)
                        .monospacedDigit()
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .frame(width: ThemeSize.lead, alignment: .leading)
        case .time(let time):
            Text(verbatim: time)
                .themeText(.detail)
                .monospacedDigit()
                .foregroundStyle(Theme.textSecondary)
                .lineLimit(1)
                .frame(width: Self.timeColumn, alignment: .trailing)
        }
    }

    private var hasCover: Bool {
        if case .cover = cover { return true }
        return false
    }

    /// The space between the lead, the cover and the words: a row with a
    /// cover sets them apart as library rows do, the album page's as its
    /// number column.
    private var gap: CGFloat {
        hasCover ? ThemeSpace.group : ThemeSpace.related
    }

    /// The side of the `who` picture, as the board draws it.
    private static var whoSide: CGFloat { 24 }
}

/// Where a row is on the screen.
private final class RowPlace {
    var frame = CGRect.zero
}
