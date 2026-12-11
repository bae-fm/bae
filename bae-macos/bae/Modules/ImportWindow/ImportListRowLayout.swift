import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// The frame a Found or Skipped row draws in: the cover at the list's artwork
/// size — the placeholder when there is none, so every row's text lines up —
/// then the row's text, then its trailing column. Its height must not change
/// on selection, which would shift every row below.
struct ImportListRowLayout<Meta: View, Trailing: View>: View {
    @CountsBody(ImportListRowLayout.self)
    private var countsBody

    let coverContent: ImageContent?
    @ViewBuilder
    let meta: () -> Meta
    @ViewBuilder
    let trailing: () -> Trailing

    var body: some View {
        HStack(alignment: .center, spacing: ThemeSpace.related) {
            Artwork(
                content: coverContent,
                pointSize: MacImportRow.coverPointSize,
                cornerRadius: nil
            )
            .frame(
                width: MacImportRow.coverPointSize,
                height: MacImportRow.coverPointSize
            )
            .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
            // The row's text reads before its trailing column, as one
            // group, whichever sits higher.
            meta()
                .accessibilityElement(children: .contain)
                .frame(maxWidth: .infinity, alignment: .leading)
            // The trailing column keeps its place, and the space before it,
            // when it is empty, as the board's does.
            HStack(spacing: 0) { trailing() }
        }
        .padding(.vertical, ThemeSpace.compact)
        .padding(.horizontal, ImportListHierarchyLayout.rowEdgePadding)
        .countsLayout(countsBody)
    }
}

extension ImportListRowLayout where Trailing == EmptyView {
    init(
        coverContent: ImageContent?,
        @ViewBuilder meta: @escaping () -> Meta
    ) {
        self.init(coverContent: coverContent, meta: meta) { EmptyView() }
    }
}

/// A row that names its folder, as the main pane's heading does: one with no
/// release read for it yet, with the caller's accessory after the name.
struct ImportFolderNameLine<Accessory: View>: View {
    @CountsBody(ImportFolderNameLine.self)
    private var countsBody

    let folderName: String
    @ViewBuilder
    let accessory: () -> Accessory

    var body: some View {
        HStack(spacing: ThemeSpace.compact) {
            Image(systemName: "folder")
                .themeIcon(.medium)
                // The board's glyph is a box as wide as its size; the
                // symbol's own advance is wider.
                .frame(width: ThemeIcon.medium.size)
                .foregroundStyle(Theme.textSecondary)
                .accessibilityHidden(true)
            Text(folderName)
                .themeText(.mono)
                .foregroundStyle(.primary)
                .cutLine(.fileName)
            accessory()
                .layoutPriority(1)
        }
        .countsLayout(countsBody)
    }
}

extension ImportFolderNameLine where Accessory == EmptyView {
    init(folderName: String) {
        self.init(folderName: folderName) { EmptyView() }
    }
}

/// The text below the title and artist in an import list row.
struct ImportRowStateText: View {
    @CountsBody(ImportRowStateText.self)
    private var countsBody

    let text: String

    var body: some View {
        Text(verbatim: text)
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .cutLine(.prose)
            .countsLayout(countsBody)
    }
}
