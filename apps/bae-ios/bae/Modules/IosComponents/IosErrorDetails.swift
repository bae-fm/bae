import BaeKit
import BaeKitViews
import SwiftUI
import UIKit

/// An error's details: the chain of causes in mono on a panel, with Copy at
/// its corner, which copies them all.
public struct IosErrorDetails: View {
    @CountsBody(IosErrorDetails.self)
    private var countsBody

    private let details: String

    public init(_ details: String) {
        self.details = details
    }

    public var body: some View {
        Text(verbatim: details)
            .themeText(.mono)
            .foregroundStyle(Theme.textSecondary)
            .multilineTextAlignment(.leading)
            .textSelection(.enabled)
            // Every cause wraps and shows whole, never cut off.
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.vertical, ThemeSpace.related)
            .padding(.leading, ThemeSpace.related + ThemeSpace.line)
            // The lines end where Copy's touch target, inset from the
            // corner, begins, so no text runs under it.
            .padding(.trailing, ThemeSize.hitTarget + ThemeSpace.related)
            .frame(minHeight: ThemeSize.hitTarget, alignment: .top)
            .background(Theme.insetPanel, in: .rect(cornerRadius: ThemeRadius.field))
            .overlay(alignment: .topTrailing) {
                Button {
                    UIPasteboard.general.string = details
                } label: {
                    Image(systemName: "doc.on.doc")
                        .themeIcon(.small)
                        .foregroundStyle(Theme.textSecondary)
                        .frame(width: ThemeSize.hitTarget, height: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text("Copy details"))
                // VoiceOver reads the details before Copy, as the board lists
                // them, wherever the button sits beside the first line.
                .accessibilitySortPriority(-1)
                .padding(ThemeSpace.related)
            }
            // The board's panel has 2 points of margin above it, on top of
            // the alert's spacing.
            .padding(.top, ThemeSpace.line)
            .accessibilityElement(children: .contain)
            .countsLayout(countsBody)
    }
}
