import BaeKit
import BaeKitServices
import BaeKitViews
import Foundation
import MacComponents
import SwiftUI
import os.log

private let logger = Logger.bae("SheetLinesMenu")

/// The FILE lines of a CUE sheet that one menu of its caption binds to audio
/// files, and the menu's lines for them: one FILE line's choices, or a submenu
/// for each of several.
@MainActor
struct MenuSheetLines {
    let sheetId: String
    let lines: BridgeSheetLines
    let actions: SheetCaptionActions
    let bugReports: BugReports
    let menu: SheetLinesMenu

    /// What a line's menu lists.
    enum Choices {
        case reading
        /// The read failed, with why where core said it.
        case unread(DisplayError?)
        case read([BridgeSheetBindingOption])
    }

    /// The FILE line whose choices the open menu lists, by its text, and what
    /// the read of them has returned.
    struct Listed {
        let line: String
        let choices: Choices
    }

    /// The menu's lines as it opens.
    var entries: [MacMenuEntry] { entries(listing: nil) }

    func entries(listing listed: Listed?) -> [MacMenuEntry] {
        switch lines {
        case .none: []
        case .one(let line): entries(of: line, listing: listed)
        case .several(let lines):
            lines.flatMap { line in
                MacMenuSubmenu(
                    verbatim: title(of: line),
                    id: AnyHashable(line.fileReference),
                    opened: { [weak menu] in menu?.list(line) },
                    content: { entries(of: line, listing: listed) }
                )
                .entries
            }
        }
    }

    /// A line as its submenu names it: what the sheet asked for, and the audio
    /// it plays; a line that plays none is named alone, as the unbound menu
    /// names it.
    private func title(of line: BridgeSheetLine) -> String {
        guard let bound = line.bound else { return line.fileReference }
        return String(localized: "\(line.fileReference) → \(bound.name)")
    }

    private func entries(
        of line: BridgeSheetLine,
        listing listed: Listed?
    ) -> [MacMenuEntry] {
        let choices: Choices =
            switch line.choices {
            case .listed(let options): .read(options)
            case .readOnOpen:
                if let listed, listed.line == line.fileReference {
                    listed.choices
                }
                else {
                    .reading
                }
            }
        switch choices {
        case .reading: return [.reading]
        case .unread(let error):
            let words = MacMenuEntry.note(
                String(localized: "Could not read your library")
            )
            guard let error, let details = actions.choices?.onShowDetails
            else { return [words] }
            return [
                words, .item(MacMenuItem("Details…") { details(error) }),
            ]
        case .read(let options):
            return ImportSheetBindingItems(
                line: line,
                options: options,
                onBind: { [actions, sheetId] fileId in
                    actions.bind(sheetId, line.fileReference, fileId)
                }
            )
            .entries
        }
    }
}

/// A caption's open menu of FILE lines. The menu reads the choices of an
/// import candidate's line while it lists them, and shows *Reading…* until core
/// answers.
@MainActor
final class SheetLinesMenu {
    private struct OpenMenu {
        let handle: MacMenuHandle
        let lines: MenuSheetLines
        var reader:
            KeyedDetailReader<BridgeSheetLineOptions, BridgeSheetLineId>?
        var listed: MenuSheetLines.Listed?
    }

    private var open: OpenMenu?

    /// Takes the menu of `lines` that opened, and reads its one line's choices.
    func opened(_ handle: MacMenuHandle, of lines: MenuSheetLines) {
        open = OpenMenu(handle: handle, lines: lines)
        if case .one(let line) = lines.lines { list(line) }
    }

    /// Ends the read of the menu that closed.
    private func closed() {
        open?.reader?.close()
        open = nil
    }

    /// Whether the menu is open, which the button that opens it says.
    var isOpen: Binding<Bool> {
        Binding(
            get: { self.open?.handle.isOpen ?? false },
            set: { if !$0 { self.closed() } }
        )
    }

    /// Reads the choices of `line`, which the open menu lists now. A line
    /// whose submenu opens again keeps the read it has, and reads again after
    /// a failure.
    func list(_ line: BridgeSheetLine) {
        guard case .readOnOpen = line.choices, let open else { return }
        if let listed = open.listed, listed.line == line.fileReference {
            guard case .unread = listed.choices, let reader = open.reader
            else { return }
            show(.reading, for: line.fileReference)
            reader.retry()
            return
        }
        guard let read = open.lines.actions.choices else {
            let bug = logger.reportBug(
                operation: "list a FILE line's choices",
                detail: AppBug("the line has no read of its choices"),
                to: open.lines.bugReports
            )
            show(.unread(DisplayError(bug)), for: line.fileReference)
            return
        }
        show(.reading, for: line.fileReference)
        let reader = open.reader ?? makeReader(read)
        self.open?.reader = reader
        reader.show(
            BridgeSheetLineId(
                candidateKey: read.candidateKey,
                sheetId: open.lines.sheetId,
                fileReference: line.fileReference
            )
        )
    }

    private func makeReader(
        _ read: SheetLineChoicesRead
    ) -> KeyedDetailReader<BridgeSheetLineOptions, BridgeSheetLineId> {
        KeyedDetailReader(
            open: read.open,
            // A line with no audio file to list returns no value.
            onValue: { [weak self] id, value in
                self?.show(.read(value?.options ?? []), for: id.fileReference)
            },
            onError: { [weak self] id, error in
                self?.show(.unread(DisplayError(error)), for: id.fileReference)
            }
        )
    }

    private func show(_ choices: MenuSheetLines.Choices, for line: String) {
        guard var open else { return }
        let listed = MenuSheetLines.Listed(line: line, choices: choices)
        open.listed = listed
        self.open = open
        open.handle.update(open.lines.entries(listing: listed))
    }
}
