import AppKit
import BaeKit
import SwiftUI
import VisionKit

private let navButtonDiameter: CGFloat = 48

/// An image the lightbox shows; the strip and the stage each draw it at their
/// own size.
protocol LightboxImage: Identifiable, Equatable {
    var label: String { get }
    var image: ImageContent { get }
}

struct LightboxItem: LightboxImage {
    let id: String
    let label: String
    let image: ImageContent
}

/// The images before and after the one a lightbox shows, wrapping around the
/// ends.
struct LightboxNeighbors<ID: Hashable>: Equatable {
    let previous: ID
    let next: ID
}

/// The images of one source, which the strip lists under the source's name.
/// A source is `waiting` while the device has not stored its list: the strip
/// shows its name with a spinner after the images it has.
struct LightboxGroup<Item: LightboxImage>: Equatable, Identifiable {
    let title: String
    let items: [Item]
    var waiting = false

    var id: String { title }
}

/// Where a lightbox stands among its images: the sources its strip lists, the
/// one image it shows, and the ones before and after it, which a lone image
/// lacks. Whoever shows the lightbox works out the place and passes it in.
struct LightboxPlace<Item: LightboxImage>: Equatable {
    let groups: [LightboxGroup<Item>]
    let current: Item
    let neighbors: LightboxNeighbors<Item.ID>?

    /// A place whose images are all of one source, which the strip names
    /// *Images*.
    init(items: [Item], current: Item, neighbors: LightboxNeighbors<Item.ID>?) {
        self.init(
            groups: [
                LightboxGroup(title: String(localized: "Images"), items: items)
            ],
            current: current,
            neighbors: neighbors,
            showsStrip: neighbors != nil
        )
    }

    init(
        groups: [LightboxGroup<Item>],
        current: Item,
        neighbors: LightboxNeighbors<Item.ID>?,
        showsStrip: Bool
    ) {
        self.groups = groups
        self.current = current
        self.neighbors = neighbors
        self.showsStrip = showsStrip
    }

    /// Whether the lightbox moves between images.
    var canCycle: Bool { neighbors != nil }

    /// Whether the lightbox shows its strip.
    let showsStrip: Bool
}

/// The close button's circle, which the top row of the stage is as tall as,
/// with the space round it.
private let lightboxCloseButtonDiameter: CGFloat = 36
private let lightboxStageTopInset =
    lightboxCloseButtonDiameter + 2 * ThemeSpace.group

struct MacLightbox<Item: LightboxImage>: View {
    let place: LightboxPlace<Item>
    /// The current item's image as it loads, owned by whoever shows the
    /// lightbox.
    let load: LightboxImageLoad
    /// Show the image `id` names.
    let onSelect: (Item.ID) -> Void
    let onDismiss: () -> Void

