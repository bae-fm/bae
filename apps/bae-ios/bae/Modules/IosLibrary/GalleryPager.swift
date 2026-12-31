import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("GalleryPager")

/// The pager over the pictures of a lightbox's `groups` with the strip under
/// it: a release's, or a person's. It shows `page`, over its `caption`, and
/// hands the picture the person swipes to or taps in the strip to `onSelect`.
struct GalleryPager<Key: Hashable & Sendable>: View {
    @CountsBody(GalleryPager.self)
    private var countsBody

    let groups: [IosGalleryGroup<Key>]
    let page: Key
    let caption: String
    let discogsLine: LightboxDiscogsLine?
    let showsStrip: Bool
    let onSelect: (Key) -> Void
    let onDetails: (DisplayError) -> Void
    let onClose: () -> Void

    var body: some View {
        IosLightbox(
            label: caption,
            discogsLine: discogsLine,
            onClose: onClose,
            content: {
                TabView(selection: Binding(get: { page }, set: { onSelect($0) })) {
                    ForEach(groups) { group in
                        ForEach(group.pictures) { picture in
                            GalleryPage(
                                content: picture.content,
                                name: picture.name,
                                shown: picture.key == page,
                                onDetails: onDetails,
                                onDismiss: onClose
                            )
                            .tag(picture.key)
                        }
                    }
                }
                .tabViewStyle(.page(indexDisplayMode: .never))
                .ignoresSafeArea()
            },
            strip: {
                showsStrip
                    ? IosThumbnailStrip(groups: groups, shown: page, onSelect: onSelect) : nil
            }
        )
        .countsLayout(countsBody)
    }
}

extension View {
    /// Shows `details`, the error behind a lightbox's failed picture or read,
    /// over the lightbox until the person closes them.
    func galleryDetails(_ details: Binding<DisplayError?>) -> some View {
        overlay {
            if let error = details.wrappedValue {
                FailureAlert(
                    error,
                    isPresented: Binding(
                        get: { details.wrappedValue != nil },
                        set: { if !$0 { details.wrappedValue = nil } }
                    )
                )
            }
        }
    }
}

/// One gallery item: the picture decoded to fit the screen, which zooms
/// from core's tiles when it has them; the progress ring while it loads; and the failure notice
/// when it does not load or zoom.
private struct GalleryPage: View {
    @CountsBody(GalleryPage.self)
    private var countsBody

    let content: ImageContent
    /// The picture's name, which VoiceOver reads for it, as the caption says
    /// it.
    let name: String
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
    @Environment(\.commandCount)
    private var commandCount
    /// The longer side of the page, which the picture is decoded to fit; 0
    /// until it is laid out.
    @State
    private var side: CGFloat = 0
    /// The load a Retry started, which the next Retry or a new size
    /// replaces.
    @State
    private var retrying = CancellableTaskSlot()
    @State
    private var phase = Phase.loading
    @State
    private var turn = ImageTurn(.visible)
    /// How far core's read of the picture has got, which the ring follows
    /// while a load runs. A stream takes one feed, so the load after one that
    /// fed it starts with a new stream, and a Retry starts with no share.
    @State
    private var readShare = LatestStream<Double>.pictureReadShare()
    @State
    private var readShareFed = false

    enum Phase {
        case loading
        case loaded(DecodedImage)
        case failed(LightboxFailure)
    }

    var body: some View {
        ZStack {
            // A tap off the picture closes the gallery. The tap is on this
            // layer, not on the page: on the page, a lone failure text
            // would be one element as big as the page.
            Color.clear
                .contentShape(Rectangle())
                .onTapGesture(perform: onDismiss)
                .accessibilityHidden(true)
            switch phase {
            case .loading:
                IosLightboxWait(.followed(readShare.only, turnsWithoutShare: true))
            case .loaded(let fit):
                IosZoomablePicture(
                    picture: content.tiledSource,
                    fit: fit,
                    label: name,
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
        // The task loads for the side it started with. Reading `side` when
        // it runs, the task for the unlaid page would load beside the task
        // that the first layout starts.
        .task(id: side) { [side] in
            retrying.cancel()
            await load(fitting: side)
        }
        .onDisappear { retrying.cancel() }
        .countsLayout(countsBody)
    }

    private func failed(_ failure: LightboxFailure) -> IosLightboxFailure {
        let retry: (() -> Void)? = failure.offersRetry ? { self.retry() } : nil
        let details: (() -> Void)? = failure.error.map { error in { onDetails(error) } }
        return IosLightboxFailure(retry: retry, details: details)
    }

    /// Load the picture again, which builds the picture and its tiles anew.
    private func retry() {
        retrying.replace(counting: commandCount) {
            await load(fitting: side)
        }
    }

    /// Fill `readShare` while core reads the picture for `slot`; nil when
    /// core reads nothing for it, as for a picture the store has decoded.
    private func followRead(in slot: ImageSlot) -> LatestFeed? {
        if readShareFed {
            readShare = LatestStream<Double>.pictureReadShare()
            readShareFed = false
        }
        guard images.cachedImage(content, slot: slot) == nil else { return nil }
        let feed = images.followRead(
            of: content,
            slot: slot,
            into: readShare,
            bugReporter: bugReports
        )
        readShareFed = feed != nil
        return feed
    }

    private func load(fitting side: CGFloat) async {
        guard side > 0 else { return }
        phase = .loading
        let slot = ImageSlot(pointSize: side, fit: .contain, displayScale: displayScale)
        let feed = followRead(in: slot)
        defer { feed?.cancel() }
        do {
            let fit = try await images.image(content, slot: slot, turn: turn)
            // A newer load draws its own answer. A read that other slots share
            // can answer this one after it was cancelled.
            try Task.checkCancellation()
            guard let fit else {
                logger.warning("No bytes for gallery image \(content.description)")
                phase = .failed(.noBytes)
                return
            }
            phase = .loaded(fit)
        }
        catch is CancellationError {
            return
        }
        catch let error where Task.isCancelled {
            logger.warning(
                "A cancelled load of gallery image \(content.description) failed: \(String(reflecting: error))"
            )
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
