import BaeKit
import SwiftUI

/// How an `IosSheet`'s bar ends.
enum IosSheetEnd {
    /// A task with fields: Cancel at the start, and the task's action at the
    /// end, dimmed (`off`) until the fields are filled in.
    case action(Text, off: Bool, run: () -> Void)
    /// A sheet that only shows something: Done at the end and no Cancel.
    case done
}

/// The content of a sheet up from the foot of the screen, which the system's
/// sheet presents over a dimmed screen: its grabber, its bar of Cancel, the
/// `title` and its action, or of the title and Done (`end`), and its content.
/// Cancel and Done close the sheet; the action runs, and its caller closes
/// the sheet when the task is done.
///
/// The sheet draws its own grabber and corners, since the system's grabber
/// draws in the system's grey.
struct IosSheet<Content: View>: View {
    private let title: Text
    private let end: IosSheetEnd
    private let content: Content

    @Environment(\.dismiss)
    private var dismiss

    /// The grabber's size, as UIKit's sheet draws it.
    private static var grabberWidth: CGFloat { 36 }
    private static var grabberHeight: CGFloat { 5 }

    init(_ title: Text, end: IosSheetEnd, @ViewBuilder content: () -> Content) {
        self.title = title
        self.end = end
        self.content = content()
    }

    var body: some View {
        VStack(spacing: 0) {
            Capsule()
                .fill(Theme.hairlineStrong)
                .frame(width: Self.grabberWidth, height: Self.grabberHeight)
                .padding(.top, ThemeSpace.compact)
                .accessibilityHidden(true)
            bar
            content
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .foregroundStyle(Theme.textPrimary)
        .presentationDragIndicator(.hidden)
        .presentationCornerRadius(ThemeRadius.panel)
        .presentationBackground(Theme.background)
    }

    /// Cancel, the title and the action, or the title and Done.
    private var bar: some View {
        HStack(spacing: 0) {
            if case .action = end {
                Button {
                    dismiss()
                } label: {
                    Text("Cancel").themeText(.body)
                }
                .buttonStyle(.plain)
                .foregroundStyle(Theme.accent)
            }
            Spacer(minLength: ThemeSpace.group)
            switch end {
            case .action(let label, let isOff, let run):
                Button(action: run) {
                    label.themeText(.heading)
                }
                .buttonStyle(.plain)
                .foregroundStyle(isOff ? Theme.textTertiary : Theme.accent)
                .disabled(isOff)
            case .done:
                Button {
                    dismiss()
                } label: {
                    Text("Done").themeText(.heading)
                }
                .buttonStyle(.plain)
                .foregroundStyle(Theme.accent)
            }
        }
        .overlay {
            title
                .themeText(.heading)
                .lineLimit(1)
                .accessibilityAddTraits(.isHeader)
        }
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
    }
}
