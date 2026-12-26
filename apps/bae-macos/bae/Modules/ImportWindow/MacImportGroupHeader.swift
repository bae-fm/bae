import BaeKit
import BaeKitViews
import SwiftUI

/// A folder group's header: its chevron and name, folding the group open or
/// shut on a click. Its members follow as rows of their own.
struct MacImportGroupHeader: View {
    @CountsBody(MacImportGroupHeader.self)
    private var countsBody

    let group: BridgeTriageGroup
    let expanded: Bool
    let onSetExpanded: (Bool) -> Void
    /// The lines of the header's menu.
    let menu: () -> [MacMenuEntry]

    var body: some View {
        Button {
            onSetExpanded(!expanded)
        } label: {
            HStack(spacing: ImportListHierarchyLayout.headerSpacing) {
                Image(systemName: expanded ? "chevron.down" : "chevron.forward")
                    .themeIcon(ImportListHierarchyLayout.headerChevron)
                    .foregroundStyle(Theme.textTertiary)
                    .frame(width: ImportListHierarchyLayout.headerChevron.size)
                Text(group.name)
                    .themeText(.strong)
                    .foregroundStyle(Theme.textSecondary)
                    .cutLine(.fileName)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, ImportListHierarchyLayout.rowEdgePadding)
            .padding(ImportCandidateTableLayout.headerPadding)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
            .contentShape(Rectangle())
        }
        .buttonStyle(.accentPlain)
        // Opaque, so a header floating over the rows below hides them.
        .background(Theme.surface)
        .macContextMenu { menu() }
        .countsLayout(countsBody)
    }
}
