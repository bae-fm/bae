import BaeKit
import BaeKitViews
import SwiftUI

/// The Pinning screen's choice of how many releases pin at once: Pins at
/// once over a wide `IosSegmentedControl` of each number from 1 up to
/// `limit`, the `selected` one raised. A tap on another number asks
/// `onSelect` to write it.
public struct IosPinsAtOnce: View {
    @CountsBody(IosPinsAtOnce.self)
    private var countsBody

    private let selected: UInt32
    private let limit: UInt32
    private let onSelect: (UInt32) -> Void

    public init(selected: UInt32, limit: UInt32, onSelect: @escaping (UInt32) -> Void) {
        self.selected = selected
        self.limit = limit
        self.onSelect = onSelect
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            Text("Pins at once")
                .themeText(.body)
                .foregroundStyle(Theme.textPrimary)
            IosSegmentedControl(
                Text("Pins at once"),
                options: Array(1...limit),
                selection: selected,
                onSelect: onSelect,
                wide: true
            ) { Text(verbatim: $0.formatted()) }
        }
        .padding(.top, ThemeSpace.related)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.group)
        .countsLayout(countsBody)
    }
}
