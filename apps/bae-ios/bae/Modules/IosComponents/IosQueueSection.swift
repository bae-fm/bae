import BaeKit
import BaeKitViews
import SwiftUI

/// A queue lane's heading: its `title`, Clear named for the lane it clears
/// (`clear`, such as Clear playing from), and Shuffle, in the accent while
/// on (`shuffled`).
public struct IosQueueSection: View {
    @CountsBody(IosQueueSection.self)
    private var countsBody

    private let title: Text
    private let clear: (label: Text, action: () -> Void)?
    private let shuffle: (isOn: Bool, set: (Bool) -> Void)?

    public init(
        _ title: Text,
        clear: (label: Text, action: () -> Void)? = nil,
        shuffle: (isOn: Bool, set: (Bool) -> Void)? = nil
    ) {
        self.title = title
        self.clear = clear
        self.shuffle = shuffle
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.group) {
            title
                .themeText(.heading)
                .foregroundStyle(Theme.textPrimary)
                .lineLimit(1)
                .accessibilityAddTraits(.isHeader)
                .frame(maxWidth: .infinity, alignment: .leading)
            if let clear {
                IosButton(Text("Clear"), kind: .plain, action: clear.action)
                    .accessibilityLabel(clear.label)
            }
            if let shuffle {
                Button {
                    shuffle.set(!shuffle.isOn)
                } label: {
                    Image(systemName: "shuffle")
                        .themeIcon(.medium)
                        .foregroundStyle(shuffle.isOn ? Theme.accent : Theme.textSecondary)
                        .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(shuffle.isOn ? Text("Turn off shuffle") : Text("Shuffle"))
            }
        }
        .padding(.top, ThemeSpace.section)
        .padding(.bottom, ThemeSpace.compact)
        .padding(.horizontal, ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}
