import BaeKit
import BaeKitViews
import SwiftUI

/// The head of the Storage settings: the total on this iPhone at the title's
/// size, the bar of its parts in their shares, and an `IosUsageKey` for each
/// part, wrapping onto as many lines as they need.
public struct IosStorageUsage: View {
    @CountsBody(IosStorageUsage.self)
    private var countsBody

    private let usage: StorageUsage

    public init(usage: StorageUsage) {
        self.usage = usage
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.inline) {
                Text(verbatim: usage.total.fileSizeText)
                    .themeText(.title)
                    .foregroundStyle(Theme.textPrimary)
                Text("on this iPhone")
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
            .accessibilityElement(children: .combine)
            StorageUsageBar(usage: usage)
            FlowLayout(spacing: ThemeSpace.group, rowSpacing: ThemeSpace.inline) {
                ForEach(usage.segments) { segment in
                    IosUsageKey(
                        color: segment.kind.color,
                        title: segment.kind.title,
                        size: segment.bytes.fileSizeText
                    )
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}
