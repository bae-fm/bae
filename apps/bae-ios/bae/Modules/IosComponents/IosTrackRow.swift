import BaeKit
import BaeKitViews
import SwiftUI

/// What leads a track row's words.
public enum IosTrackLead {
    /// Nothing: the cover leads, or the words on a row with no cover.
    case none
    /// The track's number, as the album page leads its rows, starting at its
    /// column's start: on the current
    /// track the speaker while it plays and play while it is paused. A list
    /// whose numbers are longer than a track's gives the `column` that fits
    /// its widest (``positionColumn(of:dynamicTypeSize:)``).
    case position(String, column: CGFloat = ThemeSize.lead)
    /// The time the track played, right-aligned in a column before the cover,
    /// as History leads its rows.
    case time(String)
}

/// The row every iOS track list draws: an album's tracks, a playlist's, the
/// queue's, History's, search's and a work's recordings. A place sets what
/// the row shows (`lead`, `cover`, `line`, `who`, `current`); its menu is the
/// same everywhere (`IosTrackMenuActions`) and opens with a long press over
/// the screen's dimmed scrim, with the row on a rounded highlight set in from
/// its edges, and VoiceOver offers its actions on the row. When the list permits reordering,
/// moving the finger while it still holds the row closes the menu,
/// and the list's own move takes the row. `tap` plays the track
/// or opens its album, as the list says. The title is in the accent on the
/// row of the current track, whose `current` says what playback does with
/// it. No line divides the rows. `dragging` draws the row a move is
/// writing, raised over the rows on the elevated fill. A row with no `tap`,
/// as of a track of an album the library lacks, opens and plays nothing, and
/// its words are plain texts.
public struct IosTrackRow: View {
    @CountsBody(IosTrackRow.self)
    private var countsBody

    private let lead: IosTrackLead
    private let cover: IosLibraryRowArt
    private let title: String
    private let line: String?
    private let duration: String
    private let who: BridgeMemberRef?
    private let current: BridgeCurrentTrackState?
    private let isDragging: Bool
    private let menu: IosTrackMenuActions?
    private let tap: (() -> Void)?

    @Environment(\.trackMenuPresenter)
    private var presenter
    /// This row, as the menu's presenter names the row it shows.
    @State
    private var rowId = UUID()

    /// - Parameters:
    ///   - cover: `.cover` draws the album's cover before the words; `.none`
    ///     draws none, as the album page does.
    ///   - line: The words under the title.
    ///   - duration: The track's length; empty draws none.
    ///   - who: The person who played the track, drawn before the length.
    ///   - current: What playback does with the track, on the row of the
    ///     current track; `nil` on every other row.
    ///   - menu: What a long press opens; nil opens none, for a track the
    ///     library no longer holds.
    public init(
        lead: IosTrackLead = .none,
        cover: IosLibraryRowArt,
        title: String,
        line: String?,
        duration: String,
        who: BridgeMemberRef? = nil,
        current: BridgeCurrentTrackState?,
        dragging: Bool = false,
        menu: IosTrackMenuActions?,
        tap: (() -> Void)?
    ) {
        self.lead = lead
        self.cover = cover
        self.title = title
        self.line = line
        self.duration = duration
        self.who = who
        self.current = current
        self.isDragging = dragging
        self.menu = menu
        self.tap = tap
    }

    /// A row's height: a field's height and the space around it.
    public static var height: CGFloat { ThemeSize.hitTarget + ThemeSpace.related }

    /// The width of the time column, which a list heading over History's rows
    /// sets its words after.
    static let timeColumn: CGFloat = 56

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        let isOpen = presenter?.open?.row == rowId
        let row =
            tappable
            .accessibilityElement(children: .combine)
            .padding(.horizontal, ThemeSpace.edge)
            .frame(minHeight: Self.height)
            .background {
                RoundedRectangle(cornerRadius: ThemeRadius.card)
                    .fill(Theme.surfaceElevated)
                    .padding(.horizontal, ThemeSpace.related)
                    .opacity(isOpen ? 1 : 0)
            }
            .background {
                // The lifted row's box casts its one shadow: a shadow on the row
                // itself would give each thing in it a shadow of its own.
                Rectangle()
                    .fill(isDragging ? Theme.surfaceElevated : Theme.background)
                    .shadow(color: isDragging ? Theme.shadow : .clear, radius: 12, y: 8)
            }
            .background {
                if let menu {
                    IosRowLongPress { frame in
                        presenter?.show(row: rowId, actions: menu, frame: frame)
                    } moved: {
                        presenter?.close(row: rowId, .moved)
                    }
                }
            }
        Group {
            if let menu {
                row
                    .accessibilityActions { IosTrackMenuItems(actions: menu, divided: false) }
            }
            else {
                row
            }
        }
        // A lifted row's shadow draws over the rows after it in the stack.
        .zIndex(isDragging ? 1 : 0)
        .onDisappear { presenter?.close(row: rowId, .disappeared) }
    }

    /// The row's words, as the button that runs `tap` when there is one.
    @ViewBuilder
    private var tappable: some View {
        if let tap {
            Button {
                // The finger that opened the menu lifts over the row: not a
                // tap.
                if presenter?.open?.row != rowId { tap() }
            } label: {
                content
            }
            .buttonStyle(.plain)
        }
        else {
            content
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
                    .foregroundStyle(current == nil ? Theme.textPrimary : Theme.accent)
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
                    picture: who.avatarVersion.map { (who.member, $0) },
                    size: Self.whoSide,
                    name: who.name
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
        case .position(let position, let column):
            Group {
                if let current {
                    // A track that loads draws as playing, as the transport
                    // does through a track change.
                    let sounds = current != .paused
                    Image(systemName: sounds ? "speaker.wave.2.fill" : "play.fill")
                        .themeIcon(.medium)
                        .foregroundStyle(Theme.accent)
                        .accessibilityLabel(sounds ? Text("Now playing") : Text("Paused"))
                }
                else {
                    Text(verbatim: position)
                        .themeText(.body)
                        .monospacedDigit()
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .frame(width: column, alignment: .leading)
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
