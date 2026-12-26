import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// What a `PresetPopUpButton` writes the chosen line with. SwiftUI can't
/// compare closures, so a view whose body runs more often than its pop-up
/// changes keeps one in its state and hands the pop-up the same one on each
/// run.
@MainActor
final class PresetWrite<Value> {
    /// The closure that the view's latest run gave.
    var send: (@MainActor (Value) async throws -> Void)?

    init(_ send: (@MainActor (Value) async throws -> Void)? = nil) {
        self.send = send
    }
}

/// A pop-up of the format editor: it writes the chosen line, and draws it
/// while that write runs.
struct PresetPopUpButton<Value: Hashable>: View {
    @CountsBody(PresetPopUpButton.self)
    private var countsBody

    private let title: LocalizedStringKey
    /// What the preset's live read has.
    private let value: Value
    private let write: PresetWrite<Value>
    private let options: () -> [MacPopUpEntry<Value>]

    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount
    @State
    private var chosen: HeldWhileWriting<Value>?

    init(
        _ title: LocalizedStringKey,
        value: Value,
        write: PresetWrite<Value>,
        @MacPopUpBuilder<Value> options:
            @escaping () -> [MacPopUpEntry<Value>]
    ) {
        self.title = title
        self.value = value
        self.write = write
        self.options = options
    }

    private var shown: Value { chosen?.value ?? value }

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
        HeldWhileWriting.start(&chosen, holding: choice)
        guard let send = write.send else {
            preconditionFailure("The pop-up's view gives its write a closure")
        }
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await send(choice)
            }
            catch {
                uiStore.showError(error)
            }
            HeldWhileWriting.end(&chosen)
        }
    }
}
