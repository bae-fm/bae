import BaeKit
import SwiftUI

/// What leads a track row's words.
enum IosTrackRowLead {
    /// Nothing: the cover leads, or the words on a row with no cover.
    case none
    /// The track's number, as the album page leads its rows: on the current
    /// track the speaker while it plays and play while it is paused.
    case position(String)
    /// The time the track played, right-aligned in a column before the cover,
    /// as History leads its rows.
    case time(String)
}

/// The row every iOS track list draws: an album's tracks, a playlist's, the
/// queue's, History's, search's and a work's recordings. A place sets what
/// the row shows (`lead`, `cover`, `line`, `who`, `current`); its menu, More,
/// is the same everywhere (`IosTrackMenuActions`). `tap` plays the track or
/// opens its album, as the list says. The title is in the accent on the
/// `current` track. A hairline runs above the row from its words' edge unless
/// the row is `first` in its run or lifted (`dragging`).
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
    private let isFirst: Bool
    private let menu: IosTrackMenuActions?
    private let tap: () -> Void

    /// - Parameters:
    ///   - cover: `.cover` draws the album's cover before the words; `.none`
    ///     draws none, as the album page does.
    ///   - line: The words under the title.
    ///   - duration: The track's length; empty draws none.
    ///   - who: The person who played the track, drawn before the length.
    ///   - menu: What More runs; nil draws no More, for a track the library
    ///     no longer holds.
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
        first: Bool,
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
        self.isFirst = first
        self.menu = menu
        self.tap = tap
    }

    /// The width of the time column, which a list heading over History's rows
    /// sets its words after.
    static let timeColumn: CGFloat = 56

    var body: some View {
        HStack(spacing: 0) {
            Button(action: tap) { content }
                .buttonStyle(.plain)
                .accessibilityElement(children: .combine)
            if let menu {
                IosTrackMore(label: Text("Options for \(title)"), icon: .medium, actions: menu)
            }
        }
        .padding(.leading, ThemeSpace.edge)
        .padding(.trailing, menu == nil ? ThemeSpace.edge : 0)
        .frame(minHeight: ThemeSize.hitTarget)
        .background(isDragging ? Theme.surfaceElevated : Theme.background)
        .shadow(color: isDragging ? Theme.shadow : .clear, radius: 12, y: 4)
        .overlay(alignment: .top) {
            Rectangle()
                .fill(Theme.hairline)
                .frame(height: ThemeSpace.hairline)
                .padding(.leading, ThemeSpace.edge + textStart)
                .opacity(isFirst || isDragging ? 0 : 1)
                .accessibilityHidden(true)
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
                if let line, !line.isEmpty {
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
        .frame(minHeight: ThemeSize.hitTarget)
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
            .frame(width: ThemeSize.lead)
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

    /// Where the row's words start, after the page's edge.
    private var textStart: CGFloat {
        var start: CGFloat = 0
        switch lead {
        case .none: break
        case .position: start += ThemeSize.lead + gap
        case .time: start += Self.timeColumn + gap
        }
        if hasCover { start += ThemeSize.rowArtwork + gap }
        return start
    }

    /// The side of the `who` picture, as the board draws it.
    private static var whoSide: CGFloat { 24 }
}
