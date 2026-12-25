import BaeKit
import BaeKitViews
import SwiftUI

/// One file of a release on one line: its name in mono, the damage after the
/// name in the warning colour behind the warning glyph when the file is
/// damaged, and its size at the right. Given `onOpen`, the whole line is one
/// button that opens the file. An audition puts its Play or Stop button
/// before the size.
struct MacReleaseFileRow: View {
    @CountsBody(MacReleaseFileRow.self)
    private var countsBody

    let name: String
    let size: String
    var damage: String?
    var onOpen: (() -> Void)?
    var audition: SourceAudition?

    var body: some View {
        Group {
            if let onOpen {
                Button(action: onOpen) {
                    content
                }
                .buttonStyle(.accentPlain)
                .accessibilityLabel(Text(verbatim: name))
                // The button reads for the texts inside it.
                .accessibilityValue(
                    Text(
                        verbatim: [damage, size].compactMap { $0 }.commaLine
                    )
                )
            }
            else {
                content
            }
        }
        .countsLayout(countsBody)
    }

    private var content: some View {
        HStack(spacing: ThemeSpace.group) {
            Text(name)
                .themeText(.mono)
                .cutLine(.fileName)
            if let damage {
                HStack(spacing: ThemeSpace.inline) {
                    StatusGlyph(.warning)
                        .themeIcon(.small)
                        .accessibilityHidden(true)
                    Text(damage)
                        .themeText(.detail)
                        .foregroundStyle(Theme.warning)
                }
                .fixedSize()
            }
            Spacer(minLength: 0)
            if let audition {
                SourceAuditionButton(audition: audition)
            }
            Text(size)
                .themeText(.cell)
                .foregroundStyle(Theme.textTertiary)
                // A squeezed row truncates the name, never wraps the size.
                .fixedSize()
        }
        .padding(.horizontal, ThemeSpace.line)
        .padding(.vertical, ThemeSpace.related)
        .contentShape(Rectangle())
    }
}
