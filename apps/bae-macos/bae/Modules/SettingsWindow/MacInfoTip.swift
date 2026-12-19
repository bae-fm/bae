import BaeKit
import BaeKitViews
import SwiftUI

/// An ⓘ after a row's title that opens a popover explaining the row when it
/// is clicked, as macOS Settings does beside a setting that needs explaining.
struct MacInfoTip<Content: View>: View {
    @CountsBody(MacInfoTip.self)
    private var countsBody

    let label: LocalizedStringKey
    @ViewBuilder
    let content: Content

    @State
    private var isShowing = false

    var body: some View {
        Button {
            isShowing = true
        } label: {
            Image(systemName: "info.circle")
                .foregroundStyle(Theme.textSecondary)
        }
        .buttonStyle(.accentPlain)
        .accessibilityLabel(Text(label))
        .macPopover(isPresented: $isShowing, arrowEdge: .bottom) {
            MacInfoTipPopover { content }
        }
        .countsLayout(countsBody)
    }
}

/// What a `MacInfoTip`'s popover shows: its paragraphs, one under the other.
struct MacInfoTipPopover<Content: View>: View {
    @CountsBody(MacInfoTipPopover.self)
    private var countsBody

    @ViewBuilder
    let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            content
        }
        .themeText(.body)
        .foregroundStyle(Theme.textSecondary)
        .frame(width: 280, alignment: .leading)
        .padding(ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}

/// What Search MusicBrainz's ⓘ says.
struct MusicBrainzInfoTip: View {
    @CountsBody(MusicBrainzInfoTip.self)
    private var countsBody

    var body: some View {
        MacInfoTip(label: "About MusicBrainz") {
            MusicBrainzInfoText()
        }
        .countsLayout(countsBody)
    }
}

/// The paragraphs about MusicBrainz.
struct MusicBrainzInfoText: View {
    @CountsBody(MusicBrainzInfoText.self)
    private var countsBody

    var body: some View {
        Group {
            MacLinkedText(
                AttributedString(
                    localized:
                        "[MusicBrainz](https://musicbrainz.org) is an open music database that anyone can add to and edit."
                ),
                text: .body,
                linkColor: Theme.accent,
                wordColor: Theme.textSecondary
            )
            Text("It needs no account or key.")
        }
        .countsLayout(countsBody)
    }
}

/// What Search Discogs's ⓘ says.
struct DiscogsInfoTip: View {
    @CountsBody(DiscogsInfoTip.self)
    private var countsBody

    var body: some View {
        MacInfoTip(label: "About Discogs") {
            DiscogsInfoText()
        }
        .countsLayout(countsBody)
    }
}

/// The paragraphs about Discogs.
struct DiscogsInfoText: View {
    @CountsBody(DiscogsInfoText.self)
    private var countsBody

    var body: some View {
        Group {
            MacLinkedText(
                AttributedString(
                    localized:
                        "[Discogs](https://www.discogs.com) is a music database with detailed release info."
                ),
                text: .body,
                linkColor: Theme.accent,
                wordColor: Theme.textSecondary
            )
            VStack(alignment: .leading, spacing: 0) {
                MacLinkedText(
                    AttributedString(
                        localized:
                            "To connect, [get your free API key](https://www.discogs.com/settings/developers)."
                    ),
                    text: .body,
                    linkColor: Theme.accent,
                    wordColor: Theme.textSecondary
                )
                Text("Your key is kept in this Mac’s keychain.")
            }
        }
        .countsLayout(countsBody)
    }
}
