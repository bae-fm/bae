import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import FormFields
import MacServices
import SwiftUI

/// A value a save name pattern fills in, as the pane's chips offer it.
protocol SaveNameValue: Hashable {
    /// The values the field can read from a chip's pasteboard identifier.
    static var allValues: [Self] { get }
    var label: String { get }
    /// The string a chip drag carries; it never leaves the drag session.
    var dragId: String { get }
}

/// What a piece of a pattern is.
enum SaveNamePieceContent<Value> {
    case value(Value)
    case text(String)
}

/// A piece of a save name pattern: a value, shown as a chip, or the text the
/// person typed.
protocol SaveNamePiece: Hashable {
    associatedtype Value: SaveNameValue
    init(value: Value)
    init(text: String)
    var content: SaveNamePieceContent<Value> { get }
}

extension BridgeSaveNamePreviewPart {
    fileprivate var localizedText: String {
        switch self {
        case .text(let text): text
        case .trackTitle: String(localized: "Track title")
        case .artistName: String(localized: "Artist name")
        case .albumTitle: String(localized: "Album title")
        case .labelName: String(localized: "Label name")
        }
    }
}

struct MacFileNameFieldContainer: View {
    @CountsBody(MacFileNameFieldContainer.self)
    private var countsBody

    enum Kind {
        case file
        case folder
    }

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Outputs.self)
    private var outputs
    @Environment(UiStore.self)
    private var uiStore

    let kind: Kind

    var body: some View {
        field.countsLayout(countsBody)
    }

    @ViewBuilder
    private var field: some View {
        switch kind {
        case .file:
            let pattern = configStore.filenamePattern
            MacFileNameField(
                title: "File name",
                pieces: pattern.pieces,
                note: pattern.note,
                addValues: pattern.addValues,
                setPieces: outputs.setFilenamePieces,
                fail: { uiStore.showError($0) }
            )
        case .folder:
            let pattern = configStore.folderPattern
            MacFileNameField(
                title: "Folder name",
                pieces: pattern.pieces,
                note: pattern.note,
                addValues: pattern.addValues,
                setPieces: outputs.setFolderPieces,
                fail: { uiStore.showError($0) }
            )
        }
    }
}

extension BridgeNamePatternError {
    /// Why the pattern can't make a name, in the field's words.
    var message: String {
        switch self {
        case .empty:
            String(localized: "A name cannot be empty.")
        case .startsWithDot:
            String(localized: "A name cannot start with a dot.")
        case .forbiddenCharacter(let character):
            String(localized: "A name cannot contain “\(character)”.")
        }
    }
}

/// A name pattern Save as… writes with: its title above, the pattern as a
/// field to type in with its values as chips, a preview of a name it makes
/// (the reason it can't make one, while it can't), and an "Add:" row of the
/// values it doesn't hold.
struct MacFileNameField<Piece: SaveNamePiece>: View {
    @CountsBody(MacFileNameField.self)
    private var countsBody

    let title: LocalizedStringKey
    let pieces: [Piece]
    let note: BridgeSaveNameNote
    let addValues: [Piece.Value]?
    /// Store the pattern, in the order the field changes it.
    let setPieces: @MainActor ([Piece]) async throws -> Void
    let fail: @MainActor (Error) -> Void

