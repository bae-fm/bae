import BaeKit
import BaeKitViews
import SwiftUI

/// A person's picture, round: their avatar once their profile names one,
/// else their initials in the accent on the strong accent tint. The design
/// system sets the initials at 40% of the picture's `size`.
struct Avatar: View {
    @CountsBody(Avatar.self)
    private var countsBody

    /// The letters drawn while there is no picture.
    private let initials: String
    /// The person and the version of their avatar, when they have one.
    private let picture: (person: String, version: String)?
    private let size: CGFloat
    /// The person's name, which VoiceOver reads when the picture says who
    /// did something; nil leaves the picture decoration.
    private let name: String?

    init(
        initials: String,
        picture: (person: String, version: String)?,
        size: CGFloat,
        name: String? = nil
    ) {
        self.initials = initials
        self.picture = picture
        self.size = size
        self.name = name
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
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: name ?? ""))
        .accessibilityHidden(name == nil)
        .countsLayout(countsBody)
    }
}
