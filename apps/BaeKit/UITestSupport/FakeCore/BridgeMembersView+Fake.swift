#if DEBUG
    import BaeKit

    extension BridgeMembersView {
        /// A library whose only member is `person`, an admin on this device,
        /// with no picture.
        public static func fakeAlone(_ person: BridgeMemberRef)
            -> BridgeMembersView
        {
            BridgeMembersView(
                own: BridgeLibraryMember(
                    profile: BridgeProfile(
                        id: person.member,
                        name: person.name,
                        initials: person.initials,
                        historySharing: .household,
                        avatarVersion: nil
                    ),
                    membership: BridgeMember(
                        id: person.member,
                        role: .admin,
                        access: nil,
                        isSelf: true,
                        canRemove: false,
                        keepingComputer: nil,
                        roleChange: nil,
                        activeDevices: [],
                        formerDevices: [],
                        activeDeviceCount: 1,
                        formerDeviceCount: 0
                    )
                ),
                others: [],
                members: 1,
                devices: 1
            )
        }
    }
#endif
