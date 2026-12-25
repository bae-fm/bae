import BaeKit

#if canImport(AppKit)
    import AppKit
    import SwiftUI

    /// What a Mac alert says: a bold title, a message, and under it, when there
    /// is one, an error's causes and the box that stops the alert asking again.
    /// Each is a localized string, as `NSAlert` takes it. The buttons are given
    /// apart, since a caller that waits for an answer builds them differently.
    public struct MacAlertWords {
        public struct Suppression {
            public let label: String
            public let isOn: Binding<Bool>

            public init(_ label: String, isOn: Binding<Bool>) {
                self.label = label
                self.isOn = isOn
            }
        }

        public struct Details {
            public let copyText: String
            public let causes: String

            public init(copyText: String, causes: String) {
                self.copyText = copyText
                self.causes = causes
            }
        }

        public let title: String
        public let message: String?
        public let details: Details?
        public let suppression: Suppression?
        /// Whether the alert states a failure, which the person must see: when
        /// the sheet or layer under it closes, it shows again on what is below,
        /// also when the view that raised it goes with the sheet or layer,
        /// where another alert answers as cancelled.
        public let statesFailure: Bool

        public init(
            _ title: String,
            message: String? = nil,
            details: Details? = nil,
            suppression: Suppression? = nil,
            statesFailure: Bool = false
        ) {
            self.title = title
            self.message = message
            self.details = details
            self.suppression = suppression
            self.statesFailure = statesFailure
        }
    }

    /// One button of a Mac alert. The first button listed is the default, which
    /// Return presses unless it is `destructive`, as macOS gives a destructive
    /// default no Return key; a `cancel` button is what Escape presses.
    public struct MacAlertButton {
        public enum Role {
            case regular, destructive, cancel
        }

        public let title: String
        public let role: Role
        public let action: @MainActor () -> Void

        public init(
            _ title: String,
            role: Role = .regular,
            action: @escaping @MainActor () -> Void = {}
        ) {
            self.title = title
            self.role = role
            self.action = action
        }
    }

    /// The width NSAlert gives the views under its message: its own width
    /// less the 20 points it keeps on each side.
    let alertAccessoryWidth: CGFloat = 220

    /// The width of the views under the message in NSAlert's wide layout, with
    /// the icon beside the words, which it gives a tall alert: its 520 points
    /// less the icon's column and 20 on the right.
    private let alertWideAccessoryWidth: CGFloat = 406

    /// The tallest a message shows before it scrolls: fifteen and a half of
    /// the body text's 16 point lines. The half line cut at the bottom edge
    /// shows that the text goes on.
    private let messageHeightLimit: CGFloat = 248

    /// A message's words as the app draws them when `NSAlert` can't: in the
    /// body text, as wide as the view around them lets them be, and
    /// selectable, as the causes are.
    private struct AlertMessageText: View {
        @CountsBody(AlertMessageText.self)
        private var countsBody

        let message: String

        var body: some View {
            Text(message)
                .themeText(.body)
                // What macOS draws an alert's words in, the design system's
                // on-glass; the hosted appearance's primary style is not it.
                .foregroundStyle(Color(nsColor: .labelColor))
                .selectableAsOneText(message)
                // A scroll view leaves less than its own width where macOS
                // shows its scroll bar beside the words.
                .frame(maxWidth: .infinity, alignment: .leading)
                .fixedSize(horizontal: false, vertical: true)
                .countsLayout(countsBody)
        }
    }

    /// `message` with a no-break space between the last two words of each of
    /// its paragraphs. `NSAlert` wraps its message at the last word that fits
    /// and takes no line break strategy for it, so without the no-break space
    /// a paragraph's last line can hold one word alone, where the message
    /// under a headline wraps as balanced as the headline.
    func keepingLastWordsTogether(_ message: String) -> String {
        message.split(separator: "\n", omittingEmptySubsequences: false)
            .map { paragraph in
                guard let space = paragraph.lastIndex(of: " ") else {
                    return String(paragraph)
                }
                return paragraph.replacingCharacters(
                    in: space...space,
                    with: "\u{00a0}"
                )
            }
            .joined(separator: "\n")
    }

    /// The accessory view of an alert, which has the keyboard as the alert
    /// opens. Otherwise AppKit gives it to the accessory view's selectable
    /// text, past the button `NSAlert` names first, which takes no keyboard.
    /// That text then takes Return and Escape from the buttons, and AppKit
    /// scrolls it into view, the middle of a long message with it.
    /// It is a plain view around the hosted content, because a hosting view
    /// that takes the keyboard passes it on to that text.
    private final class AlertAccessoryView: NSView {
        override var acceptsFirstResponder: Bool { true }
    }

    /// One alert, from when it opens until it is answered or closed: macOS's
    /// alert, `NSAlert`, presented as a sheet on a window, with the app icon,
    /// the title, the message, the causes in its accessory view, the
    /// suppression box and the buttons, as macOS draws them. `NSAlert` grows
    /// with its message and scrolls none of it, so a message taller than
    /// `messageHeightLimit` scrolls in the accessory view. The modal stack
    /// keeps the alert while it is up (`ModalWindows.alertsUp`), so an alert
    /// lasts when the view that raised it goes away, until something closes
    /// it.
    @MainActor
    final class SystemAlert {
        /// Where the alert is in its life.
        private enum State {
            /// On no window: not shown yet, or taken off a layer that is
            /// closing, or waiting for the alert it was on to show again.
            case offWindow
            /// Up as a sheet on the window `on`. `root` is the window under
            /// the sheets and layers that `on` is part of, or `on` itself,
            /// read while they are all up.
            case showing(NSAlert, on: NSWindow, root: NSWindow)
            /// Off a sheet that is closing under it, until `end` hears that
            /// the sheet is gone.
            case leavingSheet(end: SheetEnd)
            /// Answered, or closed by what showed it.
            case ended
        }

        private let words: MacAlertWords
        private let buttons: [MacAlertButton]
        /// The message `NSAlert` draws, or nil when the accessory view scrolls
        /// it.
        private let informativeText: String?
        /// The scrolling message and the causes, built while the view that
        /// raised the alert is there to give them what that view hosts.
        private let accessory: AnyView?
        private let modals: ModalWindows
        /// What the modal stack keeps the alert under: its replacement group,
        /// or an id of its own.
        private let key: UUID
        private let finish: @MainActor () -> Void
        private var state = State.offWindow
        /// Whether a sheet or layer has closed under the alert.
        private var movedDown = false
        /// Whether the window under the layer the alert is on is closing,
        /// which leaves the alert nowhere to show again.
        private var closesWithWindow = false
        /// Shows again the alert that was on this one, once this one shows
        /// again or ends.
        private var showAbove: (@MainActor () -> Void)?

        /// The alert of `words` and `buttons`, which `finish` hears is
        /// answered. The accessory view draws in `appearance`, the tone and
        /// accent of the window the alert opens on, and in the light or dark
        /// scheme of the alert's own window, with what `hosting` installs from
        /// the view that presents the alert (`HostedWork`).
        init(
            _ words: MacAlertWords,
            buttons: [MacAlertButton],
            appearance: HostedAppearance,
            hosting: @MainActor (AnyView) -> AnyView,
            on modals: ModalWindows,
            replacing group: UUID?,
            then finish: @escaping @MainActor () -> Void
        ) {
            precondition(!buttons.isEmpty, "An alert needs a button")
            self.words = words
            self.buttons = buttons
            let message = keepingLastWordsTogether(words.message ?? "")
            let measured = NSHostingView(
                rootView: AlertMessageText(message: message)
                    .frame(width: alertWideAccessoryWidth)
            )
            let scrolls = measured.fittingSize.height > messageHeightLimit
            informativeText = scrolls ? nil : message
            if scrolls || words.details != nil {
                accessory = hosting(
                    AnyView(
                        // NSAlert's own 16 points between its message and
                        // the views under it.
                        VStack(spacing: ThemeSpace.edge) {
                            if scrolls {
                                ScrollView {
                                    AlertMessageText(message: message)
                                }
                                .frame(height: messageHeightLimit)
                                .scrollIndicatorsFlash(onAppear: true)
                            }
                            if let details = words.details {
                                HoverErrorDetails(
                                    detail: details.copyText,
                                    excerpt: details.causes
                                )
                            }
                        }
                        .frame(
                            width: scrolls
                                ? alertWideAccessoryWidth : alertAccessoryWidth
                        )
                        .fixedSize(horizontal: false, vertical: true)
                        .hostedAppearance(appearance)
                    )
                )
            }
            else {
                accessory = nil
            }
            self.modals = modals
            key = group ?? UUID()
            self.finish = finish
        }

        /// Whether the alert stays up when the view that raised it goes away.
        /// A failure's alert over a sheet or layer does: that view can be on
        /// the sheet or layer and go with it, and the person must still see
        /// the failure.
        var outlastsItsView: Bool {
            guard words.statesFailure else { return false }
            if movedDown { return true }
            guard case .showing(_, let parent, let root) = state else {
                return false
            }
            return parent !== root
        }

        /// Presents the alert as a sheet on `window`, closing another alert
        /// of its replacement group that is up. When the alert is answered,
        /// the suppression box's binding takes the box's state, the button's
        /// action runs, and then `finish`.
        func show(over window: NSWindow) {
            if let up = modals.alertsUp[key], up !== self { up.close() }
            let alert = makeAlert()
            modals.alertsUp[key] = self
            state = .showing(alert, on: window, root: modals.root(of: window))
            alert.beginSheetModal(for: window) {
                [weak self, weak alert] response in
                MainActor.assumeIsolated {
                    if let alert { self?.answer(response, to: alert) }
                }
            }
            showAlertAbove()
        }

        private func showAlertAbove() {
            let above = showAbove
            showAbove = nil
            above?()
        }

        /// Whether the alert is up as the sheet `window`.
        func isUp(as window: NSWindow) -> Bool {
            guard case .showing(let alert, _, _) = state else { return false }
            return alert.window === window
        }

        /// Whether the alert is off its window, and shows again later.
        private var showsLater: Bool {
            switch state {
            case .offWindow, .leavingSheet: true
            case .showing, .ended: false
            }
        }

        private func makeAlert() -> NSAlert {
            let alert = NSAlert()
            alert.icon = NSApp.applicationIconImage
            alert.messageText = words.title
            alert.informativeText = informativeText ?? ""
            for button in buttons {
                let added = alert.addButton(withTitle: button.title)
                switch button.role {
                case .regular: break
                case .destructive: added.hasDestructiveAction = true
                // NSAlert gives Escape to a button titled Cancel only.
                case .cancel: added.keyEquivalent = "\u{1b}"
                }
            }
            if let suppression = words.suppression {
                alert.showsSuppressionButton = true
                alert.suppressionButton?.title = suppression.label
                alert.suppressionButton?.state =
                    suppression.isOn.wrappedValue ? .on : .off
            }
            if let accessory {
                let host = NSHostingView(rootView: accessory)
                host.frame.size = host.fittingSize
                host.autoresizingMask = [.width, .height]
                let view = AlertAccessoryView(frame: host.frame)
                view.addSubview(host)
                alert.accessoryView = view
                alert.window.initialFirstResponder = view
                if informativeText == nil {
                    // NSAlert answers an accessory view wider than its narrow
                    // column with another layout, of the view's width. So it
                    // lays out its wide one around a narrow view, which then
                    // takes the wide column.
                    host.sizingOptions = []
                    view.frame.size.width = alertAccessoryWidth
                    alert.layout()
                    view.frame.size.width = alertWideAccessoryWidth
                }
            }
            return alert
        }

        /// Answers with the button `response` names. A sheet that ends with
        /// no button pressed, as when the window or layer it is on closes,
        /// answers as its cancel button would, or its one button, so a caller
        /// that waits for the answer hears one; an alert that states a
        /// failure leaves a closing sheet unanswered instead, and shows again
        /// below it, unless it closes with its window. An `alert` that is no longer the one up, such as one
        /// taken off a closing layer, answers nothing.
        private func answer(
            _ response: NSApplication.ModalResponse,
            to alert: NSAlert
        ) {
            guard case .showing(let up, let parent, _) = state, up === alert
            else { return }
            let first = NSApplication.ModalResponse.alertFirstButtonReturn
            let index = response.rawValue - first.rawValue
            if !buttons.indices.contains(index), words.statesFailure,
                !closesWithWindow, parent.sheetParent != nil
            {
                leave(alert, parent)
                return
            }
            // AppKit can still list an answered alert as its window's sheet
            // when the next alert is raised, which would then show on it and
            // go with it. Ordered out here, it is no window's sheet.
            alert.window.orderOut(nil)
            end()
            let pressed =
                buttons.indices.contains(index)
                ? index
                : buttons.firstIndex { $0.role == .cancel }
                    ?? (buttons.count == 1 ? 0 : nil)
            words.suppression?.isOn.wrappedValue =
                alert.suppressionButton?.state == .on
            if let pressed { buttons[pressed].action() }
            finish()
        }

        /// Takes the alert off the closing `sheet`, which AppKit still holds
        /// attached, and once the sheet is gone shows it again on what is then
        /// topmost over the window under the sheets and layers.
        private func leave(_ alert: NSAlert, _ sheet: NSWindow) {
            movedDown = true
            // Read now: once the sheet is gone, it hangs from no window.
            let root = modals.root(of: sheet)
            let below = modals.alert(upAs: sheet)
            state = .leavingSheet(
                end: SheetEnd(of: sheet) { [weak self] in
                    self?.showAgain(over: root, on: below)
                }
            )
            // Last: taking the alert's window off the screen can end it as a
            // sheet, which an alert stacked on it hears and must find this
            // one leaving.
            alert.window.orderOut(nil)
        }

        /// Takes an alert that states a failure off the window it is on, as
        /// the stack takes down the layer under it, unless the window under
        /// the layer is `closing` too: the alert then stays on its sheet and
        /// is answered as the sheet ends. Returns what shows the alert again on
        /// what is then topmost over that window, for the stack to run once
        /// its change has run.
        func leaveLayer(closing: NSWindow?) -> (@MainActor () -> Void)? {
            guard words.statesFailure,
                case .showing(let alert, let parent, let root) = state
            else { return nil }
            guard root !== closing else {
                closesWithWindow = true
                return nil
            }
            let below = modals.alert(upAs: parent)
            movedDown = true
            // Off the window before the sheet ends, so its end answers
            // nothing.
            state = .offWindow
            parent.endSheet(alert.window, returnCode: .abort)
            alert.window.orderOut(nil)
            return { self.showAgain(over: root, on: below) }
        }

        /// Shows the alert again on what is topmost over `window`. `below` is
        /// the alert it was on, when it was on one: while that one is still to
        /// show again, this one waits for it, and then shows on top of it.
        private func showAgain(over window: NSWindow, on below: SystemAlert?) {
            // What showed the alert can have closed it meanwhile.
            if case .ended = state { return }
            if let below, below.showsLater {
                state = .offWindow
                below.showAbove = { self.showAgain(over: window, on: nil) }
                return
            }
            guard let parent = modals.alertParent(over: window) else {
                end()
                finish()
                return
            }
            show(over: parent)
        }

        /// Ends the alert with no answer, when what showed it takes it down.
        func close() {
            let was = state
            end()
            guard case .showing(let alert, let parent, _) = was else { return }
            parent.endSheet(alert.window, returnCode: .abort)
            alert.window.orderOut(nil)
        }

        /// A `SheetEnd` stops watching as the state lets go of it.
        private func end() {
            state = .ended
            if modals.alertsUp[key] === self { modals.alertsUp[key] = nil }
            showAlertAbove()
        }
    }

    /// An alert that waits for an answer: `ask` shows the alert and returns the
    /// index of the button chosen, in the order the buttons were listed.
    @MainActor
    @Observable
    public final class AlertAsker {
        struct Asked {
            let words: MacAlertWords
            let buttons: [MacAlertButton]
        }

        private(set) var asked: Asked?
        private var answer: CheckedContinuation<Int, Never>?

        public init() {}

        /// Shows `alert` and answers with the index of the button chosen,
        /// after that button's own action has run.
        public func ask(_ alert: (MacAlertWords, [MacAlertButton])) async -> Int
        {
            precondition(asked == nil, "An alert is already asking")
            return await withCheckedContinuation { continuation in
                answer = continuation
                asked = Asked(
                    words: alert.0,
                    buttons: alert.1.enumerated()
                        .map { index, button in
                            MacAlertButton(button.title, role: button.role) {
                                [weak self] in
                                button.action()
                                self?.answered(index)
                            }
                        }
                )
            }
        }

        private func answered(_ index: Int) {
            answer?.resume(returning: index)
            answer = nil
        }

        fileprivate func close() {
            asked = nil
        }
    }

    /// The alert that one `Presenting` shows now. A block of the run loop that
    /// runs after the view has left still finds the alert here.
    @MainActor
    private final class ShownAlert {
        var alert: SystemAlert?
    }

    /// What presents an alert as a sheet on its window while something is set.
    private struct Presenting: ViewModifier {
        enum Presentation: Equatable {
            case hidden, shown
            case replacing(item: UUID, group: UUID)

            init(_ isPresented: Bool) {
                self = isPresented ? .shown : .hidden
            }

            var replacementGroup: UUID? {
                guard case .replacing(_, let group) = self else { return nil }
                return group
            }
        }

        let presentation: Presentation
        let build: () -> (MacAlertWords, [MacAlertButton])?
        let finish: @MainActor () -> Void

        @State
        private var anchor = WindowAnchor()
        @State
        private var shown = ShownAlert()
        @Environment(\.modalWindows)
        private var modals
        @Environment(\.surfaceTone)
        private var tone
        @Environment(\.accentChoice)
        private var accent
        private var hostedWork = HostedWork()

        func body(content: Content) -> some View {
            content
                .background(
                    WindowAnchorView(anchor: anchor).frame(width: 0, height: 0)
                )
                .onChange(of: presentation, initial: true) { _, presentation in
                    onRunLoop {
                        close()
                        if presentation != .hidden { raise() }
                    }
                }
                .onDisappear {
                    onRunLoop {
                        if shown.alert?.outlastsItsView == true { return }
                        close()
                    }
                }
        }

        /// Runs `change` in a block of the main run loop, after those asked
        /// for before it. SwiftUI calls `onChange` and `onDisappear` inside a
        /// window's layout pass, where AppKit can crash as it ends an alert's
        /// sheet.
        private func onRunLoop(_ change: @escaping @MainActor () -> Void) {
            RunLoop.main.perform(inModes: [.common]) {
                MainActor.assumeIsolated(change)
            }
        }

        /// Shows the alert on the anchor's window, or when there is none yet
        /// (an alert asked for as its view is first built), as soon as the
        /// view is in one.
        private func raise() {
            guard let modals else {
                preconditionFailure(
                    "An alert is presented in a window whose host gave no modal stack (modalWindows(_:))"
                )
            }
            let anchor = anchor
            let show: @MainActor () -> Void = {
                present(on: modals, from: anchor)
            }
            // An alert of a replacement group shows on its own view's window;
            // another one, raised before its view is in a window, shows on the
            // key or main window.
            let canShow =
                if presentation.replacementGroup != nil {
                    anchor.view?.window != nil
                }
                else {
                    modals.canPresent(over: anchor.view?.window)
                }
            if canShow {
                show()
            }
            else {
                anchor.arrived = show
            }
        }

        private func present(on modals: ModalWindows, from anchor: WindowAnchor)
        {
            guard let built = build() else { return }
            let (words, buttons) = built
            // An alert with no window to show on closes, so that what asked
            // for it does not wait for an answer nobody can give.
            guard let parent = modals.alertParent(over: anchor.view?.window)
            else {
                finish()
                return
            }
            let alert = SystemAlert(
                words,
                buttons: buttons,
                appearance: HostedAppearance(tone: tone, accent: accent),
                hosting: hostedWork.install,
                on: modals,
                replacing: presentation.replacementGroup,
                then: finish
            )
            shown.alert = alert
            alert.show(over: parent)
        }

        /// Ends the alert showing now, with no answer.
        private func close() {
            anchor.arrived = nil
            shown.alert?.close()
            shown.alert = nil
        }
    }

    /// `macAlert(isPresented:)`'s modifier. It reads the binding in its own
    /// body, so a change runs this body again and not the caller's.
    private struct PresentingWhile: ViewModifier {
        @Binding
        var isPresented: Bool
        let alert: () -> (MacAlertWords, [MacAlertButton])

        func body(content: Content) -> some View {
            content.modifier(
                Presenting(
                    presentation: .init(isPresented),
                    build: { alert() },
                    finish: { isPresented = false }
                )
            )
        }
    }

    /// `macAlert(item:)`'s modifier. It reads the binding in its own body, so
    /// a change runs this body again and not the caller's.
    private struct PresentingItem<Item>: ViewModifier {
        @Binding
        var item: Item?
        let alert: (Item) -> (MacAlertWords, [MacAlertButton])

        func body(content: Content) -> some View {
            content.modifier(
                Presenting(
                    presentation: .init(item != nil),
                    build: { item.map(alert) },
                    finish: { item = nil }
                )
            )
        }
    }

    /// `presentsAlerts(of:)`'s modifier. It reads the asker's question in its
    /// own body, so a question runs this body again and not the caller's.
    private struct PresentingAsked: ViewModifier {
        let asker: AlertAsker

        func body(content: Content) -> some View {
            content.modifier(
                Presenting(
                    presentation: .init(asker.asked != nil),
                    build: { asker.asked.map { ($0.words, $0.buttons) } },
                    finish: { asker.close() }
                )
            )
        }
    }

    extension View {
        /// Shows the alert `asker` asks while it has a question open.
        public func presentsAlerts(of asker: AlertAsker) -> some View {
            modifier(PresentingAsked(asker: asker))
        }

        /// Shows the alert while `isPresented`; any button closes it.
        public func macAlert(
            isPresented: Binding<Bool>,
            _ alert: @escaping () -> (MacAlertWords, [MacAlertButton])
        ) -> some View {
            modifier(
                PresentingWhile(isPresented: isPresented, alert: alert)
            )
        }

        /// Shows the alert for `item` while it is set; any button closes it
        /// by clearing `item`, after the button's own action.
        public func macAlert<Item>(
            item: Binding<Item?>,
            _ alert: @escaping (Item) -> (MacAlertWords, [MacAlertButton])
        ) -> some View {
            modifier(PresentingItem(item: item, alert: alert))
        }

        /// Shows an item's alert on this view's window, replacing the alert of
        /// the same group even when it shows on another window.
        public func macAlert<Item: Identifiable>(
            item: Item?,
            replacingIn group: UUID,
            dismiss: @escaping @MainActor (UUID) -> Void,
            _ alert: @escaping (Item) -> (MacAlertWords, [MacAlertButton])
        ) -> some View where Item.ID == UUID {
            modifier(
                Presenting(
                    presentation: item.map {
                        .replacing(item: $0.id, group: group)
                    } ?? .hidden,
                    build: { item.map(alert) },
                    finish: { if let item { dismiss(item.id) } }
                )
            )
        }
    }
#endif
