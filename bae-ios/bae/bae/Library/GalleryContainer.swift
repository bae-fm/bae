import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("GalleryContainer")

/// A release's gallery, full screen over the album page: the pictures core
/// gives the release, grouped by source, open on the release's cover. The
/// person swipes between them or taps a thumbnail in the strip, pinches or
/// double-taps one to zoom, and closes it with Close, a tap off the pictures
/// or a drag down.
struct GalleryContainer: View {
    let releaseId: String
    /// The release whose art the pictures show, which VoiceOver names them
    /// by.
    let title: String

    @Environment(Library.self)
    private var library
    @Environment(\.dismiss)
    private var dismiss
    /// The error behind a failed picture or read, while its Details show.
    @State
    private var details: DisplayError?

    var body: some View {
        DetailReadContainer(id: releaseId, open: library.releaseGallery) { state, retry in
            switch state {
            case .reading:
                IosLightbox(label: title, onClose: { dismiss() }) {
                    IosLightboxWait()
                }
            case .read(let gallery):
                // A release with no picture has no gallery to open.
                if let pictures = ReleaseGalleryPictures(gallery) {
                    GalleryPager(
                        title: title,
                        gallery: pictures,
                        onDetails: { details = $0 },
                        onClose: { dismiss() }
                    )
                }
                else {
                    Color.clear.onAppear { dismiss() }
                }
            case .missing:
                Color.clear.onAppear { dismiss() }
            case .failed(let error):
                IosLightbox(label: title, onClose: { dismiss() }) {
                    IosLightboxFailure(retry: retry, details: { details = error })
                }
            }
        }
        .overlay {
            if let details {
                FailureAlert(
                    details,
                    isPresented: Binding(
                        get: { self.details != nil },
                        set: { if !$0 { self.details = nil } }
                    )
                )
            }
        }
    }
}

/// A gallery that has read its pictures: the pager over them and the strip
/// under it. The shown picture is named by its id, so a read that changes
/// the pictures keeps the person on the one they look at.
private struct GalleryPager: View {
    let title: String
    let gallery: ReleaseGalleryPictures
    let onDetails: (DisplayError) -> Void
    let onClose: () -> Void

    /// The picture the person moved to; nil until they move, which shows
    /// the cover.
    @State
    private var chosen: String?

    var body: some View {
        let shown = shownPicture.id
        IosLightbox(
            label: shownPicture.name,
            onClose: onClose,
            content: {
                TabView(selection: Binding(get: { shown }, set: { chosen = $0 })) {
                    ForEach(gallery.pictures) { picture in
                        GalleryPage(
                            content: picture.content,
                            title: title,
                            shown: picture.id == shown,
                            onDetails: onDetails,
                            onDismiss: onClose
                        )
                        .tag(picture.id)
                    }
                }
                .tabViewStyle(.page(indexDisplayMode: .never))
                .ignoresSafeArea()
            },
            strip: {
                gallery.showsStrip
                    ? IosGalleryStrip(groups: gallery.groups, shown: shown) { chosen = $0 }
                    : nil
            }
        )
    }

    /// The picture shown: the one the person moved to while the read still
    /// has it, else the cover, else the first.
    private var shownPicture: GalleryPicture {
        if let chosen, let picture = gallery.picture(chosen) { return picture }
        return gallery.cover ?? gallery.pictures[0]
    }
}

/// One gallery item: the picture decoded to fit the screen, which zooms
/// from core's tiles; the spinner while it loads; and the failure notice
/// when it does not load or zoom.
private struct GalleryPage: View {
    let content: ImageContent
    let title: String
    /// Whether the page is the one the person looks at, whose load goes
    /// ahead of a page a swipe brings in.
    let shown: Bool
    let onDetails: (DisplayError) -> Void
    let onDismiss: () -> Void

    @Environment(ImageStore.self)
    private var images
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.displayScale)
    private var displayScale
    /// The longer side of the page, which the picture is decoded to fit; 0
    /// until it is laid out.
    @State
    private var side: CGFloat = 0
    /// The load a Retry started, which the next Retry or a new size
    /// replaces.
    @State
    private var retrying: Task<Void, Never>?
    @State
    private var phase = Phase.loading
    @State
    private var turn = ImageTurn(.visible)

    enum Phase {
        case loading
        case loaded(DecodedImage)
        case failed(LightboxFailure)
    }

    var body: some View {
        ZStack {
            Color.clear
            switch phase {
            case .loading:
                IosLightboxWait()
            case .loaded(let fit):
                IosZoomablePicture(
                    picture: content.tiledSource,
                    fit: fit,
                    label: title,
                    shown: shown,
                    images: images,
                    bugReporter: bugReports,
                    onFailure: { phase = .failed($0) },
                    onDismiss: onDismiss
                )
            case .failed(let failure):
                failed(failure)
            }
        }
        .contentShape(Rectangle())
        .onTapGesture(perform: onDismiss)
        .onGeometryChange(for: CGFloat.self) {
            max($0.size.width, $0.size.height)
        } action: {
            side = $0
        }
        .onChange(of: shown, initial: true) { _, shown in
            turn.set(shown ? .focused : .visible)
        }
        .task(id: side) {
            retrying?.cancel()
            await load()
        }
        .onDisappear { retrying?.cancel() }
    }

    private func failed(_ failure: LightboxFailure) -> IosLightboxFailure {
        let retry: (() -> Void)? = failure.offersRetry ? { self.retry() } : nil
        let details: (() -> Void)? = failure.error.map { error in { onDetails(error) } }
        return IosLightboxFailure(retry: retry, details: details)
    }

    /// Load the picture again, which builds the picture and its tiles anew.
    private func retry() {
        retrying?.cancel()
        retrying = Task { await load() }
    }

    private func load() async {
        guard side > 0 else { return }
        phase = .loading
        do {
            guard
                let fit = try await images.image(
                    content,
                    pointSize: side,
                    displayScale: displayScale,
                    turn: turn
                )
            else {
                logger.warning("No bytes for gallery image \(content.description)")
                phase = .failed(.noBytes)
                return
            }
            phase = .loaded(fit)
        }
        catch is CancellationError {
            return
        }
        catch is ImageLoader.DecodeError {
            // The bytes are not an image this iPhone decodes: reading them
            // again gets the same bytes.
            logger.warning("Gallery image \(content.description) did not decode")
            phase = .failed(.undecodable)
        }
        catch {
            logger.warning(
                "Failed to load gallery image \(content.description): \(String(reflecting: error))"
            )
            phase = .failed(
                LightboxFailure(
                    of: error,
                    operation: "load a gallery image",
                    bugReporter: bugReports
                )
            )
        }
    }
}
