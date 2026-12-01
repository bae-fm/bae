import BaeKit
import SwiftUI

/// A section of an album's Details or of a track's Credits: its heading over
/// its rows.
struct MacCreditSection<Rows: View>: View {
    let title: LocalizedStringKey
    @ViewBuilder
    let rows: () -> Rows

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(title)
                .themeText(.heading)
                .padding(.bottom, ThemeSpace.related)
            rows()
        }
        .accessibilityElement(children: .contain)
    }
}

/// A credit row of Details or of a track's Credits.
struct MacDetailsCreditRow: View {
    let credit: BridgeDetailsCredit
    var narrow = false
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        MacCreditRow(narrow: narrow, tracks: credit.tracks.text) {
            MacPeopleText(people: credit.people, onOpen: onOpen)
        } role: {
            Text(verbatim: credit.role.text)
        }
    }
}

/// The Musicians or Production credits of Details or of a track's Credits,
/// left out when there are none.
struct MacCreditsSection: View {
    let title: LocalizedStringKey
    let credits: [BridgeDetailsCredit]
    var narrow = false
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        if !credits.isEmpty {
            MacCreditSection(title: title) {
                ForEach(Array(credits.enumerated()), id: \.offset) {
                    _,
                    credit in
                    MacDetailsCreditRow(
                        credit: credit,
                        narrow: narrow,
                        onOpen: onOpen
                    )
                }
            }
        }
    }
}
