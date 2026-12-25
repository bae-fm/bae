import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// A strip's sizes, outside the generic view so callers can read them.
enum MacThumbnailStripLayout {
    /// Each thumbnail's height; its width follows its picture's shape. Callers
    /// also decode their images to fit it.
    static let thumbnailHeight: CGFloat = 56
    /// The room above and below the strip inside its scroll view, so the
    /// view does not clip the shown picture's ring.
    static let ringRoom: CGFloat = ThemeSpace.compact
}

/// A horizontal strip of thumbnails, each source's under its name, that
/// keeps the shown picture centered; the caller supplies each picture's image
/// view. A source whose list this device has not stored shows its name with a
/// spinner after the thumbnails it has.
struct MacThumbnailStrip<Item: LightboxImage, Content: View>: View {
    @CountsBody(MacThumbnailStrip.self)
    private var countsBody

    let groups: [LightboxGroup<Item>]
    /// The picture shown now.
    let current: Item.ID
    let onSelect: (Item.ID) -> Void
    /// A click on the strip beside a thumbnail.
    let onClickBeside: () -> Void
    @ViewBuilder
    let content: (Item) -> Content

    @State
    private var glide = ThumbnailGlide()

    var body: some View {
        ScrollViewReader { scrollProxy in
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 0) {
                    // Room on both sides, half the strip's width each, so the
                    // first and the last thumbnail can sit at the middle. The
                    // scroll view's own layout sizes it, so a resize runs no
                    // body.
                    edgeRoom
                    HStack(alignment: .top, spacing: ThemeSpace.section) {
                        ForEach(groups) { group in
                            groupView(group, scrollProxy)
                        }
                    }
                    .onWidthChange {
                        putBack(scrollProxy)
                    }
                    edgeRoom
                }
                .background(ThumbnailGlideAnchor(glide: glide))
                .padding(.vertical, MacThumbnailStripLayout.ringRoom)
                .contentShape(Rectangle())
                .onTapGesture(perform: onClickBeside)
            }
            // The scroll view is as tall as the sources side by side.
            .fixedSize(horizontal: false, vertical: true)
            .onAppear {
                putBack(scrollProxy)
            }
            // A source before the shown thumbnail that grows, or a change of
            // the strip's width, moves the thumbnail along the strip, so it is
            // put back at once, with no motion. SwiftUI drops a scroll that an
            // AppKit layout asks for after the person scrolled, so the width
            // comes from SwiftUI's own geometry.
            .onChange(of: groups) {
                putBack(scrollProxy)
            }
            .onWidthChange {
                putBack(scrollProxy)
            }
            // The shown thumbnail comes to the middle on a glide that the
            // render server plays.
            .onChange(of: current) { _, newId in
                glide.request()
                scrollProxy.scrollTo(newId, anchor: .center)
            }
        }
        .countsLayout(countsBody)
    }

    /// Puts the shown thumbnail back at the middle at once, with no glide.
    private func putBack(_ scrollProxy: ScrollViewProxy) {
        glide.cancel()
        scrollProxy.scrollTo(current, anchor: .center)
    }

    /// Half the strip's width, empty.
    private var edgeRoom: some View {
        Color.clear
            .frame(height: 0)
            .containerRelativeFrame(.horizontal) { width, _ in width / 2 }
    }

    private func groupView(
        _ group: LightboxGroup<Item>,
        _ scrollProxy: ScrollViewProxy
    ) -> some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            Text(verbatim: group.title)
                .themeText(.detail)
                .foregroundStyle(Theme.onFillSecondary)
                .lineLimit(1)
            HStack(spacing: ThemeSpace.compact) {
                ForEach(group.items) { item in
                    thumbnail(item)
                        .id(item.id)
                        // A thumbnail takes its picture's width when the
                        // picture arrives, with no change of the groups, and
                        // under a longer name its source stays as wide.
                        .onWidthChange {
                            putBack(scrollProxy)
                        }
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
        // VoiceOver reads a source's name and its thumbnails before the next
        // source's name.
        .accessibilityElement(children: .contain)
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
        // The picture and the ring both accept any width, so without this
        // the row shares its width equally among its thumbnails.
        .fixedSize(horizontal: true, vertical: false)
    }
}

extension View {
    fileprivate func onWidthChange(
        _ action: @escaping () -> Void
    ) -> some View {
        onGeometryChange(for: CGFloat.self) { proxy in
            proxy.size.width
        } action: { _ in
            action()
        }
    }
}
