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

        public init(
            _ title: String,
            message: String? = nil,
            details: Details? = nil,
            suppression: Suppression? = nil
        ) {
            self.title = title
            self.message = message
            self.details = details
            self.suppression = suppression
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

    /// macOS's alert, `NSAlert`, presented as a sheet on a window: the app
    /// icon, the title, the message, the causes in its accessory view, the
    /// suppression box and the buttons, as macOS draws them.
    @MainActor
    final class SystemAlert {
        /// Where the alert is in its life.
        private enum State {
            /// Built, and not shown yet.
            case built
            /// Up as a sheet on `parent`; `finish` runs once it is answered.
            case showing(
                parent: NSWindow,
                finish: @MainActor () -> Void,
                showAgain: (@MainActor () -> Void)?
            )
            /// Off a sheet that ended under it, until that sheet is gone and
            /// `observer` hears it.
            case leavingSheet(observer: any NSObjectProtocol)
            /// Answered, or closed by what showed it.
            case ended
        }

        private let alert: NSAlert
        private let buttons: [MacAlertButton]
        /// The binding the suppression box writes when the alert is answered.
        private let suppression: MacAlertWords.Suppression?
        private var state = State.built

        /// Builds the alert of `words` and `buttons`. The causes draw in
        /// `appearance`, the tone and accent of the window the alert opens on,
        /// and in the light or dark scheme of the alert's own window, with
        /// what `hosting` installs from the view that presents the alert
        /// (`HostedWork`).
        init(
            _ words: MacAlertWords,
            buttons: [MacAlertButton],
            appearance: HostedAppearance,
            hosting: @MainActor (AnyView) -> AnyView
        ) {
            precondition(!buttons.isEmpty, "An alert needs a button")
            let alert = NSAlert()
            alert.icon = NSApp.applicationIconImage
            alert.messageText = words.title
            alert.informativeText = keepingLastWordsTogether(
                words.message ?? ""
            )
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
            if let details = words.details {
                let host = NSHostingView(
                    rootView: hosting(
                        AnyView(
                            HoverErrorDetails(
                                detail: details.copyText,
                                excerpt: details.causes
                            )
                            .frame(width: alertAccessoryWidth)
                            .fixedSize(horizontal: false, vertical: true)
                            .hostedAppearance(appearance)
                        )
                    )
                )
                host.frame.size = host.fittingSize
                alert.accessoryView = host
            }
            self.alert = alert
            self.buttons = buttons
            self.suppression = words.suppression
        }

        /// Presents the alert as a sheet on `window`. When the alert is
        /// answered, the suppression box's binding takes the box's state, the
        /// button's action runs, and then `finish`. An alert that must be
        /// seen gives `showAgain`: when `window` is a sheet that ends with no
        /// button pressed, the alert is not answered, and `showAgain` runs
        /// once the sheet is gone.
        func show(
            over window: NSWindow,
            animates: Bool,
            showAgain: (@MainActor () -> Void)?,
            then finish: @escaping @MainActor () -> Void
        ) {
            state = .showing(
                parent: window,
                finish: finish,
                showAgain: showAgain
            )
            if !animates { alert.window.animationBehavior = .none }
            alert.beginSheetModal(for: window) { [weak self] response in
                MainActor.assumeIsolated { self?.answer(response) }
            }
        }

        /// Answers with the button `response` names. A sheet that ends with
        /// no button pressed, as when the window or layer it is on closes,
        /// answers as its cancel button would, or its one button, so a caller
        /// that waits for the answer hears one; an alert that must be seen
        /// leaves a closing sheet unanswered instead (`show`).
        private func answer(_ response: NSApplication.ModalResponse) {
            guard case .showing(let parent, let finish, let showAgain) = state
            else { return }
            let first = NSApplication.ModalResponse.alertFirstButtonReturn
            let index = response.rawValue - first.rawValue
            if !buttons.indices.contains(index), let showAgain,
                let below = parent.sheetParent
            {
                leave(sheetOn: below, then: showAgain)
                return
            }
            state = .ended
            let pressed =
                buttons.indices.contains(index)
                ? index
                : buttons.firstIndex { $0.role == .cancel }
                    ?? (buttons.count == 1 ? 0 : nil)
            suppression?.isOn.wrappedValue =
                alert.suppressionButton?.state == .on
            if let pressed { buttons[pressed].action() }
            finish()
        }

        /// Takes the alert off the closing sheet on `below`, which AppKit
        /// still holds attached, and runs `showAgain` once it is gone.
        private func leave(
            sheetOn below: NSWindow,
            then showAgain: @escaping @MainActor () -> Void
        ) {
            alert.window.orderOut(nil)
            let observer = NotificationCenter.default.addObserver(
                forName: NSWindow.didEndSheetNotification,
                object: below,
                queue: nil
            ) { [weak self] _ in
                MainActor.assumeIsolated {
                    self?.close()
                    showAgain()
                }
            }
            state = .leavingSheet(observer: observer)
        }

        /// Ends the alert with no answer, when what showed it takes it down.
        func close() {
            switch state {
            case .built, .ended:
                state = .ended
            case .leavingSheet(let observer):
                state = .ended
                NotificationCenter.default.removeObserver(observer)
            case .showing(let parent, _, _):
                state = .ended
                parent.endSheet(alert.window, returnCode: .abort)
                alert.window.orderOut(nil)
            }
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
        /// The alert showing now.
        @State
        private var shown: SystemAlert?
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
                    close()
                    if presentation != .hidden { raise() }
                }
                .onDisappear { close() }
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
            let group = presentation.replacementGroup
            if let group { modals.alertsShown[group]?.close() }
            let alert = SystemAlert(
                words,
                buttons: buttons,
                appearance: HostedAppearance(tone: tone, accent: accent),
                hosting: hostedWork.install
            )
            shown = alert
            if let group { modals.alertsShown[group] = alert }
            let finish = finish
            // An alert of a replacement group states a failure, so it shows
            // again on what is left when the sheet under it closes.
            let again: @MainActor () -> Void = {
                present(on: modals, from: anchor)
            }
            alert.show(
                over: parent,
                animates: modals.animates,
                showAgain: group == nil ? nil : again
            ) {
                if let group, modals.alertsShown[group] === alert {
                    modals.alertsShown[group] = nil
                }
                finish()
            }
        }

        /// Ends the alert showing now, with no answer.
        private func close() {
            anchor.arrived = nil
            guard let alert = shown else { return }
            shown = nil
            alert.close()
            guard let modals else {
                preconditionFailure(
                    "An alert showed in a window whose host gave no modal stack (modalWindows(_:))"
                )
            }
            for (group, grouped) in modals.alertsShown where grouped === alert {
                modals.alertsShown[group] = nil
            }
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