    /// The values the Add row sends the field.
    @State
    private var adds = PassthroughSubject<Piece.Value, Never>()
    @State
    private var focused = false

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            Text(title)
                .themeText(.body)
            SaveNameField(
                pieces: pieces,
                adds: adds.eraseToAnyPublisher(),
                focused: $focused,
                setPieces: setPieces,
                fail: fail
            )
            .accessibilityLabel(Text(title))
            .modifier(
                FieldChrome(
                    focused: focused,
                    style: .boxedMultiline,
                    invalid: invalid
                )
            )
            // The row aligns by its title's and note's text, not the field's.
            .alignmentGuide(.firstTextBaseline) { $0[.bottom] }
            .alignmentGuide(.lastTextBaseline) { $0[.bottom] }
            switch note {
            case .invalid(let error):
                Text(error.message)
                    .themeText(.detail)
                    .foregroundStyle(Theme.danger)
            case .preview(let parts):
                let name = parts.map(\.localizedText).joined()
                Text(
                    "Preview: \(Text(name).monospaced())"
                )
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            }
            if let addValues {
                addRow(addValues)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    private var invalid: Bool {
        if case .invalid = note { return true }
        return false
    }

    private func addRow(_ values: [Piece.Value]) -> some View {
        // VoiceOver reads the values in the order the row lays them out,
        // which it does not take from the flow layout on its own.
        FlowLayout(spacing: ThemeSpace.compact) {
            Text("Add:")
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
                .accessibilitySortPriority(Double(values.count + 1))
            ForEach(Array(values.enumerated()), id: \.element) { index, value in
                Button(value.label) {
                    adds.send(value)
                }
                .buttonStyle(.accentPlain)
                .themeText(.detail)
                .padding(.horizontal, ThemeSpace.compact)
                .padding(.vertical, ThemeSpace.hairline)
                .overlay(
                    // Inside the chip's edge, as the board's outline is, so
                    // the chip's frame is the chip.
                    RoundedRectangle(cornerRadius: ThemeRadius.chip)
                        .strokeBorder(
                            Theme.hairlineStrong,
                            style: StrokeStyle(lineWidth: 1, dash: [3, 2])
                        )
                )
                .accessibilitySortPriority(Double(values.count - index))
            }
        }
        .accessibilityElement(children: .contain)
        .frame(maxWidth: .infinity, alignment: .leading)
    }

}

extension BridgeSaveFilenamePiece: SaveNamePiece {
    init(value: BridgeSaveFilenameValue) {
        self = .value(value: value)
    }

    init(text: String) {
        self = .text(text: text)
    }

    var content: SaveNamePieceContent<BridgeSaveFilenameValue> {
        switch self {
        case .value(let value): .value(value)
        case .text(let text): .text(text)
        }
    }
}

extension BridgeSaveFolderPiece: SaveNamePiece {
    init(value: BridgeSaveFolderValue) {
        self = .value(value: value)
    }

    init(text: String) {
        self = .text(text: text)
    }

    var content: SaveNamePieceContent<BridgeSaveFolderValue> {
        switch self {
        case .value(let value): .value(value)
        case .text(let text): .text(text)
        }
    }
}

extension BridgeSaveFilenameValue: SaveNameValue {
    static let allValues: [Self] = [
        .trackNumber, .title, .artist, .album, .albumYear, .releaseYear,
        .discNumber, .trackTotal,
    ]

    var label: String {
        switch self {
        case .title: String(localized: "Title")
        case .artist: String(localized: "Artist")
        case .album: String(localized: "Album")
        case .albumYear: String(localized: "Album year")
        case .releaseYear: String(localized: "Release year")
        case .trackNumber: String(localized: "Track №")
        case .discNumber: String(localized: "Disc №")
        case .trackTotal: String(localized: "Track total")
        }
    }

    var dragId: String {
        switch self {
        case .title: "title"
        case .artist: "artist"
        case .album: "album"
        case .albumYear: "albumYear"
        case .releaseYear: "releaseYear"
        case .trackNumber: "trackNumber"
        case .discNumber: "discNumber"
        case .trackTotal: "trackTotal"
        }
    }
}

extension BridgeSaveFolderValue: SaveNameValue {
    static let allValues: [Self] = [
        .artist, .album, .albumYear, .releaseYear, .label, .catalogNumber,
    ]

    var label: String {
        switch self {
        case .artist: String(localized: "Artist")
        case .album: String(localized: "Album")
        case .albumYear: String(localized: "Album year")
        case .releaseYear: String(localized: "Release year")
        case .label: String(localized: "Label")
        case .catalogNumber: String(localized: "Catalog number")
        }
    }

    var dragId: String {
        switch self {
        case .artist: "artist"
        case .album: "album"
        case .albumYear: "albumYear"
        case .releaseYear: "releaseYear"
        case .label: "label"
        case .catalogNumber: "catalogNumber"
        }
    }
}
