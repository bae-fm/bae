import BaeKit
import SwiftUI

/// What leads an `IosLibraryRow`'s text.
enum IosLibraryRowArt {
    /// A cover, or the missing-art tile while there is none.
    case cover(ImageContent?)
    /// A person's or an artist's round picture.
    case picture(ImageContent?)
    /// A playlist's picture: one cover, or four in a grid.
    case playlist(BridgePlaylistCover)
    /// No art: the text starts at the row's inset.
    case none
}

/// One action of an `IosLibraryRow`'s More menu.
struct IosLibraryRowAction {
    let label: Text
    /// The action removes something, so the menu draws it in red.
    var destructive = false
    let run: () -> Void
}

/// An `IosLibraryRow`'s More: what VoiceOver names it, such as Track
/// options, and its actions in order.
struct IosLibraryRowMenu {
    let name: Text
    let actions: [IosLibraryRowAction]
}

/// One row of a plain library list, such as the artist and composer lists
/// and the artist, composer and work pages' rows: its art, its `title` over
/// its `subtitle`, and its `trailing` words. `part` sets the row in from its
/// work's row, as a movement under its work. `lead` hangs a marker in a
/// column before the art, aligned to its end, as History's times; `who`, the
/// person who played it, adds their picture before the trailing words.
/// `menu` ends the row in More, for the row's actions. `dragging` lifts the
/// row off the list onto the elevated fill while a long press moves it. A
/// hairline runs above the row from its text unless it is `first` in its
/// run or lifted. A tap runs `action`.
struct IosLibraryRow: View {
    private let title: String
    private let subtitle: String?
    private let trailing: String?
    private let art: IosLibraryRowArt
    private let lead: String?
    private let who: BridgePersonRef?
    private let isPart: Bool
    private let isFirst: Bool
    private let menu: IosLibraryRowMenu?
    private let isDragging: Bool
    private let action: (() -> Void)?

    init(
        title: String,
        subtitle: String? = nil,
        trailing: String? = nil,
        art: IosLibraryRowArt,
        lead: String? = nil,
        who: BridgePersonRef? = nil,
        part: Bool = false,
        first: Bool,
        menu: IosLibraryRowMenu? = nil,
        dragging: Bool = false,
        action: (() -> Void)?
    ) {
        self.title = title
        self.subtitle = subtitle
        self.trailing = trailing
        self.art = art
        self.lead = lead
        self.who = who
        self.isPart = part
        self.isFirst = first
        self.menu = menu
        self.isDragging = dragging
        self.action = action
    }

    var body: some View {
        HStack(spacing: 0) {
            if let action {
                Button(action: action) { content }
                    .buttonStyle(IosLibraryRowPressStyle())
            }
            else {
                content.accessibilityElement(children: .combine)
            }
            if let menu {
                Menu {
                    ForEach(Array(menu.actions.enumerated()), id: \.offset) { _, item in
                        Button(role: item.destructive ? .destructive : nil, action: item.run) {
                            item.label
                        }
                    }
                } label: {
                    Image(systemName: "ellipsis")
                        .themeIcon(.medium)
                        .foregroundStyle(Theme.textSecondary)
                        .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
                .accessibilityLabel(menu.name)
            }
        }
        .background(isDragging ? Theme.surfaceElevated : Theme.background)
        .shadow(color: isDragging ? Theme.shadow : .clear, radius: 12, y: 4)
        .overlay(alignment: .top) {
            Rectangle()
                .fill(Theme.hairline)
                .frame(height: ThemeSpace.hairline)
                .padding(.leading, textStart)
                .opacity(isFirst || isDragging ? 0 : 1)
                .accessibilityHidden(true)
        }
    }

    private var content: some View {
        HStack(spacing: ThemeSpace.group) {
            if let lead {
                Text(verbatim: lead)
                    .themeText(.detail)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
                    .lineLimit(1)
                    .frame(width: Self.leadColumn, alignment: .trailing)
            }
            artView
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .themeText(.body)
                    .foregroundStyle(Theme.textPrimary)
                if let subtitle {
                    Text(verbatim: subtitle)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .lineLimit(1)
            .padding(.vertical, hasArt ? 0 : ThemeSpace.compact)
            .frame(maxWidth: .infinity, alignment: .leading)
            if let who {
                Avatar(
                    initials: who.initials,
                    picture: who.avatarVersion.map { (who.person, $0) },
                    size: Self.whoSide
                )
            }
            if let trailing {
                Text(verbatim: trailing)
                    .themeText(.detail)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .padding(.vertical, ThemeSpace.compact)
        .padding(.leading, isPart ? ThemeSpace.page : ThemeSpace.edge)
        .padding(.trailing, menu == nil ? ThemeSpace.edge : 0)
        .frame(minHeight: ThemeSize.hitTarget)
        .contentShape(.rect)
    }

    @ViewBuilder
    private var artView: some View {
        switch art {
        case .cover(let cover):
            Artwork(cover)
                .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
        case .picture(let picture):
            Artwork(picture, round: true)
                .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
        case .playlist(let cover):
            PlaylistPicture(cover, cornerRadius: ThemeRadius.artwork)
                .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
        case .none:
            EmptyView()
        }
    }

    private var hasArt: Bool {
        if case .none = art { return false }
        return true
    }

    /// Where the row's text starts, where the hairline above it starts.
    private var textStart: CGFloat {
        var start = isPart ? ThemeSpace.page : ThemeSpace.edge
        if lead != nil { start += Self.leadColumn + ThemeSpace.group }
        if hasArt { start += ThemeSize.rowArtwork + ThemeSpace.group }
        return start
    }

    /// The width of the `lead` column, which a `lead` list heading sets its
    /// words after.
    static let leadColumn: CGFloat = 56
    /// The side of the `who` picture, as the board draws it.
    private static var whoSide: CGFloat { 24 }
}

/// A row's press: the pressed fill under the whole row while a finger is on
/// it.
private struct IosLibraryRowPressStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .background(configuration.isPressed ? Theme.pressed : .clear)
    }
}
