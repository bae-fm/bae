import BaeKit
import SwiftUI

/// The track menu a long press on a row has open, over its screen: which row
/// pressed it, what it runs, and where the row is on the screen.
@MainActor
@Observable
final class IosTrackMenuPresenter {
    struct Open {
        let row: UUID
        let actions: IosTrackMenuActions
        /// The pressed row, in the screen's coordinates.
        let frame: CGRect
    }

    private(set) var open: Open?

    func show(row: UUID, actions: IosTrackMenuActions, frame: CGRect) {
        open = Open(row: row, actions: actions, frame: frame)
    }

    func close() {
        open = nil
    }

    /// Closes the menu when `row` opened it.
    func close(row: UUID) {
        if open?.row == row {
            open = nil
        }
    }
}

extension EnvironmentValues {
    /// The presenter of the screen's track menu; nil where a row can open
    /// none, such as a component preview.
    @Entry
    var trackMenuPresenter: IosTrackMenuPresenter?
}

/// The track menu over its screen while a row's long press holds it open: the
/// scrim over the whole screen with the pressed row's highlight cut out of
/// it, and the menu under the row at its trailing edge, or over the row when
/// the menu would not fit above the screen's foot.
struct IosTrackMenuLayer: View {
    let presenter: IosTrackMenuPresenter

    private static let lineHeight: CGFloat = 42
    private static let dividerHeight: CGFloat = 20
    private static let minWidth: CGFloat = 250

    var body: some View {
        if let open = presenter.open {
            GeometryReader { screen in
                let origin = screen.frame(in: .global).origin
                let row = open.frame.offsetBy(dx: -origin.x, dy: -origin.y)
                let highlight = row.insetBy(dx: ThemeSpace.related, dy: 0)
                let lines = Self.lines(open.actions)
                let below =
                    row.maxY + ThemeSpace.related + Self.height(of: lines)
                    <= screen.size.height - screen.safeAreaInsets.bottom
                ZStack {
                    Theme.scrim
                        .mask {
                            Rectangle()
                                .overlay(alignment: .topLeading) {
                                    RoundedRectangle(cornerRadius: ThemeRadius.card)
                                        .frame(width: highlight.width, height: highlight.height)
                                        .offset(x: highlight.minX, y: highlight.minY)
                                        .blendMode(.destinationOut)
                                }
                                .compositingGroup()
                        }
                        .contentShape(.rect)
                        .onTapGesture { presenter.close() }
                        .accessibilityHidden(true)
                    menu(lines)
                        .frame(
                            maxWidth: .infinity,
                            maxHeight: .infinity,
                            alignment: below ? .topTrailing : .bottomTrailing
                        )
                        .padding(.trailing, screen.size.width - highlight.maxX)
                        .padding(.top, below ? row.maxY + ThemeSpace.related : 0)
                        .padding(
                            .bottom,
                            below ? 0 : screen.size.height - row.minY + ThemeSpace.related
                        )
                }
            }
            .ignoresSafeArea()
            .accessibilityElement(children: .contain)
            .accessibilityAddTraits(.isModal)
            .accessibilityAction(.escape) { presenter.close() }
        }
    }

    private func menu(_ lines: [Line]) -> some View {
        VStack(spacing: 0) {
            ForEach(lines) { line in
                switch line.kind {
                case .divider:
                    Rectangle()
                        .fill(Theme.hairline)
                        .frame(height: ThemeSpace.hairline)
                        .padding(.horizontal, ThemeSpace.section)
                        .frame(height: Self.dividerHeight)
                case .action(let title, let destructive, let run):
                    Button {
                        presenter.close()
                        run()
                    } label: {
                        title
                            .themeText(.body)
                            .foregroundStyle(destructive ? Theme.danger : Theme.textPrimary)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(.horizontal, ThemeSpace.edge)
                            .frame(minHeight: Self.lineHeight)
                            .contentShape(.rect)
                    }
                    .buttonStyle(IosTrackMenuLineStyle())
                }
            }
        }
        .padding(.vertical, ThemeSpace.related)
        .frame(minWidth: Self.minWidth, alignment: .leading)
        .fixedSize()
        .background(Theme.surfaceElevated, in: .rect(cornerRadius: ThemeRadius.panel))
        .shadow(color: Theme.shadow, radius: 16, y: 8)
    }

    private static func height(of lines: [Line]) -> CGFloat {
        let content = lines.reduce(CGFloat(0)) { sum, line in
            switch line.kind {
            case .divider: sum + dividerHeight
            case .action: sum + lineHeight
            }
        }
        return content + 2 * ThemeSpace.related
    }

    /// The menu's lines, in the order the track menu lists them.
    private static func lines(_ actions: IosTrackMenuActions) -> [Line] {
        var lines: [Line] = []
        func add(_ title: Text, destructive: Bool = false, _ run: @escaping () -> Void) {
            lines.append(Line(id: lines.count, kind: .action(title, destructive, run)))
        }
        if let play = actions.play { add(Text("Play"), play) }
        add(Text("Play next"), actions.playNext)
        add(Text("Add to queue"), actions.addToQueue)
        if let addToPlaylist = actions.addToPlaylist {
            add(Text("Add to playlist…"), addToPlaylist)
        }
        add(Text("Credits"), actions.credits)
        if let goToAlbum = actions.goToAlbum { add(Text("Go to album"), goToAlbum) }
        if let remove = actions.remove {
            lines.append(Line(id: lines.count, kind: .divider))
            add(remove.label, destructive: true, remove.run)
        }
        return lines
    }
}

/// One line of the track menu.
private struct Line: Identifiable {
    let id: Int
    let kind: LineKind
}

private enum LineKind {
    case divider
    case action(Text, Bool, () -> Void)
}

/// A menu line: the tile fill under it while a finger presses it.
private struct IosTrackMenuLineStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .background {
                if configuration.isPressed {
                    Rectangle().fill(Theme.tile)
                }
            }
    }
}
