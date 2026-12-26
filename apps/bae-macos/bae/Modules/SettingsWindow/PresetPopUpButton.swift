import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("PresetPopUpButton")

/// What a `PresetPopUpButton` runs when the person chooses a line, and the
/// line it writes while that write runs. The view that shows the pop-up keeps
/// one in its state and hands the pop-up the same one on each run of its body,
/// so SwiftUI, which can't compare closures, has none to count as a change to
/// the pop-up.
@MainActor
@Observable
final class PresetWrite<Value: Equatable> {
    /// The closure of the pop-up that was built last.
    @ObservationIgnored
    fileprivate var send: (@MainActor (Value) async throws -> Void)?
    fileprivate var chosen: HeldWhileWriting<Value>?

    /// Whether a write of a chosen line runs.
    var isWriting: Bool { chosen != nil }
}

/// A pop-up of the format editor: it writes the chosen line, and draws it
/// while that write runs.
struct PresetPopUpButton<Value: Hashable>: View {
    @CountsBody(PresetPopUpButton.self)
    private var countsBody

    private let title: LocalizedStringKey
    /// What the preset's live read has.
    private let value: Value
    private let action: PresetWrite<Value>
    private let options: () -> [MacPopUpEntry<Value>]

    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount
    @Environment(BugReports.self)
    private var bugReports

    /// `write` writes the value the person chooses, and `action` keeps the
    /// newest `write`.
    init(
        _ title: LocalizedStringKey,
        value: Value,
        action: PresetWrite<Value>,
        write: @escaping @MainActor (Value) async throws -> Void,
        @MacPopUpBuilder<Value> options:
            @escaping () -> [MacPopUpEntry<Value>]
    ) {
        action.send = write
        self.title = title
        self.value = value
        self.action = action
        self.options = options
    }

    private var shown: Value { action.chosen?.value ?? value }

    var body: some View {
        MacPopUpButton(
            title,
            selection: shown,
            select: choose,
            options: options
        )
        .countsLayout(countsBody)
    }

    private func choose(_ choice: Value) {
        // A pop-up also selects the line it already has chosen. That is no
        // change: core would name a format that has a default name anew.
        guard choice != shown else { return }
        guard let send = action.send else {
            uiStore.showError(
                logger.reportBug(
                    operation: "write a line chosen in the format editor",
                    detail: "the pop-up's action has no closure",
                    to: bugReports
                )
            )
            return
        }
        HeldWhileWriting.start(&action.chosen, holding: choice)
        let (action, uiStore) = (action, uiStore)
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await send(choice)
            }
            catch {
                uiStore.showError(error)
            }
            HeldWhileWriting.end(&action.chosen)
        }
    }
}
