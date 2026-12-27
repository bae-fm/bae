import BaeKit

#if canImport(AppKit)
    import OSLog
    import SwiftUI

    private let popUpLog = Logger.bae("popup")

    /// The tone and accent the menu is drawn in, taken from where it opens.
    private struct MenuAppearance: ViewModifier {
        @Binding
        var appearance: HostedAppearance

        @Environment(\.surfaceTone)
        private var tone
        @Environment(\.accentChoice)
        private var accent

        func body(content: Content) -> some View {
            content.onChange(of: tone, initial: true) {
                appearance = HostedAppearance(tone: tone, accent: accent)
            }
            .onChange(of: accent) {
                appearance = HostedAppearance(tone: tone, accent: accent)
            }
        }
    }

    extension View {
        fileprivate func tracksMenuAppearance(
            _ appearance: Binding<HostedAppearance>
        ) -> some View {
            modifier(MenuAppearance(appearance: appearance))
        }
    }

    /// Reports a bug that keeps a menu from opening, and returns what its
    /// alert states.
    @MainActor
    private func menuFailure(
        operation: StaticString,
        detail: AppBug,
        to bugReports: BugReports?
    ) -> ErrorDetails? {
        let error = popUpLog.reportBug(
            operation: operation,
            detail: detail,
            to: bugReports
        )
        return DisplayError(error).flatMap(ErrorDetails.init(error:))
    }

    extension View {
        /// Shows why a menu could not open, while `failure` is set.
        fileprivate func menuFailureAlert(_ failure: Binding<ErrorDetails?>)
            -> some View
        {
            macAlert(item: failure) { $0.alert(statesFailure: true) }
        }
    }

    extension EnvironmentValues {
        /// The view the pop-ups inside it open their menus under, set by
        /// `popUpMenusOpenUnder()`; `nil` opens a pop-up's menu over it.
        @Entry
        var popUpMenuAnchor: WindowAnchor?
    }

    /// Marks the view as the one its pop-ups open their menus under.
    private struct PopUpMenusOpenUnder: ViewModifier {
        @State
        private var anchor = WindowAnchor()

        func body(content: Content) -> some View {
            content
                .environment(\.popUpMenuAnchor, anchor)
                .anchoring(anchor)
        }
    }

    extension EnvironmentValues {
        /// What the pop-ups inside ask at a press, set by
        /// `keepsPopUpMenusClosed(_:)`.
        @Entry
        fileprivate var popUpMenuHold: PopUpMenuHold?
    }

    /// Whether pop-ups keep their menus closed. The environment passes the
    /// same object on as the answer changes, so no pop-up's body runs for a
    /// change that it doesn't show.
    @MainActor
    private final class PopUpMenuHold {
        var closed = false
    }

    /// Passes the pop-ups inside a hold that answers `closed`.
    private struct KeepsPopUpMenusClosed: ViewModifier {
        let closed: Bool
        @State
        private var hold = PopUpMenuHold()

        func body(content: Content) -> some View {
            content
                .environment(\.popUpMenuHold, hold)
                .onChange(of: closed, initial: true) { hold.closed = closed }
        }
    }

    extension View {
        /// While `closed`, no press opens the menu of a pop-up inside the
        /// view, from the pointer, the keys or a screen reader. Each pop-up
        /// looks and reads as it does otherwise.
        public func keepsPopUpMenusClosed(_ closed: Bool) -> some View {
            modifier(KeepsPopUpMenusClosed(closed: closed))
        }

        /// Opens the menu of each pop-up inside the view under the view,
        /// their trailing edges together, as a field opens the menu
        /// of the pop-up at its end, where a pop-up alone opens its menu
        /// over itself.
        public func popUpMenusOpenUnder() -> some View {
            modifier(PopUpMenusOpenUnder())
        }
    }

    /// What a `MacButton` with a menu draws: the button of its kind, and bae's
    /// menu opening under it.
    struct MacMenuOpener<Label: View>: View {
        @CountsBody(MacMenuOpener.self)
        private var countsBody

        let kind: MacButtonKind
        let tinted: Bool
        let content: () -> [MacMenuEntry]
        /// True while the menu is open, for a caller that draws the button
        /// differently then.
        let isOpen: Binding<Bool>?
        /// Given each menu as it opens.
        let opened: (MacMenuHandle) -> Void
        let label: Label

        @State
        private var presentation = MacMenuPresentation()
        @State
        private var appearance = HostedAppearance(
            tone: .standard,
            accent: .standard
        )
        @Environment(\.layoutDirection)
        private var layoutDirection
        @Environment(\.debounceClock)
        private var clock
        private var hostedWork = HostedWork()

        init(
            kind: MacButtonKind,
            tinted: Bool,
            content: @escaping () -> [MacMenuEntry],
            isOpen: Binding<Bool>?,
            opened: @escaping (MacMenuHandle) -> Void,
            label: Label
        ) {
            self.kind = kind
            self.tinted = tinted
            self.content = content
            self.isOpen = isOpen
            self.opened = opened
            self.label = label
        }

        var body: some View {
            Button(action: open) { label }
                .macButtonStyle(kind, tinted: tinted)
                .anchoring(presentation.anchor)
                .tracksMenuAppearance($appearance)
                .readAsMenuButton(presentation: presentation, press: open) {
                    $0.accessibilityLabel { _ in label }
                }
                .onDisappear { presentation.session?.close(.buttonLeft) }
                .countsLayout(countsBody)
        }

        private func open() {
            let anchor = presentation.anchor
            guard let window = anchor.window, let frame = anchor.screenFrame
            else { return }
            presentation.session = MacMenuSession.present(
                content(),
                over: window,
                placement: .below(anchor: frame),
                origin: MacMenuOrigin(
                    appearance: appearance,
                    layoutDirection: layoutDirection,
                    clock: clock,
                    hosting: hostedWork.install
                ),
                kind: .menu
            ) { [weak presentation, isOpen] in
                presentation?.session = nil
                isOpen?.wrappedValue = false
            }
            if let session = presentation.session {
                isOpen?.wrappedValue = true
                opened(MacMenuHandle(session))
            }
        }
    }

    /// One run of a view's body, equal to no other run. The options of a
    /// pop-up have closures, which no comparison tells apart, so
    /// `onChange(of:)` takes the run in their place.
    private final class BodyRun: Equatable {
        static func == (first: BodyRun, second: BodyRun) -> Bool {
            first === second
        }
    }

    /// bae's pop-up button: the chosen value, then a round button in the
    /// control fill holding the up-and-down chevron. It opens a menu over
    /// itself with the chosen option on its line and checked.
    public struct MacPopUpButton<Value: Hashable>: View {
        @CountsBody(MacPopUpButton.self)
        private var countsBody

        let label: Text
        private let readSelection: () -> Value
        private var selection: Value { readSelection() }
        let select: (Value) -> Void
        let options: [MacPopUpEntry<Value>]
        /// What the closed pop-up says while no option is chosen.
        let placeholder: String
        /// Told that the menu opened (true) or closed (false), for a caller
        /// that reads what the menu lists while the menu is open.
        let onOpenChange: ((Bool) -> Void)?
        /// `.sources` when the options are the sources a field's value can
        /// come from, and `.popUp` otherwise.
        let kind: MacMenuKind

        @State
        private var presentation = MacMenuPresentation()
        @Environment(\.popUpMenuAnchor)
        private var openUnder
        @Environment(\.popUpMenuHold)
        private var hold
        @Environment(\.layoutDirection)
        private var layoutDirection
        @Environment(\.debounceClock)
        private var clock
        @Environment(BugReports.self)
        private var bugReports
        /// Why the menu didn't open, until the person dismisses it.
        @State
        private var openFailure: ErrorDetails?
        @State
        private var appearance = HostedAppearance(
            tone: .standard,
            accent: .standard
        )
        private var hostedWork = HostedWork()

        public init(
            _ title: LocalizedStringKey,
            selection: Value,
            select: @escaping (Value) -> Void,
            @MacPopUpBuilder<Value> options: () -> [MacPopUpEntry<Value>]
        ) {
            self.init(
                label: Text(title),
                selection: selection,
                select: select,
                options: options
            )
        }

        public init(
            _ title: LocalizedStringKey,
            selection: Binding<Value>,
            @MacPopUpBuilder<Value> options: () -> [MacPopUpEntry<Value>]
        ) {
            self.init(
                label: Text(title),
                selection: selection,
                options: options
            )
        }

        public init(
            label: Text,
            selection: Binding<Value>,
            @MacPopUpBuilder<Value> options: () -> [MacPopUpEntry<Value>]
        ) {
            self.init(
                label: label,
                readSelection: { selection.wrappedValue },
                select: { selection.wrappedValue = $0 },
                placeholder: "",
                onOpenChange: nil,
                kind: .popUp,
                options: options()
            )
        }

        /// A pop-up whose name VoiceOver reads is a text of the caller's
        /// making, such as one from another string table.
        public init(
            label: Text,
            selection: Value,
            select: @escaping (Value) -> Void,
            placeholder: String = "",
            onOpenChange: ((Bool) -> Void)? = nil,
            listsSources: Bool = false,
            @MacPopUpBuilder<Value> options: () -> [MacPopUpEntry<Value>]
        ) {
            self.init(
                label: label,
                readSelection: { selection },
                select: select,
                placeholder: placeholder,
                onOpenChange: onOpenChange,
                kind: listsSources ? .sources : .popUp,
                options: options()
            )
        }

        private init(
            label: Text,
            readSelection: @escaping () -> Value,
            select: @escaping (Value) -> Void,
            placeholder: String,
            onOpenChange: ((Bool) -> Void)?,
            kind: MacMenuKind,
            options: [MacPopUpEntry<Value>]
        ) {
            self.label = label
            self.readSelection = readSelection
            self.select = select
            self.placeholder = placeholder
            self.onOpenChange = onOpenChange
            self.kind = kind
            self.options = options
        }

        private var chosenTitle: String {
            for case .option(let option) in options
            where option.value == selection {
                return option.closedTitle ?? option.title
            }
            return placeholder
        }

        public var body: some View {
            button
                // The open menu takes this body's options, and what choosing
                // one does, once the body has run: the body would observe
                // the menu it changed, and so run again without end.
                .onChange(of: BodyRun()) {
                    presentation.session?.update(menu.entries)
                }
                .onDisappear { presentation.session?.close(.buttonLeft) }
                .countsLayout(countsBody)
        }

        private var menu: MacMenu<Value> {
            MacMenu(options, selection: selection, select: select)
        }

        private var button: some View {
            let press = { if hold?.closed != true { open() } }
            return Button(action: press) {
                HStack(spacing: ThemeSpace.related) {
                    Text(verbatim: chosenTitle)
                        .themeText(.body)
                        .foregroundStyle(Theme.textPrimary)
                        .lineLimit(1)
                    Image(systemName: "chevron.up.chevron.down")
                        .themeIcon(.badge)
                        .foregroundStyle(Theme.textPrimary)
                        .frame(width: 22, height: 22)
                        .background(Theme.tile, in: Circle())
                }
                .frame(height: 24)
                .contentShape(Rectangle())
            }
            .buttonStyle(.accentPlain)
            .anchoring(presentation.anchor)
            .tracksMenuAppearance($appearance)
            .menuFailureAlert($openFailure)
            .readAsMenuButton(presentation: presentation, press: press) {
                $0.accessibilityLabel { _ in label }
                    .accessibilityValue(Text(verbatim: chosenTitle))
            }
        }

        /// Reports a bug that keeps the menu from opening, and shows it.
        private func failToOpen(_ detail: AppBug) {
            openFailure = menuFailure(
                operation: "Open a pop-up's menu",
                detail: detail,
                to: bugReports
            )
        }

        private func open() {
            let anchor = presentation.anchor
            guard let window = anchor.window, let frame = anchor.screenFrame
            else {
                failToOpen("The pop-up has no window to open its menu over")
                return
            }
            let menu = menu
            let placement: MacMenuPlacement
            if let openUnder {
                guard let under = openUnder.screenFrame else {
                    failToOpen(
                        "The pop-up's field has no frame on screen to open its menu under"
                    )
                    return
                }
                placement = .underTrailing(anchor: under)
            }
            else {
                placement = .over(anchor: frame, chosen: menu.chosen)
            }
            presentation.session = MacMenuSession.present(
                menu.entries,
                over: window,
                placement: placement,
                origin: MacMenuOrigin(
                    appearance: appearance,
                    layoutDirection: layoutDirection,
                    clock: clock,
                    hosting: hostedWork.install
                ),
                kind: kind
            ) { [weak presentation, onOpenChange] in
                presentation?.session = nil
                onOpenChange?(false)
            }
            if presentation.session != nil {
                onOpenChange?(true)
            }
        }
    }

    /// The view over a region that takes a right click (or a control click)
    /// and nothing else: every other event goes through to what is below.
    final class ContextClickView: NSView {
        var onClick: ((NSPoint) -> Void)?

        override func hitTest(_ point: NSPoint) -> NSView? {
            guard let event = NSApp.currentEvent else { return nil }
            let isContextClick =
                event.type == .rightMouseDown
                || (event.type == .leftMouseDown
                    && event.modifierFlags.contains(.control))
            return isContextClick ? super.hitTest(point) : nil
        }

        override func rightMouseDown(with event: NSEvent) {
            onClick?(event.screenPoint)
        }

        override func mouseDown(with event: NSEvent) {
            onClick?(event.screenPoint)
        }
    }

    private struct ContextClickRepresentable: NSViewRepresentable {
        /// Records where the view is, for a menu that no click opens.
        let anchor: WindowAnchor
        let onClick: (NSWindow, NSPoint) -> Void

        func makeNSView(context: Context) -> NSView {
            let view = ContextClickView()
            view.onClick = { [weak view] point in
                guard let window = view?.window else { return }
                onClick(window, point)
            }
            anchor.record(view)
            return view
        }

        func updateNSView(_ view: NSView, context: Context) {
            (view as? ContextClickView)?.onClick = { [weak view] point in
                guard let window = view?.window else { return }
                onClick(window, point)
            }
            anchor.record(view)
        }
    }

    private struct MacContextMenu: ViewModifier {
        let entries: () -> [MacMenuEntry]

        @State
        private var appearance = HostedAppearance(
            tone: .standard,
            accent: .standard
        )
        @State
        private var anchor = WindowAnchor()
        /// Why the menu could not open, which an alert shows while set.
        @State
        private var openFailure: ErrorDetails?
        @Environment(BugReports.self)
        private var bugReports: BugReports?
        @Environment(\.layoutDirection)
        private var layoutDirection
        @Environment(\.debounceClock)
        private var clock
        private var hostedWork = HostedWork()

        func body(content: Content) -> some View {
            content
                // A screen reader's command for a menu comes with no pointer,
                // so the menu opens under the view.
                .accessibilityAction(.showMenu) {
                    guard let window = anchor.window,
                        let frame = anchor.screenFrame
                    else {
                        openFailure = menuFailure(
                            operation: "Open a context menu",
                            detail:
                                "The view has no window to open its menu over",
                            to: bugReports
                        )
                        return
                    }
                    open(over: window, placement: .below(anchor: frame))
                }
                .overlay(
                    ContextClickRepresentable(anchor: anchor) { window, point in
                        open(over: window, placement: .at(point))
                    }
                )
                .tracksMenuAppearance($appearance)
                // The view the alert is attached to exists only while there
                // is a failure, so a region with none gets no more views.
                .background {
                    if openFailure != nil {
                        Color.clear
                            .frame(width: 0, height: 0)
                            .menuFailureAlert($openFailure)
                    }
                }
        }

        private func open(over window: NSWindow, placement: MacMenuPlacement) {
            MacMenuSession.present(
                entries(),
                over: window,
                placement: placement,
                origin: MacMenuOrigin(
                    appearance: appearance,
                    layoutDirection: layoutDirection,
                    clock: clock,
                    hosting: hostedWork.install
                ),
                kind: .menu
            )
        }
    }

    extension View {
        /// bae's menu at the point of a right click on this view, and under
        /// this view for a screen reader's command for a menu.
        public func macContextMenu(
            @MacMenuBuilder _ content: @escaping () -> [MacMenuEntry]
        ) -> some View {
            modifier(MacContextMenu(entries: content))
        }
    }
