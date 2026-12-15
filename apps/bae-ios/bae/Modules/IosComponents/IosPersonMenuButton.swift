import BaeKit
import BaeKitViews
import SwiftUI

/// The person's picture at the end of a library screen's bar, 32 points
/// across in a button a finger's width, which opens the person's menu
/// (`items`). VoiceOver names it Your menu, as the board does.
public struct IosPersonMenuButton<Items: View>: View {
    @CountsBody(IosPersonMenuButton.self)
    private var countsBody

    private let initials: String
    private let picture: (person: String, version: String)?
    private let items: Items

    /// The picture's side, as the board draws it.
    private static var side: CGFloat { 32 }

    public init(
        initials: String,
        picture: (person: String, version: String)?,
        @ViewBuilder items: () -> Items
    ) {
        self.initials = initials
        self.picture = picture
        self.items = items()
    }

    public var body: some View {
        Menu {
            items
        } label: {
            Avatar(initials: initials, picture: picture, size: Self.side)
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                .contentShape(.rect)
        }
        .menuStyle(.button)
        .buttonStyle(.plain)
        .accessibilityLabel(Text("Your menu"))
        .countsLayout(countsBody)
    }
}

extension IosPersonMenuButton {
    /// The button for the person `profile` names: the avatar it names, or
    /// their initials while it names none.
    public init(profile: BridgeProfile, @ViewBuilder items: () -> Items) {
        self.init(
            initials: profile.initials,
            picture: profile.avatarVersion.map { (profile.id, $0) },
            items: items
        )
    }
}
