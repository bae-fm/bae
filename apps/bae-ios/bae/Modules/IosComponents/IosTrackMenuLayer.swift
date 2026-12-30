import BaeKit
import BaeKitViews
import SwiftUI
import os.log

private let logger = Logger.bae("IosTrackMenuPresenter")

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

    /// Why a row closes the menu it opened.
    enum RowClose: String {
        case moved = "the finger moves the row"
        case disappeared = "the row goes away"
    }

    private(set) var open: Open?

    func show(row: UUID, actions: IosTrackMenuActions, frame: CGRect) {
        open = Open(row: row, actions: actions, frame: frame)
    }

    func close() {
        closeOpenMenu(cause: "close()")
    }

    /// Closes the menu when `row` opened it.
    func close(row: UUID, _ cause: RowClose) {
        if open?.row == row {
            closeOpenMenu(cause: cause.rawValue)
        }
    }

    private func closeOpenMenu(cause: String) {
        guard open != nil else { return }
        logger.debug("The menu closes: \(cause)")
        open = nil
    }
}

extension EnvironmentValues {
    /// The presenter of the screen's track menu; nil where a row can open
    /// none, such as a component preview.
    @Entry
    var trackMenuPresenter: IosTrackMenuPresenter?
}

extension View {
    /// Presents a track menu over this screen when a row inside it opens one.
    public func iosTrackMenuPresentation() -> some View {
        modifier(IosTrackMenuPresentation())
    }
}

private struct IosTrackMenuPresentation: ViewModifier {
    @State
    private var presenter = IosTrackMenuPresenter()

    func body(content: Content) -> some View {
        content
            .environment(\.trackMenuPresenter, presenter)
            .accessibilityHidden(presenter.open != nil)
            .overlay { IosTrackMenuLayer(presenter: presenter) }
    }
}

/// The track menu over its screen while a row's long press holds it open: the
/// scrim over the whole screen with the pressed row's highlight cut out of
/// it, and the menu under the row at its trailing edge, or over the row when
/// the menu would not fit above the screen's foot.
private struct IosTrackMenuLayer: View {
    @CountsBody(IosTrackMenuLayer.self)
    private var countsBody

    let presenter: IosTrackMenuPresenter

    private static let lineHeight: CGFloat = 42
    private static let dividerHeight: CGFloat = 20 + ThemeSpace.hairline
    private static let minWidth: CGFloat = 250

    var body: some View {
        Group {
            if let open = presenter.open {
                GeometryReader { screen in
                    let origin = screen.frame(in: .global).origin
                    let row = open.frame.offsetBy(dx: -origin.x, dy: -origin.y)
                    let highlight = row.insetBy(dx: ThemeSpace.related, dy: 0)
                    let lines = open.actions.lines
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
                .ignoresSafeArea(.container)
                .accessibilityElement(children: .contain)
                .accessibilityAddTraits(.isModal)
                .accessibilityAction(.escape) { presenter.close() }
            }
        }
        .countsLayout(countsBody)
    }

    private func menu(_ lines: [IosTrackMenuLine]) -> some View {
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
        .modifier(IosMenuFace())
    }

    private static func height(of lines: [IosTrackMenuLine]) -> CGFloat {
        let content = lines.reduce(CGFloat(0)) { sum, line in
            switch line.kind {
            case .divider: sum + dividerHeight
            case .action: sum + lineHeight
            }
        }
        return content + 2 * ThemeSpace.related
    }
}

/// The track menu's glass includes its shadow. On iOS before 26 the menu
/// draws a shadow around its blurred material.
private struct IosMenuFace: ViewModifier {
    func body(content: Content) -> some View {
        if #available(iOS 26, *) {
            content
                .glassEffect(.regular, in: .rect(cornerRadius: ThemeRadius.iosMenu))
        }
        else {
            content
                .background(.regularMaterial, in: .rect(cornerRadius: ThemeRadius.panel))
                .shadow(color: Theme.shadow, radius: 16, y: 8)
        }
    }
}

/// A menu line: the tile fill under it while a finger presses it.
private struct IosTrackMenuLineStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .background {
                Rectangle()
                    .fill(Theme.tile)
                    .opacity(configuration.isPressed ? 1 : 0)
            }
    }
}