#endif

#if canImport(AppKit)
    /// Where a menu opened by AppKit code appears.
    public enum MacMenuAnchoring {
        /// Under a view, their leading edges together.
        case below(NSView)
        /// Its top leading corner where the click `event` happened, as a
        /// context menu opens.
        case atClick(NSEvent)
    }

    /// An open menu, which its opener can change or close.
    @MainActor
    public final class MacMenuHandle {
        private let session: MacMenuSession

        fileprivate init(_ session: MacMenuSession) {
            self.session = session
        }

        /// Whether the menu is still open.
        public var isOpen: Bool { session.isOpen }

        /// Shows `entries` in place of the menu's lines while it is open.
        public func update(_ entries: [MacMenuEntry]) {
            session.update(entries)
        }

        public func close() {
            session.close(.byOpener)
        }
    }

    /// bae's menu for code that draws with AppKit: a table's right click, a
    /// view that pops a menu up.
    @MainActor
    public enum MacMenus {
        /// Opens `entries` over `window`, drawn in `appearance`'s tone and
        /// accent and in `layoutDirection`, or does nothing when there are
        /// none.
        @discardableResult
        public static func present(
            _ entries: [MacMenuEntry],
            over window: NSWindow,
            at anchoring: MacMenuAnchoring,
            appearance: HostedAppearance,
            layoutDirection: LayoutDirection
        ) -> MacMenuHandle? {
            let placement: MacMenuPlacement
            switch anchoring {
            case .below(let view):
                guard let viewWindow = view.window else { return nil }
                placement = .below(
                    anchor: viewWindow.convertToScreen(
                        view.convert(view.bounds, to: nil)
                    )
                )
            case .atClick(let event):
                placement = .at(event.screenPoint)
            }
            return
                MacMenuSession.present(
                    entries,
                    over: window,
                    placement: placement,
                    origin: MacMenuOrigin(
                        appearance: appearance,
                        layoutDirection: layoutDirection,
                        clock: DebounceClock(ContinuousClock()),
                        hosting: { $0 }
                    ),
                    kind: .menu
                )
                .map(MacMenuHandle.init)
        }
    }
#endif
