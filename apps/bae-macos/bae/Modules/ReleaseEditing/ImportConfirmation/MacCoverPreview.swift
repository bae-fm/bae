import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The cover gallery's large preview: the focused picture as large as the
/// stage holds, in its own shape, with its name and source (Discogs' data
/// notice for a Discogs picture), the buttons to
/// step to the picture before or after it with its place among them all, and
/// Use as cover, which is off while the preview shows the saved cover; an empty
/// notice over Use as cover, off, where no picture is focused. A click on the
/// picture opens the lightbox.
struct MacCoverPreview: View {
    @CountsBody(MacCoverPreview.self)
    private var countsBody

    let picture: GalleryPicture?
    /// The picture's place among all pictures, from zero, and how many there
    /// are.
    let position: Int
    let count: Int
    let neighbors: LightboxNeighbors<BridgeCoverKey>?
    /// The page on Discogs that the notice in the place of the picture's source
    /// opens; nil shows the source.
    let discogsPage: URL?
    /// Whether Use as cover can save the picture.
    let canUse: Bool
    let isSaving: Bool
    /// The keyboard focus of the picture button, which the gallery sets.
    var previewFocused: FocusState<Bool>.Binding
    let onOpenLightbox: () -> Void
    /// Focus the picture `key` names, if any.
    let onFocus: (BridgeCoverKey?) -> Void
    let onUse: () -> Void

    /// The height of the stage the picture fits.
    private static let stageHeight: CGFloat = 300

    var body: some View {
        Group {
            if let picture {
                VStack(spacing: ThemeSpace.compact) {
                    Button(action: onOpenLightbox) {
                        Artwork(
                            content: picture.image,
                            contentMode: .fit,
                            pointSize: 800,
                            cornerRadius: nil,
                            turn: .focused
                        )
                        .clipShape(
                            RoundedRectangle(cornerRadius: ThemeRadius.artwork)
                        )
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(PlainButtonLook())
                    .accessibilityLabel(Text("View in lightbox"))
                    .help("View in lightbox")
                    .keyboardShortcut(.space, modifiers: [])
                    // The button takes no focus of its own: the preview takes
                    // the keyboard with the Mac's Keyboard navigation off too,
                    // and is Tab's one stop here.
                    .focusable(false)
                    .focusable()
                    .focusEffectDisabled()
                    .focused(previewFocused)
                    .modifier(PreviewFocusRing())
                    .disabled(isSaving)
                    // The button is as large as its picture, in the middle
                    // of the stage.
                    .frame(maxWidth: .infinity)
                    .frame(height: Self.stageHeight)
                    VStack(spacing: 0) {
                        Text(verbatim: picture.label)
                            .themeText(.heading)
                            .multilineTextAlignment(.center)
                            .textSelection(.enabled)
                            .fixedSize(horizontal: false, vertical: true)
                        if let discogsPage {
                            MacDiscogsDataNotice(page: discogsPage)
                        }
                        else {
                            Text(verbatim: picture.sourceLabel)
                                .themeText(.detail)
                                .foregroundStyle(Theme.textSecondary)
                        }
                    }
                    HStack(spacing: ThemeSpace.related + ThemeSpace.line) {
                        stepButton(
                            "chevron.backward",
                            label: "Previous image",
                            to: neighbors?.previous
                        )
                        Text("\(position + 1) of \(count)")
                            .monospacedDigit()
                            .foregroundStyle(Theme.textSecondary)
                        stepButton(
                            "chevron.forward",
                            label: "Next image",
                            to: neighbors?.next
                        )
                    }
                    .buttonStyle(.accentPlain)
                    .disabled(neighbors == nil || isSaving)
                    useAsCover
                }
            }
            else {
                MacContentUnavailable(title: "No cover art available") {
                    useAsCover
                }
            }
        }
        .countsLayout(countsBody)
    }

    private var useAsCover: some View {
        MacButton("Use as cover", kind: .primary, action: onUse)
            .keyboardShortcut(.defaultAction)
            .disabled(!canUse || isSaving)
    }

    /// A step to the neighbouring picture: the board's 12 by 16 plain button.
    private func stepButton(
        _ symbol: String,
        label: LocalizedStringKey,
        to neighbor: BridgeCoverKey?
    ) -> some View {
        Button {
            onFocus(neighbor)
        } label: {
            Image(systemName: symbol)
                .frame(width: 12, height: 16)
                .contentShape(Rectangle())
        }
        .accessibilityLabel(Text(label))
    }
}

/// The preview's ring. The focus is read here, through a state of the ring's
/// own, so that a move of the focus runs this body and neither the preview's
/// nor the gallery's. The gallery gives the preview the keyboard as it opens,
/// which the board draws with no ring, so the ring shows only while Keyboard
/// navigation is on.
private struct PreviewFocusRing: ViewModifier {
    @FocusState
    private var focused: Bool

    @Environment(\.keyboardNavigation)
    private var keyboardNavigation

    func body(content: Content) -> some View {
        content
            .focused($focused)
            .accentFocusRing(
                focused && keyboardNavigation.isOn,
                cornerRadius: ThemeRadius.artwork
            )
    }
}
