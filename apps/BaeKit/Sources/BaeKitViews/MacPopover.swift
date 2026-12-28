import BaeKit

#if canImport(AppKit)
    import OSLog
    import SwiftUI

    private let logger = Logger.bae("MacPopover")

    /// Sizes of a bae popover, from the design system's `MacPopover`: a
    /// face 10 points rounded, its arrow 14 wide and 7 long.
    public enum MacPopoverMetrics {
        static let cornerRadius: CGFloat = 10
        static let arrowWidth: CGFloat = 14
        public static let arrowLength: CGFloat = 7
        /// The board's shadow, 0 10px 30px: a blur of 30 and 10 points down.
        static let shadowBlur: CGFloat = 30
        static let shadowOffset: CGFloat = 10
        /// Room around the face, for its shadow.
        public static let shadowRoom = ShadowedFace.shadowRoom(
            blur: shadowBlur,
            offset: shadowOffset
        )
        /// The gap between the anchor and the arrow's tip, which puts the
        /// face's body `space-related` from the anchor, as the boards hang a
        /// popover from a control.
        static let gap: CGFloat = ThemeSpace.related - arrowLength
    }

    /// Where a popover sits and where its arrow points, which change as the
    /// content grows and the popover moves to stay on the screen.
    @MainActor
    @Observable
    final class MacPopoverModel {
        /// The side of the popover that carries the arrow.
        var arrowSide: VerticalEdge
        /// How far right of the middle of that side, on the screen, the
        /// arrow's centre is: zero unless a screen edge keeps the popover
        /// from centring on its anchor.
        var arrowShift: CGFloat = 0
        /// What the popover shows, drawn again when the view that opened it
        /// has new state to show.
        var content: AnyView

        init(arrowSide: VerticalEdge, content: AnyView) {
            self.arrowSide = arrowSide
            self.content = content
        }
    }

    /// The popover's outline: a rounded rectangle with an arrow on its top or
    /// bottom.
    struct MacPopoverOutline: Shape {
        let arrowSide: VerticalEdge
        let arrowShift: CGFloat

        /// `arrowShift` is a distance on the screen, so the outline doesn't
        /// mirror from right to left.
        var layoutDirectionBehavior: LayoutDirectionBehavior { .fixed }

        func path(in rect: CGRect) -> Path {
            let length = MacPopoverMetrics.arrowLength
            let half = MacPopoverMetrics.arrowWidth / 2
            var body = rect
            switch arrowSide {
            case .top:
                body.origin.y += length
                body.size.height -= length
            case .bottom: body.size.height -= length
            }
            let rounded = Path(
                roundedRect: body,
                cornerRadius: MacPopoverMetrics.cornerRadius,
                style: .continuous
            )
            var arrow = Path()
            switch arrowSide {
            case .top:
                let x = rect.midX + arrowShift
                arrow.move(to: CGPoint(x: x - half, y: body.minY + 1))
                arrow.addLine(to: CGPoint(x: x, y: rect.minY))
                arrow.addLine(to: CGPoint(x: x + half, y: body.minY + 1))
            case .bottom:
                let x = rect.midX + arrowShift
                arrow.move(to: CGPoint(x: x - half, y: body.maxY - 1))
                arrow.addLine(to: CGPoint(x: x, y: rect.maxY))
                arrow.addLine(to: CGPoint(x: x + half, y: body.maxY - 1))
            }
            arrow.closeSubpath()
            return rounded.union(arrow)
        }
    }

    /// A popover's face: bae's raised colour with a hairline edge and an
    /// arrow, around the content.
    struct MacPopoverFace: View {
        @CountsBody(MacPopoverFace.self)
        private var countsBody

        let model: MacPopoverModel

        var body: some View {
            model.content
                .clipShape(
                    RoundedRectangle(
                        cornerRadius: MacPopoverMetrics.cornerRadius,
                        style: .continuous
                    )
                )
                .modifier(MacPopoverArrowRoom(model: model))
                .background { MacPopoverBackdrop(model: model) }
                .padding(MacPopoverMetrics.shadowRoom)
                .countsLayout(countsBody)
        }
    }

    /// The room for the arrow beside a popover's content and beside its shadow.
    /// This and the backdrop read where the arrow is and the face does not, so
    /// an arrow that moves along its side or to the other side runs the face no
    /// second time.
    private struct MacPopoverArrowRoom: ViewModifier {
        let model: MacPopoverModel

        func body(content: Content) -> some View {
            content.padding(
                model.arrowSide == .top ? .top : .bottom,
                MacPopoverMetrics.arrowLength
            )
        }
    }

    /// What a popover's face draws behind its content.
    private struct MacPopoverBackdrop: View {
        @CountsBody(MacPopoverBackdrop.self)
        private var countsBody

        let model: MacPopoverModel

        var body: some View {
            let outline = MacPopoverOutline(
                arrowSide: model.arrowSide,
                arrowShift: model.arrowShift
            )
            // The body's face with its shadow below it, the hairline outside
            // the face as the board's `0 0 0 1px` ring is, then the face with
            // its arrow over the hairline's inner half.
            ZStack {
                ShadowedFace(
                    cornerRadius: MacPopoverMetrics.cornerRadius,
                    blur: MacPopoverMetrics.shadowBlur,
                    offset: MacPopoverMetrics.shadowOffset
                )
                .modifier(MacPopoverArrowRoom(model: model))
                outline.stroke(Theme.hairline, lineWidth: 2)
                outline.fill(Theme.surfaceElevated)
            }
            .countsLayout(countsBody)
        }
    }
