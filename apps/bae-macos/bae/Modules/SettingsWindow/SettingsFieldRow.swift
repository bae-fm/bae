import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// A settings row with a second line under its title, and a control at the
/// trailing edge.
struct SettingsFieldRow<Second: View, Control: View>: View {
    @CountsBody(SettingsFieldRow.self)
    private var countsBody

    let title: LocalizedStringKey
    @ViewBuilder
    let second: Second
    @ViewBuilder
    let control: Control

    var body: some View {
        HStack(alignment: .center, spacing: 0) {
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                Text(title)
                second
            }
            // The words keep their line while the control beside them takes
            // what is left.
            .layoutPriority(1)
            // VoiceOver reads the title and its note before the control,
            // though a tall control starts higher than the note. The priority
            // orders them only as one container.
            .accessibilityElement(children: .contain)
            .accessibilitySortPriority(1)
            Spacer(minLength: ThemeSpace.group)
            control
        }
        .countsLayout(countsBody)
    }
}

/// A row's second line when something is wrong at that row, in the problem's
/// tone.
struct ProblemNote: View {
    @CountsBody(ProblemNote.self)
    private var countsBody

    let text: LocalizedStringKey
    let tone: StatusTone

    init(_ text: LocalizedStringKey, tone: StatusTone = .danger) {
        self.text = text
        self.tone = tone
    }

    var body: some View {
        Text(text)
            .themeText(.detail)
            .foregroundStyle(tone.color)
            .countsLayout(countsBody)
    }
}

/// Where a server on this Mac is connected to, under the row that chooses its
/// network: one address after the words, or a bullet for each of several, each
/// with its network's name.
struct ConnectAddresses: View {
    struct Address: Hashable {
        /// The address as it is copied.
        let text: String
        /// The name of its network.
        let network: String?
    }

    @CountsBody(ConnectAddresses.self)
    private var countsBody

    /// The words before one address.
    let one: LocalizedStringKey
    /// The words over a list of them.
    let several: LocalizedStringKey
    let addresses: [Address]
    let copy: @MainActor (String) -> Void

    /// How far the list is indented.
    private static let bulletIndent: CGFloat = 16

    var body: some View {
        Group {
            if addresses.count == 1, let address = addresses.first {
                HStack(spacing: ThemeSpace.inline) {
                    Text(one)
                    HoverCopyText(text: address.text, copy: copy)
                }
            }
            else if !addresses.isEmpty {
                VStack(alignment: .leading, spacing: 0) {
                    Text(several)
                    // A list under the words: the bullets hang in the 16
                    // points the addresses are indented by.
                    VStack(alignment: .leading, spacing: 0) {
                        ForEach(addresses, id: \.self, content: bullet)
                    }
                    .padding(.top, 2)
                }
            }
        }
        .themeText(.detail)
        .foregroundStyle(Theme.textSecondary)
        .countsLayout(countsBody)
    }

    private func bullet(_ address: Address) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: ThemeSpace.inline) {
            Text(verbatim: "•")
                .frame(
                    width: Self.bulletIndent - ThemeSpace.inline,
                    alignment: .trailing
                )
                .accessibilityHidden(true)
            HoverCopyText(
                text: address.text,
                after: address.network.map { "(\($0))" },
                copy: copy
            )
        }
    }
}
