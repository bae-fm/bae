import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("IosGalleryStrip")

/// One picture of the gallery as the strip draws it.
struct IosGalleryThumbnail: Identifiable {
    let id: String
    /// What VoiceOver calls the picture.
    let name: String
    let content: ImageContent
}

/// One source's pictures in the strip, under its name. A source whose
/// picture list this device has not stored (`listed` false) shows the
/// pictures it has, then a spinner in place of the rest.
struct IosGalleryGroup: Identifiable {
    let id: String
    let name: String
    let listed: Bool
    let thumbnails: [IosGalleryThumbnail]
}

/// The thumbnails of every picture of a release under the gallery's
/// caption: each source's name in secondary text over its thumbnails. A
/// thumbnail is a button, `height` tall in its picture's own shape, and the
/// shown one has the accent ring. The strip scrolls to put the shown
/// thumbnail at its centre.
struct IosGalleryStrip: View {
    static let height: CGFloat = 44

    private let groups: [IosGalleryGroup]
    private let shown: String
    private let onSelect: (String) -> Void
    @State
    private var width: CGFloat = 0

    init(groups: [IosGalleryGroup], shown: String, onSelect: @escaping (String) -> Void) {
        self.groups = groups
        self.shown = shown
        self.onSelect = onSelect
    }

    var body: some View {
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
                                ForEach(group.thumbnails) { thumbnail in
                                    IosGalleryThumbnailButton(
                                        thumbnail: thumbnail,
                                        isShown: thumbnail.id == shown
                                    ) { onSelect(thumbnail.id) }
                                    .id(thumbnail.id)
                                }
                                if !group.listed {
                                    IosSpinner()
                                        .frame(width: Self.height, height: Self.height)
                                }
                            }
                            .frame(height: Self.height)
                        }
                    }
                }
                .padding(.vertical, ThemeSpace.compact)
            }
            // Half the strip's width on each side lets the first and last
            // thumbnails reach its centre.
            .contentMargins(.horizontal, width / 2, for: .scrollContent)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.width
            } action: {
                width = $0
            }
            .onChange(of: shown, initial: true) { _, shown in
                withAnimation { reader.scrollTo(shown, anchor: .center) }
            }
        }
    }
}

/// A thumbnail: the picture decoded to the strip's height, or the grey tile
/// that pulses while it downloads.
private struct IosGalleryThumbnailButton: View {
    let thumbnail: IosGalleryThumbnail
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
        Button(action: action) {
            tile
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
                .overlay {
                    RoundedRectangle(cornerRadius: ThemeRadius.artwork)
                        .strokeBorder(Theme.onFillSecondary, lineWidth: isShown ? 0 : 1)
                }
                .overlay {
                    if isShown {
                        RoundedRectangle(cornerRadius: ThemeRadius.artwork)
                            .inset(by: -2)
                            .stroke(Theme.accent, lineWidth: 2)
                    }
                }
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text(verbatim: thumbnail.name))
        .accessibilityAddTraits(isShown ? .isSelected : [])
        .task(id: thumbnail.content) { await load() }
    }

    @ViewBuilder
    private var tile: some View {
        switch outcome {
        case .loaded(let image):
            Image(uiImage: image.image)
                .resizable()
                .aspectRatio(image.image.size, contentMode: .fit)
                .frame(height: IosGalleryStrip.height)
        case .loading:
            placeholder
                .opacity(dimmed ? 0.45 : 1)
                .onAppear {
                    guard !reduceMotion else { return }
                    withAnimation(.easeInOut(duration: 0.65).repeatForever(autoreverses: true)) {
                        dimmed = true
                    }
                }
        case .failed:
            placeholder
        }
    }

    private var placeholder: some View {
        Theme.onFill.opacity(0.16)
            .frame(width: IosGalleryStrip.height, height: IosGalleryStrip.height)
    }

    private func load() async {
        let size = IosGalleryStrip.height * 2
        if let cached = images.cachedImage(
            thumbnail.content,
            pointSize: size,
            displayScale: displayScale
        ) {
            outcome = .loaded(cached)
            return
        }
        outcome = .loading
        do {
            guard
                let image = try await images.image(
                    thumbnail.content,
                    pointSize: size,
                    displayScale: displayScale
                )
            else {
                outcome = .failed
                return
            }
            outcome = .loaded(image)
        }
        catch is CancellationError {
            return
        }
        catch {
            logger.warning(
                "Failed to load a gallery thumbnail \(thumbnail.content.description): \(String(reflecting: error))"
            )
            outcome = .failed
        }
    }
}
