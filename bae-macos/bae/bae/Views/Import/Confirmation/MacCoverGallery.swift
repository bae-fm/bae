import BaeKit
import SwiftUI

/// Shared cover browser. Preview focus is separate from the saved selection.
/// The view draws the content and focused picture that its caller passes in,
/// and counts or finds nothing: the content says which picture is shown, and
/// where it sits among the pictures.
struct MacCoverGallery: View {
    let content: GalleryContent
    /// The picture the person focused last, which the gallery shows while the
    /// content has it.
    @Binding
    var focusedCover: BridgeCoverKey?
    /// The cover the owner has now, which the sheet can't pick again; `nil`
    /// where the gallery shows the saved cover itself.
    let selectedCover: BridgeCoverSelection?
    /// The lightbox's image as it loads, owned by whoever shows the gallery.
    let lightboxLoad: LightboxImageLoad
    /// Whether the gallery opens on the lightbox at the focused picture, not
    /// on its sections.
    var opensOnLightbox = false
    /// Whether the lookup of the catalogs' pictures runs.
    var isLookingUp = false
    /// Why the lookup of the catalogs' pictures failed.
    var lookupFailure: DisplayError?
    var isSaving = false
    var error: DisplayError?
    var onRetry: (() -> Void)?
    var onFindRelease: (() -> Void)?
    let onSelect: (BridgeCoverSelection) -> Void
    let onDone: () -> Void

    @State
    private var showsLightbox = false

    @FocusState
    private var previewFocused: Bool

    private var shown: GalleryPicture? { content.shown(focusedCover) }

