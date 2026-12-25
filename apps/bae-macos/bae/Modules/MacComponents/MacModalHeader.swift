import BaeKit
import BaeKitViews
import SwiftUI

/// A modal's header: the title (22 point with `large`), a second line under
/// it where the modal has one, and `buttons` at the trailing edge, with a
/// divider under them.
public struct MacModalHeader<Buttons: View>: View {
    @CountsBody(MacModalHeader.self)
    private var countsBody

    let title: Text
    var subtitle: String?
    var large = false
    @ViewBuilder
    var buttons: () -> Buttons

    public init(
        title: LocalizedStringKey,
        subtitle: String? = nil,
        large: Bool = false,
        @ViewBuilder buttons: @escaping () -> Buttons
    ) {
        self.title = Text(title)
        self.subtitle = subtitle
        self.large = large
        self.buttons = buttons
    }

    /// A header titled with words that are not the app's own, such as an
    /// album's title.
    public init(
        verbatim title: String,
        subtitle: String? = nil,
        large: Bool = false,
        @ViewBuilder buttons: @escaping () -> Buttons
    ) {
        self.title = Text(verbatim: title)
        self.subtitle = subtitle
        self.large = large
        self.buttons = buttons
    }

    public var body: some View {
        VStack(spacing: 0) {
            content
            MacDivider()
        }
        // A title that wraps starts where the header does, whatever the view
        // that presents the modal does with its own lines.
        .multilineTextAlignment(.leading)
        .countsLayout(countsBody)
    }

    private var content: some View {
        HStack(spacing: ThemeSpace.related) {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                // VoiceOver reads the title and the line under it before the
                // buttons, which sit level with the title's middle.
                title
                    .themeText(large ? .title : .heading)
                    .accessibilitySortPriority(1)
                if let subtitle {
                    Text(subtitle)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                        .lineLimit(1)
                        .accessibilitySortPriority(1)
                }
            }
            Spacer()
            buttons()
        }
        // The sort priorities above order the header's own elements. Without
        // this group they order the title and line against every element in
        // the window, and VoiceOver reads them before the page under the
        // modal.
        .accessibilityElement(children: .contain)
        .padding(.vertical, ThemeSpace.group + ThemeSpace.line)
        .padding(.horizontal, ThemeSpace.edge)
    }
}
