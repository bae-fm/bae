import BaeKit
import BaeKitServices
import MacServices
import ReleaseEditing

extension ReleaseFieldWriter {
    /// The writer of a preview or a test with no form behind it: it takes each
    /// text, and hands `setField` the single fields'.
    static func withoutForm(
        setField:
            @escaping @MainActor (
                BridgeCandidateEditField, String
            ) async -> CommitAnswer = { _, _ in .stored }
    ) -> ReleaseFieldWriter {
        ReleaseFieldWriter(
            setField: setField,
            changeLabels: { _ in .stored },
            changeBarcodes: { _ in .stored },
            listWrites: SerialCommands(),
            pressing: { nil },
            listNotSent: { _ in }
        )
    }
}