    private var gallery: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Change cover", large: true) {
                MacButton("Done", action: onDone)
                    .keyboardShortcut(.cancelAction)
                    .disabled(isSaving)
            }
            HStack(spacing: 0) {
                sections
                MacHairline(axis: .vertical)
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
                spacing: ThemeSpace.section,
                pinnedViews: [.sectionHeaders]
            ) {
                if !content.catalogLinked { unlinked }
                ForEach(content.groups) { group in
                    Section {
                        CoverSectionFlow(
                            spacing: ThemeSpace.edge,
                            rowSpacing: ThemeSpace.section
                        ) {
                            ForEach(group.items) { picture in
                                tile(for: picture)
                            }
                            if group.waiting {
                                MacSpinner("Fetching covers…")
                                    .frame(
                                        width: MacCoverTileLayout.pictureHeight,
                                        height: MacCoverTileLayout.pictureHeight
                                    )
                            }
                        }
                        .padding(.horizontal, ThemeSpace.section)
                    } header: {
                        MacCoverSectionHeading(
                            title: group.title,
                            count: group.items.count
                        )
                    }
                }
                lookupStatus
                    .padding(.horizontal, ThemeSpace.section)
            }
            .padding(.bottom, ThemeSpace.section)
        }
        .coordinateSpace(name: MacCoverSectionHeading.space)
        .frame(maxWidth: .infinity)
    }

    @ViewBuilder
    private var preview: some View {
        VStack(spacing: ThemeSpace.related) {
            MacCoverPreview(
                picture: shown,
                position: shown.flatMap { content.position(of: $0) } ?? 0,
                count: content.pictures.count,
                neighbors: shown.flatMap { content.neighbors(of: $0) },
                canUse: canUse,
                isSaving: isSaving,
                previewFocused: $previewFocused,
                onOpenLightbox: { showsLightbox = true },
                onFocus: { focus($0) },
                onUse: use
            )
            savingSpinner
            if let failure = error {
                MacNotice(error: failure)
            }
        }
    }

    /// Whether Use as cover can save the picture shown: it has a selection,
    /// and the owner's cover is not that selection already.
    private var canUse: Bool {
        guard let selection = shown?.selection else { return false }
        return selection != selectedCover && shown?.isCover != true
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
            // The lightbox is a window over the gallery's frame, so the
            // pointer, Tab and VoiceOver reach only the lightbox while it is
            // open.
            .macLayers(lightboxLayers)
            .onAppear {
                if opensOnLightbox { showsLightbox = true }
            }
            // The preview gets keyboard focus whenever it appears: when the
            // sheet opens, its pictures arrive, or the lightbox closes back
            // to it. The lightbox is a window of its own with its own focus,
            // so this window's focus stays where it was while the lightbox is
            // open, such as on the tile that a double click opened it from.
            .onChange(of: previewShown, initial: true) { _, shown in
                if shown { previewFocused = true }
            }
            .onKeyPress(.leftArrow) {
                guard !showsLightbox else { return .ignored }
                focus(shown.flatMap { content.neighbors(of: $0) }?.previous)
                return .handled
            }
            .onKeyPress(.rightArrow) {
                guard !showsLightbox else { return .ignored }
                focus(shown.flatMap { content.neighbors(of: $0) }?.next)
                return .handled
            }
    }

    private var lightboxLayers: [MacLayer] {
        guard showsLightbox else { return [] }
        return [
            MacLayer(id: "lightbox", cover: .presentingView) { lightbox }
        ]
    }

    @ViewBuilder
    private var lightbox: some View {
        if let place = content.place(shown: focusedCover) {
            MacLightbox(
                place: place,
                load: lightboxLoad,
                onSelect: { focusedCover = $0 },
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
        if let key { focusedCover = key }
    }

    private func tile(for picture: GalleryPicture) -> some View {
        MacCoverTile(
            picture: picture,
            selected: shown?.id == picture.id,
            onFocus: { focusedCover = picture.id },
            onOpenLightbox: { showsLightbox = true }
        )
        .disabled(isSaving)
    }
}

extension MacCoverGallery {
    /// The block that takes the place of the catalogs' sections for a release
    /// no catalog links.
    private var unlinked: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            Text("No linked release")
                .themeText(.heading)
            Text(
                "Link a Discogs or MusicBrainz release to browse its artwork."
            )
            .foregroundStyle(Theme.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
            if let onFindRelease {
                MacButton("Find release…", action: onFindRelease)
                    .disabled(isSaving)
            }
        }
        .padding(.horizontal, ThemeSpace.section)
        .padding(.top, ThemeSpace.section)
    }

    /// The lookup's spinner while it runs and no section shows one, and its
    /// failure with the retry.
    @ViewBuilder
    private var lookupStatus: some View {
        if let lookupFailure {
            MacNotice(
                error: lookupFailure,
                action: onRetry.flatMap {
                    lookupFailure.retryAction(perform: $0)
                }
            )
        }
        else if isLookingUp, content.catalogLinked,
            !content.groups.contains(where: \.waiting)
        {
            HStack(spacing: ThemeSpace.related) {
                MacSpinner("Fetching pictures…")
                Text("Fetching pictures…")
                    .foregroundStyle(Theme.textSecondary)
            }
        }
    }
}

/// A section's heading: its name and its count, which stays at the top of the
/// list on the sheet's background, with a hairline rule under it, while the
/// section's pictures scroll under it.
private struct MacCoverSectionHeading: View {
    /// The name of the scroll view's coordinate space.
    static let space = "cover-sections"

    let title: String
    let count: Int

    /// Whether the heading is at the top of the list, over the pictures.
    @State
    private var stuck = false

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: ThemeSpace.compact) {
                Text(verbatim: title)
                    .themeText(.heading)
                Text(count, format: .number)
                    .themeText(.heading)
                    .fontWeight(.regular)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
                Spacer(minLength: 0)
            }
            .padding(.horizontal, ThemeSpace.section)
            .padding(.vertical, ThemeSpace.related)
            MacHairline()
                .opacity(stuck ? 1 : 0)
        }
        .background(Theme.surfaceElevated)
        .onGeometryChange(for: Bool.self) {
            $0.frame(in: .named(Self.space)).minY <= 0.5
        } action: {
            stuck = $0
        }
    }
}
