import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// The line a `PresetPopUpButton` writes while that write runs. A format's
/// `SavePresetWrites` keeps one for each of its pop-ups, so a view around the
/// pop-up can read whether a write runs.
@MainActor
@Observable
final class PresetChoice<Value: Equatable> {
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
    private let choice: PresetChoice<Value>
    private let write: LatestAction<@MainActor (Value) async throws -> Void>
    private let options: () -> [MacPopUpEntry<Value>]

    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// `write` writes the value the person chooses, and `choice` keeps it
    /// while the write runs.
    init(
        _ title: LocalizedStringKey,
        value: Value,
        choice: PresetChoice<Value>,
        write: LatestAction<@MainActor (Value) async throws -> Void>,
        @MacPopUpBuilder<Value> options:
            @escaping () -> [MacPopUpEntry<Value>]
    ) {
        self.title = title
        self.value = value
        self.choice = choice
        self.write = write
        self.options = options
    }

    /// The line being written while the pop-up offers it, else what the read
    /// has. A format's sheet whose read failed still has the old codec, so a
    /// quality chosen there can be one that the new codec lacks, which a sheet
    /// opened again reads.
    private var shown: Value {
        guard let chosen = choice.chosen?.value, offers(chosen) else {
            return value
        }
        return chosen
    }

    private func offers(_ line: Value) -> Bool {
        options()
            .contains { entry in
                guard case .option(let option) = entry else { return false }
                return option.value == line
            }
    }

    var body: some View {
        MacPopUpButton(
            title,
            selection: shown,
            select: choose,
            options: options
        )
        .countsLayout(countsBody)
    }

    private func choose(_ line: Value) {
        // A pop-up also selects the line it already has chosen. That is no
        // change: core would name a format that has a default name anew.
        guard line != shown else { return }
        let send = write.run
        HeldWhileWriting.start(&choice.chosen, holding: line)
        let (choice, uiStore) = (choice, uiStore)
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await send(line)
            }
            catch {
                uiStore.showError(error)
            }
            HeldWhileWriting.end(&choice.chosen)
        }
    }
}
