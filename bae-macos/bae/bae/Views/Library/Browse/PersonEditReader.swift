import BaeKit
import SwiftUI

/// The live reads the person editor draws, open for one artist: the person's
/// head, the library's languages, and the bio and links of the language the
/// fields show.
@MainActor
@Observable
final class PersonEditReader {
    private(set) var head: BridgePersonHead?
    private(set) var languages: BridgeLibraryLanguages?
    /// The text of the language core shows; it carries that language.
    private(set) var text: BridgePersonEditText?
    /// The language of `text`, `nil` until the first text arrives. Views
    /// that need only the language read this, so a text of the same language
    /// does not redraw them.
    private(set) var language: String?

    @ObservationIgnored
    private var stops: [() -> Void] = []
    @ObservationIgnored
    private var textReader:
        KeyedDetailReader<BridgePersonEditText, BridgePersonEditTextRequest>?

    /// Read the person `artistId`, ending the reads before.
    func open(
        artistId: String,
        language: String? = nil,
        reads: PersonEditorReads,
        head: @escaping @Sendable () -> DetailQuery<BridgePersonHead>,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        close()
        let headReader = DetailReader<BridgePersonHead>(
            open: head,
            onValue: { [weak self] _, head in self?.head = head },
            onError: { _, error in onError(error) }
        )
        headReader.show(artistId)
        let textReader = KeyedDetailReader<
            BridgePersonEditText, BridgePersonEditTextRequest
        >(
            open: reads.editText,
            onValue: { [weak self] _, text in
                self?.text = text
                if self?.language != text?.language {
                    self?.language = text?.language
                }
            },
            onError: { _, error in onError(error) }
        )
        textReader.show(
            BridgePersonEditTextRequest(
                artistId: artistId,
                language: language
            )
        )
        self.textReader = textReader
        let languages = ScreenSubscription(
            reads.languages(),
            onValue: { [weak self] in self?.languages = $0 },
            onError: onError
        )
        stops = [
            { headReader.close() }, { textReader.close() },
            { languages.stop() },
        ]
    }

    /// Show the fields of the library language `tag`.
    func showLanguage(_ tag: String, artistId: String) {
        textReader?
            .show(
                BridgePersonEditTextRequest(artistId: artistId, language: tag)
            )
    }

    /// End every read and forget what they delivered.
    func close() {
        for stop in stops { stop() }
        stops = []
        textReader = nil
        head = nil
        languages = nil
        text = nil
        language = nil
    }
}
