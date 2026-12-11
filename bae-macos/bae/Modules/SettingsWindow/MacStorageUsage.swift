import BaeKit
import BaeKitViews
import SwiftUI

/// How much this Mac keeps: the total, one bar split by kind, and a line for
/// each kind with its size. Draws what it is given and reads nothing else.
struct MacStorageUsage: View {
    @CountsBody(MacStorageUsage.self)
    private var countsBody

    let usage: StorageUsage

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.inline) {
                Text(verbatim: usage.total.fileSizeText)
                    .themeText(.figure)
                Text("on this Mac")
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
            }
            StorageUsageBar(usage: usage)
            legend
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    private var legend: some View {
        FlowLayout(spacing: ThemeSpace.group, rowSpacing: ThemeSpace.inline) {
            ForEach(usage.segments) { segment in
                MacUsageKey(
                    color: segment.kind.color,
                    title: segment.kind.title,
                    size: segment.bytes.fileSizeText
                )
            }
        }
    }
}
