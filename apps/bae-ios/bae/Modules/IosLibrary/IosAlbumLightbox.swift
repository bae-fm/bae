import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI
import os.log

private let logger = Logger.bae("IosAlbumLightbox")

/// A release's gallery, full screen over the album page: the pictures core
/// gives the release, grouped by source, open on the release's cover. The
/// person swipes between them or taps a thumbnail in the strip, pinches or
/// double-taps one to zoom, and closes it with Close, a tap off the pictures
/// or a drag down.
struct IosAlbumLightbox: View {
    @CountsBody(IosAlbumLightbox.self)
    private var countsBody

    let releaseId: String

    @Environment(Library.self)
    private var library
    @Environment(\.dismiss)
    private var dismiss
    /// The error behind a failed picture or read, while its Details show.
    @State
    private var details: DisplayError?
    /// The picture the person moved to, which the read focuses; nil until
    /// they move, which shows the release's cover.
    @State
    private var chosen: BridgeCoverKey?

    var body: some View {
        DetailReadContainer(
            id: GalleryRequest(releaseId, focus: chosen),
            open: { library.releaseGallery() }
        ) { state, retry in
            switch state {
            case .reading:
                IosLightbox(label: nil, onClose: { dismiss() }) {
                    IosLightboxWait()
                }
            case .read(let gallery):
                if let shown = gallery.shown {
                    GalleryPager(
                        gallery: gallery,
                        shown: shown,
                        chosen: $chosen,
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
                IosLightbox(label: nil, onClose: { dismiss() }) {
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
        .countsLayout(countsBody)
    }
}

/// A gallery that has read its pictures: the pager over them and the strip
/// under it, as core hands them over. The pager shows the page the person
/// moved to at once, while the read that follows it catches up.
private struct GalleryPager: View {
    @CountsBody(GalleryPager.self)
    private var countsBody

    let gallery: BridgeReleaseGallery
    let shown: BridgeReleaseShown
    @Binding
    var chosen: BridgeCoverKey?
    let onDetails: (DisplayError) -> Void
    let onClose: () -> Void

    var body: some View {
        let page = chosen ?? shown.picture.key
        let name = GalleryPicture(shown.picture).name
        IosLightbox(
            label: name,
            discogsLine: gallery.keepsDiscogsLine
                ? LightboxDiscogsLine(page: shown.discogsPage) : nil,
            onClose: onClose,
            content: {
                TabView(selection: Binding(get: { page }, set: { chosen = $0 })) {
                    ForEach(gallery.groups, id: \.kind.title) { group in
                        ForEach(group.pictures, id: \.key) { picture in
                            let entry = GalleryPicture(picture)
                            GalleryPage(
                                content: entry.content,
                                name: entry.name,
                                shown: entry.key == page,
                                onDetails: onDetails,
                                onDismiss: onClose
                            )
                            .tag(entry.key)
                        }
                    }
                }
                .tabViewStyle(.page(indexDisplayMode: .never))
                .ignoresSafeArea()
            },
            strip: {
                gallery.showsStrip
                    ? IosThumbnailStrip(groups: gallery.stripGroups, shown: page) { chosen = $0 }
                    : nil
            }
        )
        .countsLayout(countsBody)
    }
}

/// One gallery item: the picture decoded to fit the screen, which zooms
/// from core's tiles; the progress ring while it loads; and the failure notice
/// when it does not load or zoom.
private struct GalleryPage: View {
    @CountsBody(GalleryPage.self)
    private var countsBody

    let content: ImageContent
    /// The picture's name, which VoiceOver reads for it: its type, file
    /// name or place.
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
