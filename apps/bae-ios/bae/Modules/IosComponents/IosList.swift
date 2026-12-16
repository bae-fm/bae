import BaeKit
import BaeKitViews
import SwiftUI

/// An inset list of `IosRow`s and `IosTextField`s on the grouped background,
/// its corners rounded, with no line between its rows.
///
/// bae draws its own because the system's inset grouped list rounds its
/// corners wider than the design system's card, and is a scroll view of its
/// own where a screen's lists share one.
public struct IosList<Content: View>: View {
    @CountsBody(IosList.self)
    private var countsBody

    private let rows: Rows

    private enum Rows {
        case built(Content)
        case live(@MainActor () -> Content)

        @MainActor
        var value: Content {
            switch self {
            case .built(let content): content
            case .live(let build): build()
            }
        }
    }

    public init(@ViewBuilder content: () -> Content) {
        rows = .built(content())
    }

    /// Read a list's state while drawing its rows.
    public static func liveRows(
        @ViewBuilder _ build: @escaping @MainActor () -> Content
    ) -> Self {
        Self(rows: .live(build))
    }

    private init(rows: Rows) {
        self.rows = rows
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            rows.value
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.surface)
        .clipShape(.rect(cornerRadius: ThemeRadius.card))
        .countsLayout(countsBody)
    }
}
