import BaeKit
import BaeKitServices
import SwiftUI

/// The editor's live read of the text for one person's fields in one language.
@MainActor
@Observable
final class PersonEditReader {
    struct Answer {
        let request: BridgePersonEditTextRequest
        let text: BridgePersonEditText
    }

    /// The editor's request and the text core chose for it.
    private(set) var answer: Answer?
    var text: BridgePersonEditText? { answer?.text }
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
            onValue: { [weak self] request, text in
                self?.answer = text.map { Answer(request: request, text: $0) }
            },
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
        if answer != nil { answer = nil }
    }
}
