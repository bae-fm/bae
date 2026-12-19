#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The saving settings a fake library owes to an open read.
    public final class SilentSaving: SavingSubscription, @unchecked Sendable {
        let values: PullQueue<BridgeSaving>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "SavingSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: SavingSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeSaving {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
    final class FakeSavePreset: SavePresetSubscription, @unchecked Sendable {
        let values: PullQueue<BridgeSavePreset?>

        init(line: OwedAnswers, arguments: ReadArguments) {
            values = PullQueue(
                line: line,
                name: "SavePresetSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: SavePresetSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        override func next() async throws -> BridgeSavePreset? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    /// A save panel's read of the formats its pop-up lists, which owes the
    /// rows of the library's formats with the one `select` names chosen.
    final class FakeSaveChoice: SaveChoiceSubscription, @unchecked Sendable {
        private let line: OwedAnswers
        private let saving: BridgeSaving
        let values: PullQueue<[BridgeSaveChoiceRow]>

        init(line: OwedAnswers, saving: BridgeSaving, selected: String) {
            self.line = line
            self.saving = saving
            values = PullQueue(
                line: line,
                name: "SaveChoiceSubscription",
                arguments: .of(selected),
                owesFirstAnswer: true
            )
            super.init(noHandle: SaveChoiceSubscription.NoHandle())
            values.owe(rows(selected: selected))
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        /// The formats, with `selected` chosen while a row holds it, else
        /// the format the last save used, as core answers.
        private func rows(selected: String) -> [BridgeSaveChoiceRow] {
            let chosen =
                saving.savePresets.contains { $0.id == selected }
                ? selected : saving.lastSavePreset.id
            return saving.savePresets.map {
                BridgeSaveChoiceRow(preset: $0, chosen: $0.id == chosen)
            }
        }

        override func select(presetId: String) throws {
            line.record("saveChoice.select", presetId)
            values.owe(rows(selected: presetId))
        }

        override func next() async throws -> [BridgeSaveChoiceRow] {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
