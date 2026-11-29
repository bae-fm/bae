import BaeKit
import SwiftUI

/// A track in the queue: its cover, its title over its artist and album, and
/// its length; on the current track (`current`) the title in the accent over
/// the artist alone, with no length. A swipe removes a queued track and a
/// long press moves it, as iOS lists do, so the row draws no buttons for
/// them. `dragging` draws the row a finger has lifted to move, raised over
/// the rows on the elevated fill.
struct IosQueueRow: View {
    private let title: String
    private let artist: String?
    private let album: String?
    private let duration: String?
    private let cover: ImageContent?
    private let isCurrent: Bool
    private let isDragging: Bool

    init(
        title: String,
        artist: String?,
        album: String? = nil,
        duration: String? = nil,
        cover: ImageContent?,
        current: Bool = false,
        dragging: Bool = false
    ) {
        self.title = title
        self.artist = artist
        self.album = album
        self.duration = duration
        self.cover = cover
        self.isCurrent = current
        self.isDragging = dragging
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
            if !isCurrent, let duration {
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

    /// The artist alone on the current track, else the artist and the
    /// album.
    private var subtitle: String? {
        if isCurrent { return artist }
        switch (artist, album) {
        case (let artist?, let album?): return "\(artist) · \(album)"
        case (let artist?, nil): return artist
        case (nil, let album?): return album
        case (nil, nil): return nil
        }
    }
}
