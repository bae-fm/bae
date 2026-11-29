import BaeKit
import SwiftUI

/// A person's picture, round: their avatar once their profile names one,
/// else their initials in the accent on the strong accent tint. The design
/// system sets the initials at 40% of the picture's `size`.
struct Avatar: View {
    /// The letters drawn while there is no picture.
    private let initials: String
    /// The person and the version of their avatar, when they have one.
    private let picture: (person: String, version: String)?
    private let size: CGFloat

    init(
        initials: String,
        picture: (person: String, version: String)?,
        size: CGFloat
    ) {
        self.initials = initials
        self.picture = picture
        self.size = size
    }

    var body: some View {
        ZStack {
            Circle().fill(Theme.accentStrong)
            Text(verbatim: initials)
                .font(.system(size: size * 0.4, weight: ThemeText.strong.weight))
                .foregroundStyle(Theme.accent)
            if let picture {
                Artwork(
                    .avatar(person: picture.person, version: picture.version),
                    round: true
                )
            }
        }
        .frame(width: size, height: size)
        .clipShape(.circle)
        .accessibilityHidden(true)
    }
}

extension Avatar {
    /// A person's picture from their profile: the avatar it names, or their
    /// initials while it names none.
    init(profile: BridgePersonProfile, size: CGFloat) {
        self.init(
            initials: profile.initials,
            picture: profile.avatarVersion.map { (profile.id, $0) },
            size: size
        )
    }
}
