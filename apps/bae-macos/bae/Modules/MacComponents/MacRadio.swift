import BaeKit
import BaeKitViews
import SwiftUI

/// One choice of a group: a radio, filled when `checked`, then the choice's
/// name with a line under it that says what it is. The group's button around
/// it makes the choice.
struct MacRadio: View {
    @CountsBody(MacRadio.self)
    private var countsBody

    let title: Text
    var note: Text?
    let checked: Bool

    var body: some View {
        // Reserve room for the fixed-size mark so SwiftUI can measure the
        // text without measuring the mark alongside it.
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            title
                .themeText(.body)
            if let note {
                note
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .padding(
            .leading,
            MacRadioMark.side + ThemeSpace.related + ThemeSpace.line
        )
        .frame(
            maxWidth: .infinity,
            minHeight: MacRadioMark.side + ThemeSpace.hairline,
            alignment: .topLeading
        )
        .overlay(alignment: .topLeading) {
            MacRadioMark(checked: checked)
                .padding(.top, ThemeSpace.hairline)
        }
        .contentShape(Rectangle())
        .countsLayout(countsBody)
    }
}
