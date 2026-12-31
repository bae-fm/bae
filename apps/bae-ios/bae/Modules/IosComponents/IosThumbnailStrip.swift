import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The thumbnails of a lightbox's pictures under its
/// caption: each source's name in secondary text over its thumbnails, or over
/// a spinner while core waits for the source's answer. A
/// shown one has the accent ring. The strip keeps the shown thumbnail at its
/// centre: it scrolls there with an animation when the shown picture changes,
/// and puts it back at once when the sources, a thumbnail's width or the
/// strip's width change.
public struct IosThumbnailStrip<Key: Hashable & Sendable>: View {
    @CountsBody(IosThumbnailStrip.self)
    private var countsBody

    private let groups: [IosGalleryGroup<Key>]
    private let shown: Key
    private let onSelect: (Key) -> Void

    public init(
        groups: [IosGalleryGroup<Key>],
        shown: Key,
        onSelect: @escaping (Key) -> Void
    ) {
        self.groups = groups
        self.shown = shown
        self.onSelect = onSelect
    }

    public var body: some View {
        ScrollViewReader { reader in
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(alignment: .top, spacing: ThemeSpace.section) {
                    ForEach(groups) { group in
                        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
                            Text(verbatim: group.name)
                                .themeText(.detail)
                                .foregroundStyle(Theme.onFillSecondary)
                                .lineLimit(1)
                                .fixedSize()
                            HStack(spacing: ThemeSpace.compact) {
                                if group.waiting {
                                    IosSpinner().onStage()
                                        .frame(
                                            width: IosThumbnail.height,
                                            height: IosThumbnail.height
                                        )
                                }
                                ForEach(group.pictures) { picture in
                                    IosThumbnailButton(
                                        name: picture.name,
                                        content: picture.content,
                                        isShown: picture.key == shown
                                    ) { onSelect(picture.key) }
                                    .id(picture.key)
                                    // A thumbnail takes its picture's width
                                    // when the picture arrives.
                                    .onWidthChange { putBack(reader) }
                                }
                            }
                            .frame(height: IosThumbnail.height)
                        }
                        // One element for each group, so that VoiceOver reads
                        // a group's name before its thumbnails, then the next
                        // group, as the board lists them.
                        .accessibilityElement(children: .contain)
                    }
                }
                .onWidthChange { putBack(reader) }
                .paddedByHalfScrollWidth()
                .padding(.vertical, ThemeSpace.compact)
            }
            .onChange(of: groups) { putBack(reader) }
            // The strip's first width, as it appears, and each new one.
            .onWidthChange { putBack(reader) }
            .onChange(of: shown) { _, shown in
                withCountedAnimation(.default) { reader.scrollTo(shown, anchor: .center) }
            }
        }
        .countsLayout(countsBody)
    }

    /// Puts the shown thumbnail back at the centre at once.
    private func putBack(_ reader: ScrollViewProxy) {
        reader.scrollTo(shown, anchor: .center)
    }
}

/// The measure of the strip's thumbnails.
private enum IosThumbnail {
    static let height: CGFloat = 44
}

/// A thumbnail: the picture decoded to the strip's height, or the grey tile
/// that pulses while it downloads.
private struct IosThumbnailButton: View {
    @CountsBody(IosThumbnailButton.self)
    private var countsBody

    let name: String
    let content: ImageContent
    let isShown: Bool
    let action: () -> Void

    @Environment(ImageStore.self)
    private var images
    @Environment(\.displayScale)
    private var displayScale
    @Environment(\.accessibilityReduceMotion)
    private var reduceMotion
    @State
    private var outcome = Outcome.loading
    @State
    private var dimmed = false

    private enum Outcome {
        case loading
        case loaded(DecodedImage)
        case failed
    }

    var body: some View {
        // The ring is 2 points wide and 2 points outside the picture. It is
        // drawn over a container of the button, so that the button's frame,
        // which VoiceOver reads, is the picture's size.
        VStack(spacing: 0) {
            Button(action: action) {
                tile
                    .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
                    .overlay {
                        // The ring is outside the picture, as the board's is.
                        RoundedRectangle(cornerRadius: ThemeRadius.artwork + 1)
                            .strokeBorder(Theme.onFillSecondary, lineWidth: isShown ? 0 : 1)
                            .padding(-1)
                    }
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Text(verbatim: name))
            .accessibilityAddTraits(isShown ? .isSelected : [])
        }
        .overlay {
            RoundedRectangle(cornerRadius: ThemeRadius.artwork + 4)
                .strokeBorder(Theme.accent, lineWidth: 2)
                .padding(-4)
                .opacity(isShown ? 1 : 0)
                .allowsHitTesting(false)
                .accessibilityHidden(true)
        }
        .task(id: content) { await load() }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var tile: some View {
        switch outcome {
        case .loaded(let image):
            Image(uiImage: image.image)
                .resizable()
                .aspectRatio(image.image.size, contentMode: .fit)
                .frame(height: IosThumbnail.height)
        case .loading:
            placeholder
                .opacity(dimmed ? 0.45 : 1)
                .onAppear {
                    guard !reduceMotion else { return }
                    withRepeatingAnimation(
                        .easeInOut(duration: 0.65).repeatForever(autoreverses: true)
                    ) {
                        dimmed = true
                    }
                }
        case .failed:
            placeholder
        }
    }

    private var placeholder: some View {
        Theme.onFill.opacity(0.16)
            .frame(width: IosThumbnail.height, height: IosThumbnail.height)
    }

    private func load() async {
        let size = IosThumbnail.height * 2
        outcome = .loading
        switch await images.load(
            content,
            slot: ImageSlot(
                pointSize: size,
                fit: .contain,
                displayScale: displayScale
            )
        ) {
        case .loaded(let image): outcome = .loaded(image)
        case .noBytes, .failed: outcome = .failed
        case nil: break
        }
    }
}
