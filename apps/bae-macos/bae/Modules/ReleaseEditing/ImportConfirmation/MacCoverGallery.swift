import AppKit
import BaeKit
import BaeKitViews
import Combine
import MacComponents
import MacServices
import SwiftUI

/// The **Find release…** that the cover browser offers.
public struct MacFindRelease {
    let action: () -> Void
    /// Whether the button takes a click.
    let enabled: Reading<Bool>

    public init(
        action: @escaping () -> Void,
        enabled: Reading<Bool> = .value(true)
    ) {
        self.action = action
        self.enabled = enabled
    }
}

/// Shared cover browser. Preview focus is separate from the saved selection.
/// The view draws the content and focused picture that its caller passes in,
/// and counts or finds nothing: the content says which picture is shown, and
/// where it sits among the pictures.
struct MacCoverGallery: View {
    @CountsBody(MacCoverGallery.self)
    private var countsBody

    let content: GalleryContent?
    /// Show the picture `key` names: a new request on the gallery's read.
    let onFocus: (BridgeCoverKey) -> Void
    /// The lightbox's image as it loads, owned by whoever shows the gallery.
    let lightboxLoad: LightboxImageLoad
    /// Opening a file from Images starts in the lightbox at that picture.
    @State
    var showsLightbox = false
    /// Whether the lookup of the catalogs' pictures runs.
    var isLookingUp = false
    /// Why the lookup of the catalogs' pictures failed.
    var lookupFailure: DisplayError?
    var isSaving = false
    var error: DisplayError?
    /// Each failed read of the pictures, which closes the lightbox so that
    /// the gallery under it says why.
    var readFailures: AnyPublisher<Void, Never> = Empty().eraseToAnyPublisher()
    var onRetry: (() -> Void)?
    var findRelease: MacFindRelease?
    let onSelect: (BridgeCoverSelection) -> Void
    let onDone: () -> Void

    /// Whether the list of sections is scrolled from its top.
    @State
    private var scrolled = false

    @FocusState
    private var previewFocused: Bool

    private var shown: GalleryPicture? { content?.shown?.picture }

    private var gallery: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Change cover", large: true) {
                MacButton("Done", action: onDone)
                    .keyboardShortcut(.cancelAction)
                    .disabled(isSaving)
            }
            HStack(alignment: .top, spacing: 0) {
                sections
                MacDivider(axis: .vertical)
                preview
                    .frame(width: 400)
                    .frame(maxHeight: .infinity, alignment: .top)
                    .padding(ThemeSpace.section)
                    .background(Theme.well)
            }
        }
    }

    private var sections: some View {
        ScrollView {
            LazyVStack(
                alignment: .leading,
                spacing: 0,
                pinnedViews: [.sectionHeaders]
            ) {
                // A catalog whose list is still to arrive and that has no
                // picture is no group: the fetching line stands in its place.
                ForEach(content?.groups ?? []) { group in
                    Section {
                        // One child of the lazy stack for a section: it
                        // estimates the height of the children it has not
                        // built from those it has.
                        VStack(alignment: .leading, spacing: 0) {
                            CoverSectionFlow(
                                spacing: ThemeSpace.edge,
                                rowSpacing: ThemeSpace.section
                            ) {
                                ForEach(group.items) { picture in
                                    tile(for: picture)
                                        .keptPicture(picture.id)
                                }
                            }
                            .padding(.horizontal, ThemeSpace.section)
                            .padding(.top, ThemeSpace.inline)
                            if let page = group.discogsPage {
                                MacDiscogsDataNotice(page: page)
                                    .padding(.horizontal, ThemeSpace.section)
                                    .padding(.top, ThemeSpace.related)
                            }
                        }
                    } header: {
                        MacCoverSectionHeading(
                            title: group.title,
                            count: group.count,
                            scrolled: scrolled
                        )
                    }
                }
                catalogStatus
                    .padding(.horizontal, ThemeSpace.section)
                    .padding(.top, ThemeSpace.section)
            }
            .padding(.bottom, ThemeSpace.section)
            .coordinateSpace(name: KeptTopPicture.space)
        }
        .modifier(KeepsTopPicture(sections: content?.groups ?? []))
        .coordinateSpace(name: MacCoverSectionHeading.space)
        .onScrollGeometryChange(for: Bool.self) {
            $0.contentOffset.y + $0.contentInsets.top > 0.5
        } action: { _, isScrolled in
            scrolled = isScrolled
        }
        .frame(maxWidth: .infinity)
    }

    @ViewBuilder
    private var preview: some View {
        VStack(spacing: ThemeSpace.related) {
            if let content {
                MacCoverPreview(
                    picture: shown,
                    position: Int(content.shown?.position ?? 0),
                    count: Int(content.shown?.total ?? 0),
                    neighbors: content.shown?.neighbors,
                    discogsPage: content.shown?.discogsPage,
                    canUse: shown?.selection != nil,
                    isSaving: isSaving,
                    previewFocused: $previewFocused,
                    onOpenLightbox: { showsLightbox = true },
                    onFocus: { focus($0) },
                    onUse: use
                )
            }
            savingSpinner
            if let failure = error {
                MacNotice(error: failure)
            }
        }
    }

    private func use() {
        if let selection = shown?.selection { onSelect(selection) }
    }

    /// Saving can download a remote cover, or read a release's image from
    /// its storage. While no save runs, the spinner stays in the layout but is
    /// hidden, which also takes it out of the accessibility tree: SwiftUI's
    /// `accessibilityHidden` does not reach AppKit's progress indicator.
    @ViewBuilder
    private var savingSpinner: some View {
        let spinner = MacSpinner(
            Text(
                "Saving the cover…",
                comment:
                    "Cover picker, while bae saves the cover picked, which can mean downloading it from a catalog or reading it from the release's storage."
            )
        )
        if isSaving {
            spinner
        }
        else {
            spinner.hidden()
        }
    }

    var body: some View {
        gallery
            .background(Theme.surfaceElevated)
            // The lightbox is a window over the gallery's frame, so the
            // pointer, Tab and VoiceOver reach only the lightbox while it is
            // open.
            .macLayers(lightboxLayers)
            .onReceive(readFailures) { showsLightbox = false }
            // The preview gets keyboard focus whenever it appears: when the
            // sheet opens, its pictures arrive, or the lightbox closes back
            // to it. The lightbox is a window of its own with its own focus,
            // so this window's focus stays where it was while the lightbox is
            // open, such as on the tile that a double click opened it from.
            .onChange(of: previewShown, initial: true) { _, shown in
                if shown { previewFocused = true }
            }
            .onPictureArrowKeys(
                previous: { step(to: content?.shown?.neighbors?.previous) },
                next: { step(to: content?.shown?.neighbors?.next) }
            )
            .countsLayout(countsBody)
    }

    private var lightboxLayers: [MacLayer] {
        guard showsLightbox, let content else { return [] }
        return [
            MacLayer(id: "lightbox", cover: .presentingView) {
                lightbox(content)
            }
        ]
    }

    @ViewBuilder
    private func lightbox(_ content: GalleryContent) -> some View {
        if let place = content.place {
            MacLightbox(
                place: place,
                load: lightboxLoad,
                onSelect: onFocus,
                onDismiss: { showsLightbox = false }
            )
        }
        else {
            VStack(spacing: ThemeSpace.group) {
                MacContentUnavailable(title: "No cover art available")
                MacButton("Done") { showsLightbox = false }
                    .keyboardShortcut(.cancelAction)
            }
        }
    }

    private var previewShown: Bool {
        !showsLightbox && shown != nil
    }

    /// Focus the picture `key` names, if any.
    private func focus(_ key: BridgeCoverKey?) {
        if let key { onFocus(key) }
    }

    /// An arrow's step to the picture `key` names, which an open lightbox
    /// takes for itself. While a save runs the preview keeps the picture it
    /// saves.
    private func step(to key: BridgeCoverKey?) -> KeyPress.Result {
        guard !showsLightbox else { return .ignored }
        if !isSaving { focus(key) }
        return .handled
    }

    private func tile(for picture: GalleryPicture) -> some View {
        MacCoverTile(
            picture: picture,
            selected: shown?.id == picture.id,
            onFocus: { onFocus(picture.id) },
            onOpenLightbox: { showsLightbox = true }
        )
        .disabled(isSaving)
    }
}

