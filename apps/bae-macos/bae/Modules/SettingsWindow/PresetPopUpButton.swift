import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// A pop-up of the format editor: it writes the chosen line, and draws it
/// while that write runs.
struct PresetPopUpButton<Value: Hashable>: View {
    @CountsBody(PresetPopUpButton.self)
    private var countsBody

    private let title: LocalizedStringKey
    /// What the preset's live read has.
    private let value: Value
    private let write: @MainActor (Value) async throws -> Void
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
        write: @escaping @MainActor (Value) async throws -> Void,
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
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await write(choice)
            }
            catch {
                uiStore.showError(error)
            }
            HeldWhileWriting.end(&chosen)
        }
    }
}
