import BaeKit
import BaeKitViews
import SwiftUI

/// A screen with nothing to show: its one sentence (`title`) centred in what
/// is left of the screen in secondary text, and its actions under it.
///
/// bae draws its own because the system's ContentUnavailableView sets its
/// title as a bold heading, where the design system's is a quiet sentence.
public struct IosContentUnavailable<Actions: View>: View {
    @CountsBody(IosContentUnavailable.self)
    private var countsBody

    private let title: Text
    private let actions: Actions

    public init(_ title: Text, @ViewBuilder actions: () -> Actions) {
        self.title = title
        self.actions = actions()
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.group) {
            title
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
                .multilineTextAlignment(.center)
            Group(subviews: actions) { buttons in
                if !buttons.isEmpty {
                    HStack(spacing: ThemeSpace.related) { buttons }
                }
            }
        }
        .padding(ThemeSpace.page)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}

extension IosContentUnavailable where Actions == EmptyView {
    public init(_ title: Text) {
        self.init(title) { EmptyView() }
    }
}