    @Environment(ImageStore.self)
    private var imageStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.displayScale)
    private var displayScale
    /// The picture and time of asking whose tiles core could not give, which
    /// the stage shows as it shows a picture that did not load, until the
    /// person retries or moves to another picture.
    @State
    private var failedZoom: FailedZoom?
    /// How many times the person retried a failed load or zoom; part of the
    /// load's identity, so a retry restarts it.
    @State
    private var attempt = 0
    @FocusState
    private var focused: Bool
    /// The stage's size, which the image's load reads when it starts.
    @State
    private var stage = ReportedSize()
    #if DEBUG
        @Environment(\.motionRecorder)
        private var motionRecorder
    #endif

    var body: some View {
        ZStack {
            Theme.backdrop
                .ignoresSafeArea()
                .contentShape(Rectangle())
                .onTapGesture { onDismiss() }

            VStack(spacing: 0) {
                ZStack {
                    // The stage under the row that holds the close
                    // button: the image, its messages and the arrows
                    // share its middle.
                    counted(imageContent)
                        .padding(.top, lightboxStageTopInset)
                        .accessibilityElement(children: .contain)
                        .accessibilitySortPriority(2)
                    if place.canCycle {
                        navButton(
                            "chevron.backward",
                            alignment: .leading,
                            action: goPrevious
                        )
                        .accessibilitySortPriority(3)
                        navButton(
                            "chevron.forward",
                            alignment: .trailing,
                            action: goNext
                        )
                        .accessibilitySortPriority(1)
                    }
                    closeButtonOverlay
                        .accessibilitySortPriority(4)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                // The stage's size reaches the load when it starts, from the
                // stage's own layout, so a resize runs no body.
                .background(BoundsReader { stage.report($0) })
                .task(id: currentRequest) {
                    guard let size = await stage.read() else { return }
                    await load.load(
                        place.current.image,
                        from: imageStore,
                        fitting: max(size.width, size.height),
                        displayScale: displayScale,
                        bugReporter: bugReports
                    )
                }

                labelView

                if place.showsStrip {
                    MacThumbnailStrip(
                        groups: place.groups,
                        current: place.current.id,
                        onSelect: onSelect,
                        onClickBeside: onDismiss
                    ) { item in
                        Artwork(
                            content: item.image,
                            contentMode: .fit,
                            pointSize: 2
                                * MacThumbnailStripLayout.thumbnailHeight,
                            cornerRadius: nil,
                            turn: item.id == place.current.id
                                ? .focused : .visible
                        )
                    }
                    .padding(.bottom, ThemeSpace.group)
                }
            }
            .allowsHitTesting(true)
        }
        // VoiceOver reads the top row, the back arrow, what the stage
        // shows, the forward arrow, then the label and the strip. By where
        // they sit, a message at the stage's middle reads before or after
        // the back arrow as the stage's height moves it by a half point.
        .accessibilityElement(children: .contain)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .focusable()
        .focusEffectDisabled()
        .focused($focused)
        .onKeyPress(.escape) {
            onDismiss()
            return .handled
        }
        .onKeyPress(.leftArrow) {
            goPrevious()
            return .handled
        }
        .onKeyPress(.rightArrow) {
            goNext()
            return .handled
        }
        .onAppear { focused = true }
        .onDisappear { load.close() }
    }

    /// `view`, noting for a test that the stage was built.
    private func counted<Built: View>(_ view: Built) -> Built {
        #if DEBUG
            motionRecorder?.did(.lightboxStage)
        #endif
        return view
    }

    /// The load of the current image, at this time of asking.
    private var currentRequest: LightboxLoadRequest {
        LightboxLoadRequest(image: place.current.image, attempt: attempt)
    }

    @ViewBuilder
    private var imageContent: some View {
        // The load holds the previous image's phase until the load of the
        // current one starts.
        let phase = load.phase(for: place.current.image)
        if let failed = failedZoom, failed.request == currentRequest {
            loadFailedView(failed.failure)
        }
        else if let nsImage = phase.image {
            loadedImageView(nsImage, analysis: phase.analysis)
        }
        else if case .failed(let failure) = phase {
            loadFailedView(failure)
        }
        else {
            MacSpinner(
                Text(
                    "Loading the image…",
                    comment:
                        "Lightbox, while bae reads the image shown large, which can come from the library's cloud."
                )
            )
        }
    }

    private func loadedImageView(
        _ nsImage: DecodedImage,
        analysis: ImageAnalysis?
    ) -> some View {
        MacZoomablePicture(
            picture: place.current.image.tiledSource,
            fit: nsImage,
            fitAnalysis: analysis,
            images: imageStore,
            bugReporter: bugReports,
            textReader: load.textReader,
            onFailure: { [request = currentRequest] failure in
                failedZoom = FailedZoom(request: request, failure: failure)
            },
            onClickBeside: onDismiss
        )
        .background {
            // The picture's shadow, which the picture over it hides.
            Image(nsImage: nsImage.image)
                .resizable()
                .scaledToFit()
                .shadow(color: Theme.shadow, radius: 20)
        }
        .padding(.horizontal, ThemeSpace.page)
        .padding(.vertical, ThemeSpace.edge)
    }
}

// MARK: - Overlay chrome

