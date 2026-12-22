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
        /// Room around the face, for its shadow: what `ShadowedFace` needs to
        /// draw it.
        public static let shadowRoom = ShadowedFace.shadowRoom(
            blur: shadowBlur,
            offset: shadowOffset
        )
        /// The gap between the anchor and the arrow's tip.
        static let gap: CGFloat = 2
    }

    /// Where a popover sits and where its arrow points, which change as the
    /// content grows and the popover moves to stay on the screen.
    @MainActor
    @Observable
    final class MacPopoverModel {
        /// The side of the popover that carries the arrow.
        var arrowSide: Edge
        /// How far the arrow's centre is from the middle of that side, right
        /// or down: zero unless a screen edge keeps the popover from
        /// centring on its anchor.
        var arrowShift: CGFloat = 0
        /// What the popover shows, drawn again when the view that opened it
        /// has new state to show.
        var content: AnyView

        init(arrowSide: Edge, content: AnyView) {
            self.arrowSide = arrowSide
            self.content = content
        }
    }

    /// The popover's outline: a rounded rectangle with an arrow on one side.
    struct MacPopoverOutline: Shape {
        let arrowSide: Edge
        let arrowShift: CGFloat

        func path(in rect: CGRect) -> Path {
            let length = MacPopoverMetrics.arrowLength
            let half = MacPopoverMetrics.arrowWidth / 2
            var body = rect
            switch arrowSide {
            case .top:
                body.origin.y += length
                body.size.height -= length
            case .bottom: body.size.height -= length
            case .leading:
                body.origin.x += length
                body.size.width -= length
            case .trailing: body.size.width -= length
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
            case .leading:
                let y = rect.midY + arrowShift
                arrow.move(to: CGPoint(x: body.minX + 1, y: y - half))
                arrow.addLine(to: CGPoint(x: rect.minX, y: y))
                arrow.addLine(to: CGPoint(x: body.minX + 1, y: y + half))
            case .trailing:
                let y = rect.midY + arrowShift
                arrow.move(to: CGPoint(x: body.maxX - 1, y: y - half))
                arrow.addLine(to: CGPoint(x: rect.maxX, y: y))
                arrow.addLine(to: CGPoint(x: body.maxX - 1, y: y + half))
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

    /// The room for the arrow beside a popover's content. This and the
    /// backdrop read where the arrow is and the face does not, so an arrow that
    /// moves along its side or to the other side runs the face no second time.
    private struct MacPopoverArrowRoom: ViewModifier {
        let model: MacPopoverModel

        func body(content: Content) -> some View {
            content.padding(
                Edge.Set(model.arrowSide),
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
            // The body's shadow below it, rasterized with its face
            // (`ShadowedFace`), the hairline outside the face as the board's
            // `0 0 0 1px` ring is, then the face with its arrow over the
            // hairline's inner half.
            ZStack {
                ShadowedFace(
                    cornerRadius: MacPopoverMetrics.cornerRadius,
                    blur: MacPopoverMetrics.shadowBlur,
                    offset: MacPopoverMetrics.shadowOffset
                )
                .padding(
                    Edge.Set(model.arrowSide),
                    MacPopoverMetrics.arrowLength
                )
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

        let arrowSide: Edge
        let arrowShift: CGFloat
        let content: Content

        /// `arrowShift` is how far the arrow's centre is from the middle of
        /// its side, right or down.
        public init(
            arrowSide: Edge = .top,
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

    /// AppKit objects that follow their presenting view's lifetime.
    @MainActor
    private final class MacPopoverPresentation {
        let anchor = MacMenuAnchor()
        var session: MacPopoverSession?
    }

    /// What presents a bae popover from a view while `isPresented`: the
    /// stand-in for SwiftUI's `popover`, which macOS draws in a system
    /// colour. The panel installs the hosting window's dependencies and appearance.
    private struct MacPopover<Popover: View>: ViewModifier {
        @Binding
        var isPresented: Bool
        let arrowEdge: Edge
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
            let shown = isPresented ? self.shown() : nil
            if let shown {
                presentation.session?
                    .update(shown, environment: hostedEnvironment)
            }
            return
                content
                .background(MacMenuAnchorView(anchor: presentation.anchor))
                .onChange(of: isPresented, initial: true) {
                    if let shown {
                        present(shown)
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

        private func present(_ content: AnyView) {
            guard isPresented, presentation.session == nil else { return }
            guard let window = presentation.anchor.window else {
                let error = logger.reportBug(
                    operation: "Open a popover",
                    detail: "The popover's anchor has no window",
                    to: bugReports
                )
                isPresented = false
                if let details = DisplayError(error)
                    .flatMap(ErrorDetails.init(error:))
                {
                    showErrorDetails(details)
                }
                return
            }
            let presented = $isPresented
            presentation.session = MacPopoverSession(
                content: content,
                environment: hostedEnvironment,
                over: window,
                anchor: presentation.anchor,
                edge: arrowEdge,
                takesKeyboard: takesKeyboard
            ) { [weak presentation] in
                presentation?.session = nil
                presented.wrappedValue = false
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
            arrowEdge: Edge = .bottom,
            takesKeyboard: Bool = true,
            @ViewBuilder content: @escaping () -> Content
        ) -> some View {
            modifier(
                MacPopover(
                    isPresented: isPresented,
                    arrowEdge: arrowEdge,
                    takesKeyboard: takesKeyboard,
                    popover: content
                )
            )
        }
    }
#endif