extension MacCoverGallery {
    /// What stands in the place of the catalogs' sections: the failed lookup
    /// with its retry, also where the lookup before it found no link, the
    /// block that says no catalog links the release, or the line that says the
    /// lookup runs.
    @ViewBuilder
    private var catalogStatus: some View {
        if let lookupFailure {
            MacNotice(
                error: lookupFailure,
                action: onRetry.flatMap {
                    lookupFailure.retryAction(perform: $0)
                }
            )
        }
        else if let content, !content.catalogLinked {
            VStack(alignment: .leading, spacing: ThemeSpace.related) {
                Text("No linked release")
                    .themeText(.heading)
                MacBalancedText(
                    text: String(
                        localized:
                            "Link a Discogs or MusicBrainz release to browse its artwork."
                    ),
                    role: .body,
                    color: NSColor(Theme.textSecondary),
                    alignment: .natural,
                    maxWidth: .infinity
                )
                if let findRelease {
                    MacButton("Find release…", action: findRelease.action)
                        .disabled(isSaving)
                        .enabled(while: findRelease.enabled)
                }
            }
        }
        else if isLookingUp || content?.isWaiting == true
            || (content == nil && error == nil)
        {
            MacSpinner("Fetching pictures…")
        }
    }
}

/// A section's heading: its name and its count, which stays at the top of the
/// list on the sheet's background, with a hairline rule under it, while the
/// section's pictures scroll under it.
private struct MacCoverSectionHeading: View {
    @CountsBody(MacCoverSectionHeading.self)
    private var countsBody

    /// The name of the scroll view's coordinate space.
    nonisolated static let space = "cover-sections"

    let title: String
    let count: Int
    /// Whether the list is scrolled from its top, where the first heading
    /// stands with no picture under it.
    let scrolled: Bool

    /// Whether the heading is at the top of the list.
    @State
    private var atTop = false

    var body: some View {
        HStack(spacing: 0) {
            MacHeadingCount(
                title: Text(verbatim: title),
                count: Text(count, format: .number).monospacedDigit()
            )
            Spacer(minLength: 0)
        }
        .padding(.horizontal, ThemeSpace.section)
        .padding(.top, ThemeSpace.section)
        .padding(.bottom, ThemeSpace.related)
        // The rule takes none of the layout.
        .overlay(alignment: .bottom) {
            MacDivider()
                .opacity(atTop && scrolled ? 1 : 0)
        }
        .background(Theme.surfaceElevated)
        .onGeometryChange(for: Bool.self) {
            $0.frame(in: .named(Self.space)).minY <= 0.5
        } action: {
            atTop = $0
        }
        .countsLayout(countsBody)
    }
}
