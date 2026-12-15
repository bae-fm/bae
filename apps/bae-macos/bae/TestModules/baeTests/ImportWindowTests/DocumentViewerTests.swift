import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import DocumentViewer
@testable import MacServices

@MainActor
struct DocumentViewerTests {
    /// The panel is the window's size; that it is opaque over what it
    /// covers is the `document-viewer` shot's.
    @Test("A file row opens a document panel, and closing it dismisses it")
    func fileRowDocumentPanel() throws {
        let store = UiStore()
        store.presentDocument(name: "rip.log", text: "Extraction log")
        let document = try #require(store.document)
        let panel = NSHostingView(
            rootView: DocumentViewerView(
                name: document.name,
                text: document.text,
                onClose: {}
            )
        )
        #expect(panel.fittingSize == NSSize(width: 750, height: 600))
        store.dismissDocument()
        #expect(store.document == nil)
    }

    /// The release editor is a sheet; a document it opens shows over it and
    /// closes back to it.
    @Test("A document opened from a sheet leaves the sheet open")
    func documentOverSheet() {
        let store = UiStore()
        store.presentSheet { _ in Text(verbatim: "Edit release") }
        store.presentDocument(name: "rip.log", text: "Extraction log")
        #expect(!store.sheets.isEmpty)
        #expect(
            store.document
                == OpenDocument(name: "rip.log", text: "Extraction log")
        )
        store.dismissDocument()
        #expect(!store.sheets.isEmpty)
    }

    /// Change cover hangs from the release editor. Closing it leaves the
    /// editor, closing it again closes nothing, and closing the editor
    /// closes every sheet hung from it.
    @Test("A sheet opened from a sheet stacks over it")
    func sheetsStack() {
        let store = UiStore()
        let editor = KeptClose()
        let cover = KeptClose()
        store.presentSheet { editor.keep($0, "Edit release") }
        store.presentSheet { cover.keep($0, "Change cover") }
        #expect(store.sheets.count == 2)
        cover.close()
        #expect(store.sheets.count == 1)
        cover.close()
        #expect(store.sheets.count == 1)
        store.presentSheet { _ in Text(verbatim: "Change cover") }
        editor.close()
        #expect(store.sheets.isEmpty)
    }
}

/// The close action a sheet's content got.
private final class KeptClose {
    var close: () -> Void = {}

    /// Keeps `close` and gives the sheet its content, `title`.
    func keep(_ close: @escaping () -> Void, _ title: String) -> Text {
        self.close = close
        return Text(verbatim: title)
    }
}
