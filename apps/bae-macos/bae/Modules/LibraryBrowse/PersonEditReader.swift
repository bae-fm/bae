import BaeKit
import BaeKitServices
import SwiftUI

/// The editor's live read of the text for one person's fields in one language.
@MainActor
@Observable
final class PersonEditReader {
    /// The text of the language core shows; it carries that language.
    private(set) var text: BridgePersonEditText?
    @ObservationIgnored
    private var textReader:
        KeyedDetailReader<BridgePersonEditText, BridgePersonEditTextRequest>?

    /// Read the person `personId`, ending the reads before.
    func open(
        personId: String,
        language: String? = nil,
        reads: PersonEditorReads,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        close()
        let textReader = KeyedDetailReader<
            BridgePersonEditText, BridgePersonEditTextRequest
        >(
            open: reads.editText,
            onValue: { [weak self] _, text in self?.text = text },
            onError: { _, error in onError(error) }
        )
        textReader.show(
            BridgePersonEditTextRequest(
                personId: personId,
                language: language
            )
        )
        self.textReader = textReader
    }

    /// Show the fields of the library language `tag`.
    func showLanguage(_ tag: String, personId: String) {
        textReader?
            .show(
                BridgePersonEditTextRequest(personId: personId, language: tag)
            )
    }

    /// End the read and forget its text.
    func close() {
        textReader?.close()
        textReader = nil
        text = nil
    }
}