extension MacLightbox {
    fileprivate func goPrevious() {
        if let previous = place.neighbors?.previous { onSelect(previous) }
    }

    fileprivate func goNext() {
        if let next = place.neighbors?.next { onSelect(next) }
    }

    /// The shown picture's name on one line; the strip's source names say
    /// where it came from.
    fileprivate var labelView: some View {
        Text(verbatim: place.current.label)
            .themeText(.body)
            .foregroundStyle(Theme.onFill)
            .lineLimit(1)
            .frame(maxWidth: .infinity)
            .padding(.horizontal, ThemeSpace.section)
            .padding(.vertical, ThemeSpace.related)
            .contentShape(Rectangle())
            .onTapGesture { onDismiss() }
    }

    /// An arrow at one side of the stage.
    fileprivate func navButton(
        _ systemName: String,
        alignment: Alignment,
        action: @escaping () -> Void
    ) -> some View {
        circleIconButton(
            systemName: systemName,
            diameter: navButtonDiameter,
            icon: .stageArrow,
            action: action
        )
        .frame(maxWidth: .infinity, alignment: alignment)
        .padding(.horizontal, ThemeSpace.edge)
        // The arrows sit level with the middle of the stage under the row
        // that holds the close button.
        .padding(.top, lightboxStageTopInset)
    }

    fileprivate var closeButtonOverlay: some View {
        VStack {
            HStack {
                Spacer()
                closeButton
                    .padding(ThemeSpace.group)
            }
            Spacer()
        }
    }

    /// Close, in the scrim's circle: a thin X, thinner than the symbol the
    /// arrows' siblings use, so that it reads on a white scan.
    fileprivate var closeButton: some View {
        Button(action: onDismiss) {
            ZStack {
                Circle()
                    .fill(Theme.scrim)
                    .frame(
                        width: lightboxCloseButtonDiameter,
                        height: lightboxCloseButtonDiameter
                    )
                ThinCross()
                    .stroke(
                        Theme.onFillSecondary,
                        style: StrokeStyle(lineWidth: 1.1, lineCap: .round)
                    )
                    .frame(width: 10, height: 10)
            }
        }
        .buttonStyle(.accentPlain)
        .accessibilityLabel(Text("Close"))
    }

    fileprivate func circleIconButton(
        systemName: String,
        diameter: CGFloat,
        icon: ThemeIcon,
        action: @escaping () -> Void
    ) -> some View {
        Button(action: action) {
            ZStack {
                Circle()
                    .fill(Theme.scrim)
                    .frame(width: diameter, height: diameter)
                Image(systemName: systemName)
                    .themeIcon(icon)
                    .foregroundStyle(Theme.onFillSecondary)
            }
        }
        .buttonStyle(.accentPlain)
    }
}

extension MacLightbox {
    /// The failed-load and failed-zoom state: core's error, when core said
    /// anything to show, behind Details, and a Retry when trying again can
    /// get past the failure.
    fileprivate func loadFailedView(_ failure: LightboxFailure) -> some View {
        MacNotice(
            title: String(localized: "Could not load the image"),
            advice: nil,
            error: failure.error,
            look: .centeredOnStage,
            action: failure.offersRetry ? ErrorAction { attempt += 1 } : nil
        )
    }
}

/// A zoom whose tiles core could not give, and why.
private struct FailedZoom {
    let request: LightboxLoadRequest
    let failure: LightboxFailure
}

// periphery:ignore - an identity: compared, never read.
/// One load of the lightbox's image: which image, and which time of asking.
private struct LightboxLoadRequest: Equatable {
    let image: ImageContent
    let attempt: Int
}

/// An X of two diagonal lines.
private struct ThinCross: Shape {
    func path(in rect: CGRect) -> Path {
        var path = Path()
        path.move(to: CGPoint(x: rect.minX, y: rect.minY))
        path.addLine(to: CGPoint(x: rect.maxX, y: rect.maxY))
        path.move(to: CGPoint(x: rect.maxX, y: rect.minY))
        path.addLine(to: CGPoint(x: rect.minX, y: rect.maxY))
        return path
    }
}
