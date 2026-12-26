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
    private let cancelOff: Bool
    private let height: IosSheetHeight?
    private let content: Content

    @Environment(\.dismiss)
    private var dismiss
    @Environment(\.iosSheetPresentingWindow)
    private var presentingWindow

    /// What the sheet measures as it lays out, which only the detents and
    /// the accessibility box read.
    @State
    private var measures = IosSheetMeasures()
    /// The bug of a presenting window with no width, shown over the sheet.
    @State
    private var failure: DisplayError?

    /// The grabber's size, as UIKit's sheet draws it.
    private static var grabberWidth: CGFloat { 36 }
    private static var grabberHeight: CGFloat { 5 }

    public init(
        _ title: Text,
        end: IosSheetEnd,
        onCancel: (() -> Void)? = nil,
        cancelOff: Bool = false,
        height: IosSheetHeight? = nil,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.end = end
        self.onCancel = onCancel
        self.cancelOff = cancelOff
        self.height = height
        self.content = content()
    }

    public var body: some View {
        let measuresContent =
            if case .ofContent = height?.size { true }
            else { false }
        let presenter = height == nil ? nil : presentingWindow?.geometry
        return VStack(spacing: 0) {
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
            } action: { [measures] measured in
                if measures.headHeight != measured { measures.headHeight = measured }
            }
            shown
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .foregroundStyle(Theme.textPrimary)
        .onGeometryChange(for: CGFloat.self) { proxy in
            proxy.safeAreaInsets.bottom
        } action: { [measures] bottom in
            measures.bottomInset = bottom
        }
        .modifier(
            IosSheetAccessibilityBox(
                drawn: height == nil
                    ? nil : IosSheetIndicator(presenter: presenter, measures: measures)
            )
        )
        .accessibilityElement(children: .contain)
        .accessibilityLabel(title)
        .presentationDragIndicator(.hidden)
        .presentationCornerRadius(ThemeRadius.panel)
        .presentationBackground(Theme.background)
        .failureAlert($failure)
        .modifier(
            IosSheetDrawnDetents(
                height: height,
                presenter: presenter,
                measures: measures,
                failure: $failure
            )
        )
        .countsLayout(countsBody)
    }

    /// The content, in the sheet's own scroll view when the sheet is as tall
    /// as it. That scroll view keeps the top row of the lists in it.
    @ViewBuilder
    private var shown: some View {
        if case .ofContent = height?.size {
            iosSectionScroll(onContentHeight: { [measures] in measures.contentHeight = $0 }) {
                content
            }
            .keepsTopRowOfLists()
        }
        else {
            content
        }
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
                .foregroundStyle(cancelOff ? Theme.textTertiary : Theme.accent)
                .disabled(cancelOff)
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

/// What a sheet measures as it lays out: the bottom inset of its box, the
/// window it attached to when SwiftUI presents it directly, and the heights
/// of its grabber and bar and of the content of a sheet as tall as its
/// content. Only the closures and modifiers that use a measure read it, so
/// a new measure runs no body of the sheet.
@MainActor
@Observable
private final class IosSheetMeasures {
    var bottomInset: CGFloat = 0
    var attachedWindow: IosSheetWindow?
    var headHeight: CGFloat?
    var contentHeight: CGFloat?

    /// The height of everything a sheet as tall as its content shows.
    var measured: CGFloat? {
        guard let headHeight, let contentHeight else {
            return nil
        }
        return headHeight + contentHeight
    }
}

/// VoiceOver frames a sheet at a drawn height by its whole box, as the board
/// does: the home indicator's area included, and a keyboard's not. A sheet
/// with no drawn height (`drawn` nil) adds none.
private struct IosSheetAccessibilityBox: ViewModifier {
    let drawn: IosSheetIndicator?

    func body(content: Content) -> some View {
        content.contentShape(.accessibility, IosSheetBox(below: drawn?.below ?? 0))
    }
}

/// The home indicator under a sheet at a drawn height: that of the
/// `presenter`'s window, or of the window the sheet attached to.
private struct IosSheetIndicator {
    let presenter: IosSheetWindow?
    let measures: IosSheetMeasures

    /// The home indicator's area under the content: none while a keyboard's
    /// inset, which differs from the indicator's, is under it. Layout can
    /// round the indicator's inset by a fraction of a point.
    @MainActor
    var below: CGFloat {
        guard let indicator = (presenter ?? measures.attachedWindow)?.indicator
        else { return 0 }
        return abs(measures.bottomInset - indicator) < 1 ? indicator : 0
    }
}

/// The width and home indicator inset of the window that contains a sheet.
struct IosSheetWindow: Equatable {
    let width: CGFloat
    let indicator: CGFloat

    /// The window's geometry, or `nil` for a window with no width, which
    /// has no geometry to fit a sheet to.
    @MainActor
    init?(_ window: UIWindow) {
        guard window.bounds.width > 0 else { return nil }
        width = window.bounds.width
        indicator = window.safeAreaInsets.bottom
    }
}

/// A sheet presented directly by SwiftUI can measure its own window once it
/// attaches. The app's presenters supply that geometry before it appears. A
/// window with no width is a bug, which the reader reports and gives the
/// sheet to show (`failure`).
private struct IosSheetWindowReader: UIViewRepresentable {
    let measures: IosSheetMeasures
    @Binding
    var failure: DisplayError?

    @Environment(BugReports.self)
    private var bugReports

    func makeUIView(context _: Context) -> Reader {
        Reader()
    }

    func updateUIView(_ view: Reader, context _: Context) {
        view.measure = { [measures] in measures.attachedWindow = $0 }
        view.reportNoWidth = { [bugReports] in
            failure = DisplayError(
                logger.reportBug(
                    operation: "measure the window presenting a sheet",
                    detail: "the window has no width",
                    to: bugReports
                )
            )
        }
        view.publishWindow()
    }

    final class Reader: UIView {
        var measure: ((IosSheetWindow) -> Void)?
        /// Reports a window with no width once: the sheet then keeps the
        /// detents it had.
        var reportNoWidth: (() -> Void)?
        private var published: IosSheetWindow?
        private var reported = false

        override func didMoveToWindow() {
            super.didMoveToWindow()
            publishWindow()
        }

        override func safeAreaInsetsDidChange() {
            super.safeAreaInsetsDidChange()
            publishWindow()
        }

        func publishWindow() {
            // SwiftUI can update the reader before UIKit attaches the sheet.
            Task { @MainActor [weak self] in
                guard let self, let window, let measure else { return }
                guard let geometry = IosSheetWindow(window) else {
                    if !reported {
                        reported = true
                        reportNoWidth?()
                    }
                    return
                }
                guard geometry != published else { return }
                published = geometry
                measure(geometry)
            }
        }
    }
}

/// The detents of a sheet with a `height`, and none of its own for a sheet
/// without one. The system makes a partial-height sheet taller than its
/// detent, by the home indicator's area or, above a keyboard, by a little
/// less, and from iOS 26 draws it in from each side, scaled down to the width
/// left. The detent asks for what makes the sheet drawn as tall as its board,
/// or as its content as `measures` measured it.
private struct IosSheetDrawnDetents: ViewModifier {
    let height: IosSheetHeight?
    let presenter: IosSheetWindow?
    let measures: IosSheetMeasures
    @Binding
    var failure: DisplayError?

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
            // The presenter can attach after SwiftUI first builds the sheet.
            // Keep the content mounted so its fields keep their focus.
            content.presentationDetents(detents(height, in: presenter ?? measures.attachedWindow))
                .background {
                    if presenter == nil {
                        IosSheetWindowReader(measures: measures, failure: $failure)
                            .allowsHitTesting(false)
                            .accessibilityHidden(true)
                    }
                }
        }
        else {
            content
        }
    }

    private func detents(_ height: IosSheetHeight, in window: IosSheetWindow?)
        -> Set<PresentationDetent>
    {
        let fitted = detent(height, in: window)
        return height.orLarge ? [fitted, .large] : [fitted]
    }

    private func detent(_ height: IosSheetHeight, in window: IosSheetWindow?) -> PresentationDetent
    {
        let points: CGFloat
        switch height.size {
        case .drawn(let drawn):
            points = drawn
        case .ofContent:
            // Nothing is laid out yet to be as tall as.
            guard let measured = measures.measured else {
                return .medium
            }
            points = measured
        }
        guard let window else { return .medium }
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