#endif

#if canImport(AppKit)
    /// A popover's face drawn in place, for captures and shots; the app's
    /// popovers draw it in a panel.
    public struct MacPopoverInPlace<Content: View>: View {
        @CountsBody(MacPopoverInPlace.self)
        private var countsBody

        let arrowSide: VerticalEdge
        let arrowShift: CGFloat
        let content: Content

        /// `arrowShift` is how far right of the middle of its side, on the
        /// screen, the arrow's centre is.
        public init(
            arrowSide: VerticalEdge = .top,
            arrowShift: CGFloat = 0,
            @ViewBuilder content: () -> Content
        ) {
            self.arrowSide = arrowSide
            self.arrowShift = arrowShift
            self.content = content()
        }

        public var body: some View {
            let model = MacPopoverModel(
                arrowSide: arrowSide,
                content: AnyView(content)
            )
            model.arrowShift = arrowShift
            return MacPopoverFace(model: model).countsLayout(countsBody)
        }
    }

    /// Where a popover's modifier gets the binding to whether it is open. A
    /// `DynamicProperty`, so that SwiftUI updates a binding kept in one.
    private protocol MacPopoverBinding: DynamicProperty {
        @MainActor
        var isPresented: Binding<Bool> { get }
    }

    /// The binding that the presenting view gave.
    private struct GivenPopoverBinding: MacPopoverBinding {
        @Binding
        var value: Bool

        var isPresented: Binding<Bool> { $value }
    }

    /// A binding that the modifier makes in its own body.
    private struct ReadPopoverBinding: MacPopoverBinding {
        let read: @MainActor () -> Binding<Bool>

        var isPresented: Binding<Bool> { read() }
    }

    /// AppKit objects that follow their presenting view's lifetime.
    @MainActor
    private final class MacPopoverPresentation {
        let anchor = WindowAnchor()
        var session: MacPopoverSession?
    }

    /// What presents a bae popover from a view while `isPresented`: the
    /// stand-in for SwiftUI's `popover`, which macOS draws in a system
    /// colour. The panel installs the hosting window's dependencies and appearance.
    private struct MacPopover<
        Source: MacPopoverBinding,
        Popover: View
    >: ViewModifier {
        let source: Source
        let arrowEdge: VerticalEdge
        let takesKeyboard: Bool
        let popover: () -> Popover

        @Environment(\.hostedEnvironment)
        private var hostedEnvironment
        @Environment(\.locale)
        private var locale
        @Environment(\.clockNow)
        private var clockNow
        @Environment(\.debounceClock)
        private var debounceClock
        @Environment(BugReports.self)
        private var bugReports: BugReports?
        private var hostedWork = HostedWork()
        @State
        private var presentation = MacPopoverPresentation()
        private var showErrorDetails = ErrorDetailsOpener()

        func body(content: Content) -> some View {
            let isPresented = source.isPresented
            let shown = isPresented.wrappedValue ? self.shown() : nil
            if let shown {
                presentation.session?
                    .update(shown, environment: hostedEnvironment)
            }
            return
                content
                .anchoring(presentation.anchor)
                .onChange(of: isPresented.wrappedValue, initial: true) {
                    if let shown {
                        present(shown, isPresented: isPresented)
                    }
                    else {
                        presentation.session?.close()
                    }
                }
                .onDisappear { presentation.session?.close() }
                .errorDetailsAlert(showErrorDetails.presented)
        }

        private func shown() -> AnyView {
            let content = popover()
                .environment(\.locale, locale)
                .environment(\.clockNow, clockNow)
                .environment(\.debounceClock, debounceClock)
            return hostedWork.install(on: AnyView(content))
        }

        private func present(
            _ content: AnyView,
            isPresented: Binding<Bool>
        ) {
            guard isPresented.wrappedValue, presentation.session == nil else {
                return
            }
            guard let window = presentation.anchor.window else {
                let error = logger.reportBug(
                    operation: "Open a popover",
                    detail: "The popover's anchor has no window",
                    to: bugReports
                )
                isPresented.wrappedValue = false
                if let details = DisplayError(error)
                    .flatMap(ErrorDetails.init(error:))
                {
                    showErrorDetails(details)
                }
                return
            }
            presentation.session = MacPopoverSession(
                content: content,
                environment: hostedEnvironment,
                over: window,
                anchor: presentation.anchor,
                edge: arrowEdge,
                takesKeyboard: takesKeyboard
            ) { [weak presentation] in
                presentation?.session = nil
                isPresented.wrappedValue = false
            }
        }
    }

    extension View {
        /// bae's popover, in bae's colours with macOS's shape and arrow, open
        /// on `arrowEdge` of this view while `isPresented`. A popover that
        /// opens on hover leaves the keyboard where it is, with
        /// `takesKeyboard` false.
        public func macPopover<Content: View>(
            isPresented: Binding<Bool>,
            arrowEdge: VerticalEdge = .bottom,
            takesKeyboard: Bool = true,
            @ViewBuilder content: @escaping () -> Content
        ) -> some View {
            modifier(
                MacPopover(
                    source: GivenPopoverBinding(value: isPresented),
                    arrowEdge: arrowEdge,
                    takesKeyboard: takesKeyboard,
                    popover: content
                )
            )
        }

        /// The popover, with the binding to whether it is open made in the
        /// modifier's body. A view that keeps that in an `@Observable` object
        /// reads it in its own body only where it shows something by it: a
        /// binding made in the view's body would read it there on each draw.
        public func macPopover<Content: View>(
            readingPresentation: @escaping @MainActor () -> Binding<Bool>,
            arrowEdge: VerticalEdge = .bottom,
            takesKeyboard: Bool = true,
            @ViewBuilder content: @escaping () -> Content
        ) -> some View {
            modifier(
                MacPopover(
                    source: ReadPopoverBinding(read: readingPresentation),
                    arrowEdge: arrowEdge,
                    takesKeyboard: takesKeyboard,
                    popover: content
                )
            )
        }
    }
#endif
