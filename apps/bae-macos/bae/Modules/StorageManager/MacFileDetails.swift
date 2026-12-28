import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// The details of the file selected in the storage inspector: its name, the
/// folder it sits in, what kind of file it is, its audio format and its size,
/// with the button that closes them, under a line that parts them from the
/// list above. It is equal to another while both show the same file, so the
/// inspector can draw again around it and leave it as it is.
struct MacFileDetails: View, @MainActor Equatable {
    @CountsBody(MacFileDetails.self)
    private var countsBody

    let file: BridgeFile
    let onClose: () -> Void

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.file == rhs.file
    }

    /// The inset above the details, under the line.
    private static let topInset: CGFloat = 14

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            HStack(alignment: .top, spacing: ThemeSpace.related) {
                Text(file.name)
                    .themeText(.heading)
                    .cutLine(.fileName)
                    .frame(maxWidth: .infinity, alignment: .leading)
                Button(action: onClose) {
                    Image(systemName: "xmark.circle")
                        .themeIcon(.medium)
                        .foregroundStyle(Theme.textSecondary)
                }
                .buttonStyle(.accentPlain)
                .accessibilityLabel(Text("Close file details"))
                .help(Text("Close file details"))
            }
            MacFactsGrid {
                if let folder = file.folder {
                    MacFact("Folder") { Text(folder) }
                }
                MacFact("Kind") { Text(verbatim: file.kind.text) }
                if let format = file.audioFormat {
                    MacFact("Format") { Text(format.text) }
                }
                MacFact("Size") {
                    Text(file.fileSizeText).monospacedDigit()
                }
            }
        }
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.top, ThemeSpace.hairline + Self.topInset)
        .padding(.bottom, ThemeSpace.edge)
        .frame(maxWidth: .infinity, alignment: .leading)
        .overlay(alignment: .top) { MacDivider() }
        .background(Theme.surfaceElevated)
        .countsLayout(countsBody)
    }
}
