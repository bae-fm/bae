import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("GalleryContainer")

/// A release's gallery, full screen over the album page: the person swipes
/// between its items, pinches one to zoom, and closes it with Close or a
/// drag down. `count` is the number of items the release's read counts,
/// which the caption's place among them shows. The caller presents it only
/// while the release has items.
struct GalleryContainer: View {
    let releaseId: String
    /// The release whose art the pictures show, which VoiceOver names them
    /// by.
    let title: String
    let items: [BridgeGalleryItem]
    let count: Int

    @Environment(\.dismiss)
    private var dismiss
    @State
    private var page = 0
    /// The error behind a failed picture, while its Details show.
    @State
    private var details: DisplayError?

    var body: some View {
        // A read that drops items while the gallery shows moves it to the
        // last that is left.
        let shown = min(page, items.count - 1)
        IosLightbox(
            label: items[shown].label.text,
            page: shown + 1,
            count: count,
            onClose: { dismiss() }
        ) {
            TabView(selection: $page) {
                ForEach(Array(items.enumerated()), id: \.element.id) { index, item in
                    GalleryPage(
                        content: .releaseImage(releaseId: releaseId, source: item.source),
                        title: title,
                        shown: index == shown,
                        onDetails: { details = $0 },
                        onDismiss: { dismiss() }
                    )
                    .tag(index)
                }
            }
            .tabViewStyle(.page(indexDisplayMode: .never))
            .ignoresSafeArea()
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
