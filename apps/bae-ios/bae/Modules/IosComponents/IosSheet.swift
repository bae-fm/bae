import BaeKit
import BaeKitViews
import SwiftUI
import UIKit
import os.log

private let logger = Logger.bae("IosSheet")

/// How an `IosSheet`'s bar ends.
public enum IosSheetEnd {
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

/// The height of an `IosSheet` that its board draws partway up the screen:
/// the points the board gives it, or as tall as what it shows. With `orLarge`
/// the person can also drag the sheet up to the large detent. `aboveKeyboard`
/// is for a sheet that opens with the keyboard up, whose board draws it above
/// the keyboard: it takes no large detent, which the keyboard would pick.
public struct IosSheetHeight {
    enum Size {
        case drawn(CGFloat)
        /// The grabber, the bar and the content, whose height changes with
        /// what the content shows. The sheet scrolls the content itself.
        case ofContent
    }

    let size: Size
    var orLarge = false
    var aboveKeyboard = false

    public init(points: CGFloat, orLarge: Bool = false, aboveKeyboard: Bool = false) {
        self.size = .drawn(points)
        self.orLarge = orLarge
        self.aboveKeyboard = aboveKeyboard
    }

    private init(size: Size, aboveKeyboard: Bool) {
        self.size = size
        self.aboveKeyboard = aboveKeyboard
    }

    public static func ofContent(aboveKeyboard: Bool = false) -> IosSheetHeight {
        IosSheetHeight(size: .ofContent, aboveKeyboard: aboveKeyboard)
    }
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
/// draws in the system's grey. A sheet with a `height` sets its own detents;
/// the caller of any other sets them.
public struct IosSheet<Content: View>: View {
    @CountsBody(IosSheet.self)
    private var countsBody

    private let title: Text
    private let end: IosSheetEnd
    private let onCancel: (() -> Void)?
    private let height: IosSheetHeight?
    private let content: Content

    @Environment(\.dismiss)
    private var dismiss

    /// The bottom safe area under the content: the home indicator's, or the
    /// keyboard's while one is up.
    @State
    private var bottomInset: CGFloat = 0

    /// The heights of the grabber and bar, and of the content of a sheet as
    /// tall as its content, once laid out.
    @State
    private var headHeight: CGFloat?
    @State
    private var contentHeight: CGFloat?

    /// The grabber's size, as UIKit's sheet draws it.
    private static var grabberWidth: CGFloat { 36 }
    private static var grabberHeight: CGFloat { 5 }

    public init(
        _ title: Text,
        end: IosSheetEnd,
        onCancel: (() -> Void)? = nil,
        height: IosSheetHeight? = nil,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.end = end
        self.onCancel = onCancel
        self.height = height
        self.content = content()
    }

    public var body: some View {
        let measuresContent =
            if case .ofContent = height?.size { true }
            else { false }
        VStack(spacing: 0) {
            VStack(spacing: 0) {
                Capsule()
                    .fill(Theme.hairlineStrong)
                    .frame(width: Self.grabberWidth, height: Self.grabberHeight)
                    .padding(.top, ThemeSpace.compact)
                    .accessibilityHidden(true)
                bar
            }
            .onGeometryChange(for: CGFloat?.self) { proxy in
                measuresContent ? proxy.size.height : nil
            } action: { measured in
                if headHeight != measured { headHeight = measured }
            }
            shown
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .foregroundStyle(Theme.textPrimary)
        .onGeometryChange(for: CGFloat.self) { proxy in
            proxy.safeAreaInsets.bottom
        } action: { inset in
            bottomInset = inset
        }
        // VoiceOver frames a sheet at a drawn height by its whole box, as
        // the board does: the home indicator's area included, and a
        // keyboard's not.
        .contentShape(.accessibility, IosSheetBox(below: indicatorBelow))
        .accessibilityElement(children: .contain)
        .accessibilityLabel(title)
        .presentationDragIndicator(.hidden)
        .presentationCornerRadius(ThemeRadius.panel)
        .presentationBackground(Theme.background)
        .modifier(IosSheetDrawnDetents(height: height, measured: measured))
        .countsLayout(countsBody)
    }

    /// The content, in the sheet's own scroll view when the sheet is as tall
    /// as it.
    @ViewBuilder
    private var shown: some View {
        if case .ofContent = height?.size {
            ScrollView {
                // The content's sections space themselves.
                VStack(spacing: 0) {
                    content
                }
                .onGeometryChange(for: CGFloat.self) { proxy in
                    proxy.size.height
                } action: { measured in
                    contentHeight = measured
                }
            }
        }
        else {
            content
        }
    }

    /// The height of everything a sheet as tall as its content shows.
    private var measured: CGFloat? {
        guard let headHeight, let contentHeight else {
            return nil
        }
        return headHeight + contentHeight
    }

    /// The home indicator's area under the content of a sheet at a drawn
    /// height: none while the area there is another's, such as a keyboard's.
    private var indicatorBelow: CGFloat {
        // Layout rounds the inset it measures to a fraction of a point off
        // the window's.
        guard height != nil, let window = IosSheetWindow.key,
            abs(bottomInset - window.indicator) < 1
        else {
            return 0
        }
        return bottomInset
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

/// The window a sheet comes up over, whose measures are known before the
/// sheet appears: its width, and the height of its home indicator's area.
@MainActor
private struct IosSheetWindow {
    let width: CGFloat
    let indicator: CGFloat

    /// The app's key window. A sheet comes up over it, so finding none is a
    /// bug, which is logged: the sheet then asks for its board's points as
    /// they are.
    static var key: IosSheetWindow? {
        guard let window = UIApplication.shared.keyWindowOfScenes else {
            logger.error("No window is key under a sheet at a drawn height")
            return nil
        }
        return IosSheetWindow(
            width: window.bounds.width,
            indicator: window.safeAreaInsets.bottom
        )
    }
}

/// The detents of a sheet with a `height`, and none of its own for a sheet
/// without one. The system makes a partial-height sheet taller than its
/// detent, by the home indicator's area or, above a keyboard, by a little
/// less, and from iOS 26 draws it in from each side, scaled down to the width
/// left. The detent asks for what makes the sheet drawn as tall as its board,
/// or as its content as `measured`. A drawn height is the same from the
/// moment the sheet appears.
private struct IosSheetDrawnDetents: ViewModifier {
    let height: IosSheetHeight?
    let measured: CGFloat?

    /// How far in from each side the system draws a partial-height sheet,
    /// and how much taller than its detent it makes one above a keyboard:
    /// measured from iOS 26. Before it the sheet is edge to edge, and above
    /// a keyboard as tall as its detent.
    private static var system: (sideInset: CGFloat, aboveKeyboard: CGFloat) {
        if #available(iOS 26, *) {
            (8, 29)
        }
        else {
            (0, 0)
        }
    }

    func body(content: Content) -> some View {
        if let height {
            content.presentationDetents(
                height.orLarge ? [detent(height), .large] : [detent(height)]
            )
        }
        else {
            content
        }
    }

    private func detent(_ height: IosSheetHeight) -> PresentationDetent {
        let points: CGFloat
        switch height.size {
        case .drawn(let drawn):
            points = drawn
        case .ofContent:
            // Nothing is laid out yet to be as tall as.
            guard let measured else {
                return .medium
            }
            points = measured
        }
        guard let window = IosSheetWindow.key else {
            return .height(points)
        }
        let scale = (window.width - 2 * Self.system.sideInset) / window.width
        let added = height.aboveKeyboard ? Self.system.aboveKeyboard : window.indicator
        return .height(points / scale - added)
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
