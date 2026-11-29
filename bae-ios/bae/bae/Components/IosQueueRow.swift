import BaeKit
import SwiftUI

/// Where an `IosQueueRow`'s track is in the queue.
enum IosQueueRowPlace {
    /// The track playing: the title in the accent over the artist alone,
    /// with no length.
    case current
    /// A track to come, with its album beside its artist and its length at
    /// the row's end. `dragging` draws the row a finger has lifted to move,
    /// raised over the rows on the elevated fill.
    case queued(album: String?, duration: String, dragging: Bool = false)
}

/// A track in the queue: its cover, its title over its artist, and what its
/// place adds (`place`). A swipe removes a queued track and a long press
/// moves it, as iOS lists do, so the row draws no buttons for them.
struct IosQueueRow: View {
    private let title: String
    private let artist: String?
    private let cover: ImageContent?
    private let place: IosQueueRowPlace

    init(title: String, artist: String?, cover: ImageContent?, place: IosQueueRowPlace) {
        self.title = title
        self.artist = artist
        self.cover = cover
        self.place = place
    }

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            Artwork(cover)
                .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .themeText(.body)
                    .foregroundStyle(isCurrent ? Theme.accent : Theme.textPrimary)
                if let subtitle {
                    Text(verbatim: subtitle)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .lineLimit(1)
            .frame(maxWidth: .infinity, alignment: .leading)
            if case .queued(_, let duration, _) = place {
                Text(verbatim: duration)
                    .themeText(.detail)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .padding(.vertical, ThemeSpace.compact)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .background(isDragging ? Theme.surfaceElevated : Theme.background)
        .shadow(color: isDragging ? Theme.shadow : .clear, radius: 12, y: 4)
        .contentShape(.rect)
        .accessibilityElement(children: .combine)
    }

    private var isCurrent: Bool {
        if case .current = place { return true }
        return false
    }

    private var isDragging: Bool {
        if case .queued(_, _, let dragging) = place { return dragging }
        return false
    }

    /// The artist alone on the current track, else the artist and the
    /// album.
    private var subtitle: String? {
        guard case .queued(let album, _, _) = place else { return artist }
        switch (artist, album) {
        case (let artist?, let album?): return "\(artist) · \(album)"
        case (let artist?, nil): return artist
        case (nil, let album?): return album
        case (nil, nil): return nil
        }
    }
}
