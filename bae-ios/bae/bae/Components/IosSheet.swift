import BaeKit
import SwiftUI

/// How an `IosSheet`'s bar ends.
enum IosSheetEnd {
    /// A task with fields: Cancel at the start, and the task's action at the
    /// end, dimmed (`off`) until the fields are filled in.
    case action(Text, off: Bool, run: () -> Void)
    /// A sheet that only shows something: Done at the end and no Cancel.
    case done
    /// A sheet that shows something and has one task of its own: the task's
    /// action at the start, and Done at the end.
    case taskAndDone(Text, run: () -> Void)
    /// A sheet whose content offers the choices, such as two large buttons:
    /// Cancel alone.
    case cancel
}

/// The content of a sheet up from the foot of the screen, which the system's
/// sheet presents over a dimmed screen: its grabber, its bar of Cancel, the
/// `title` and its action, or of the title and Done, or of Cancel and the
/// title (`end`), and its content. Cancel runs `onCancel` when given, such
/// as going back to the sheet's step before, and otherwise closes the
/// sheet, as Done does; the action runs, and its caller closes the sheet
/// when the task is done.
///
/// The sheet draws its own grabber and corners, since the system's grabber
/// draws in the system's grey.
struct IosSheet<Content: View>: View {
    private let title: Text
    private let end: IosSheetEnd
    private let onCancel: (() -> Void)?
    private let content: Content

    @Environment(\.dismiss)
    private var dismiss

    /// The bottom safe area under the content, which is the keyboard's while
    /// one is up, and the home indicator's own height.
    @State
    private var bottomInset: CGFloat = 0
    @State
    private var indicatorInset: CGFloat = 0

    /// The grabber's size, as UIKit's sheet draws it.
    private static var grabberWidth: CGFloat { 36 }
    private static var grabberHeight: CGFloat { 5 }

    init(
        _ title: Text,
        end: IosSheetEnd,
        onCancel: (() -> Void)? = nil,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.end = end
        self.onCancel = onCancel
        self.content = content()
    }

    var body: some View {
        VStack(spacing: 0) {
            Capsule()
                .fill(Theme.hairlineStrong)
                .frame(width: Self.grabberWidth, height: Self.grabberHeight)
                .padding(.top, ThemeSpace.compact)
                .accessibilityHidden(true)
            bar
            content
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .foregroundStyle(Theme.textPrimary)
        .onGeometryChange(for: CGFloat.self) { proxy in
            proxy.safeAreaInsets.bottom
        } action: { inset in
            bottomInset = inset
        }
        .background {
            Color.clear
                .ignoresSafeArea(.keyboard)
                .onGeometryChange(for: CGFloat.self) { proxy in
                    proxy.safeAreaInsets.bottom
                } action: { inset in
                    indicatorInset = inset
                }
        }
        // VoiceOver frames the sheet by its whole box, the home indicator's
        // area included, as the board does; a keyboard ends the box.
        .contentShape(
            .accessibility,
            IosSheetBox(below: bottomInset > indicatorInset ? 0 : bottomInset)
        )
        .accessibilityElement(children: .contain)
        .accessibilityLabel(title)
        .presentationDragIndicator(.hidden)
        .presentationCornerRadius(ThemeRadius.panel)
        .presentationBackground(Theme.background)
    }

    /// Cancel, the title and the action; the title and Done; or Cancel and
    /// the title.
    private var bar: some View {
        HStack(spacing: 0) {
            if case .taskAndDone(let label, let run) = end {
                Button(action: run) {
                    label.themeText(.body)
                }
                .buttonStyle(IosSheetBarButtonStyle())
                .foregroundStyle(Theme.accent)
            }
            if end.hasCancel {
                Button {
                    if let onCancel {
                        onCancel()
                    }
                    else {
                        dismiss()
                    }
                } label: {
                    Text("Cancel").themeText(.body)
                }
                .buttonStyle(IosSheetBarButtonStyle())
                .foregroundStyle(Theme.accent)
            }
            Spacer(minLength: ThemeSpace.group)
            switch end {
            case .action(let label, let isOff, let run):
                Button(action: run) {
                    label.themeText(.heading)
                }
                .buttonStyle(IosSheetBarButtonStyle())
                .foregroundStyle(isOff ? Theme.textTertiary : Theme.accent)
                .disabled(isOff)
            case .done, .taskAndDone:
                Button {
                    dismiss()
                } label: {
                    Text("Done").themeText(.heading)
                }
                .buttonStyle(IosSheetBarButtonStyle())
                .foregroundStyle(Theme.accent)
            case .cancel:
                EmptyView()
            }
        }
        .overlay {
            title
                .themeText(.heading)
                .lineLimit(1)
                .accessibilityAddTraits(.isHeader)
        }
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
    }
}

extension View {
    /// Presents a sheet at the height its board draws it, `height` points,
    /// and, with `orLarge`, at the large detent when the person drags it up.
    /// Only for a sheet with no text field: the detent changes once the
    /// sheet has a size, and a change under a keyboard leaves the sheet
    /// behind it.
    func iosSheetDetents(drawn height: CGFloat, orLarge: Bool = false) -> some View {
        modifier(IosSheetDrawnDetents(height: height, orLarge: orLarge))
    }
}

/// What the system does to a partial-height sheet depends on the screen: it
/// adds the home indicator's area to the detent's height, and from iOS 26
/// draws the sheet in from each side, scaled down to the width left. The
/// detent therefore comes from the width and the area the sheet finds itself
/// with.
private struct IosSheetDrawnDetents: ViewModifier {
    let height: CGFloat
    let orLarge: Bool

    /// How far in from each side the system draws a partial-height sheet:
    /// 8 points from iOS 26, and none before it.
    private static var systemInset: CGFloat {
        if #available(iOS 26, *) {
            8
        }
        else {
            0
        }
    }

    /// The sheet's width before the system scales it, and the height of the
    /// home indicator's area.
    private struct Room: Equatable {
        var width: CGFloat
        var below: CGFloat
    }

    @State
    private var room: Room?

    func body(content: Content) -> some View {
        content
            .onGeometryChange(for: Room.self) { proxy in
                Room(width: proxy.size.width, below: proxy.safeAreaInsets.bottom)
            } action: { measured in
                room = measured
            }
            .presentationDetents(orLarge ? [detent, .large] : [detent])
    }

    private var detent: PresentationDetent {
        // Until the sheet has a size, ask for the board's height as it is.
        guard let room, room.width > 2 * Self.systemInset else {
            return .height(height)
        }
        let scale = (room.width - 2 * Self.systemInset) / room.width
        return .height(height / scale - room.below)
    }
}

extension IosSheetEnd {
    /// Whether the bar starts with Cancel.
    fileprivate var hasCancel: Bool {
        switch self {
        case .action, .cancel: true
        case .done, .taskAndDone: false
        }
    }
}

/// The sheet's box: its content's, and the area `below` it.
private struct IosSheetBox: Shape {
    let below: CGFloat

    func path(in rect: CGRect) -> Path {
        var box = rect
        box.size.height += below
        return Path(box)
    }
}

/// A button of a sheet's bar: its words alone, dimmed while a finger is on
/// it. An action that is off keeps the tertiary colour its bar gives it, with
/// no dimming on top, as the board draws it.
private struct IosSheetBarButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            // VoiceOver frames the button by its whole line, as the board
            // does, and not by its glyphs.
            .contentShape(.accessibility, .rect)
            .opacity(configuration.isPressed ? ThemeOpacity.dimmed : 1)
    }
}
