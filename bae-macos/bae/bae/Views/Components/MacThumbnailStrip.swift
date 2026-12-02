import BaeKit
import SwiftUI

/// A strip's sizes, outside the generic view so callers can read them.
enum MacThumbnailStripLayout {
    /// Each thumbnail's height; its width follows its picture's shape. Callers
    /// also decode their images to fit it.
    static let thumbnailHeight: CGFloat = 56
    /// The room above and below the strip that the scroll view holds, so it
    /// does not clip the outer half of a ring.
    static let ringRoom: CGFloat = 4
}

/// A horizontal strip of thumbnails, each source's under its name, that
/// keeps the shown picture centered; the caller supplies each picture's image
/// view. A source whose list this device has not stored shows its name with a
/// spinner after the thumbnails it has.
struct MacThumbnailStrip<Item: LightboxImage, Content: View>: View {
    let groups: [LightboxGroup<Item>]
    /// The picture shown now.
    let current: Item.ID
    let onSelect: (Item.ID) -> Void
    /// A click on the strip beside a thumbnail.
    let onClickBeside: () -> Void
    @ViewBuilder
    let content: (Item) -> Content

    @State
    private var width: CGFloat = 0
    /// The height of the sources side by side, which the scroll view takes.
    @State
    private var height: CGFloat = 0

    var body: some View {
        ScrollViewReader { scrollProxy in
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(alignment: .top, spacing: ThemeSpace.section) {
                    ForEach(groups) { group in
                        groupView(group)
                    }
                }
                // Room on both sides, so the first and the last thumbnail
                // can sit at the middle.
                .padding(.horizontal, width / 2)
                .padding(.vertical, MacThumbnailStripLayout.ringRoom)
                .contentShape(Rectangle())
                .onTapGesture(perform: onClickBeside)
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.height
                } action: {
                    height = $0
                }
            }
            .frame(height: height)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.width
            } action: {
                width = $0
            }
            .onAppear {
                scrollProxy.scrollTo(current, anchor: .center)
            }
            // A source before the shown thumbnail that grows, or a change of
            // the strip's width, moves the thumbnail along the strip, so it is
            // put back at once, with no motion.
            .onChange(of: groups) {
                scrollProxy.scrollTo(current, anchor: .center)
            }
            .onChange(of: width) {
                scrollProxy.scrollTo(current, anchor: .center)
            }
            .onChange(of: current) { _, newId in
                withAnimation(.easeInOut(duration: 0.2)) {
                    scrollProxy.scrollTo(newId, anchor: .center)
                }
            }
        }
    }

    private func groupView(_ group: LightboxGroup<Item>) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            Text(verbatim: group.title)
                .themeText(.detail)
                .foregroundStyle(Theme.onFillSecondary)
                .lineLimit(1)
            HStack(spacing: ThemeSpace.compact) {
                ForEach(group.items) { item in
                    thumbnail(item)
                        .id(item.id)
                }
                if group.waiting {
                    MacSpinner()
                        .frame(
                            width: MacThumbnailStripLayout.thumbnailHeight,
                            height: MacThumbnailStripLayout.thumbnailHeight
                        )
                        .foregroundStyle(Theme.onFillSecondary)
                }
            }
        }
    }

    private func thumbnail(_ item: Item) -> some View {
        let isCurrent = item.id == current
        let shape = RoundedRectangle(
            cornerRadius: ThemeRadius.artwork,
            style: .circular
        )
        // The ring is beside the button, not on it, so VoiceOver's box for the
        // button is the thumbnail's own: the shown picture's accent ring lies
        // outside the thumbnail, as the board's does, and takes none of the
        // layout.
        return ZStack {
            Button {
                onSelect(item.id)
            } label: {
                content(item)
                    .frame(height: MacThumbnailStripLayout.thumbnailHeight)
                    .clipShape(shape)
            }
            .buttonStyle(.accentPlain)
            .accessibilityLabel(Text(verbatim: item.label))
            .accessibilityAddTraits(isCurrent ? .isSelected : [])
            shape
                .inset(by: isCurrent ? -3 : -0.5)
                .stroke(
                    isCurrent ? Theme.accent : Theme.onFillSecondary,
                    lineWidth: isCurrent ? 2 : 1
                )
                .allowsHitTesting(false)
                .accessibilityHidden(true)
        }
        .frame(height: MacThumbnailStripLayout.thumbnailHeight)
    }
}
