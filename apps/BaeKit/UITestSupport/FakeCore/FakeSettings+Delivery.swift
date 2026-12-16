#if DEBUG
    import BaeKit

    extension FakeSettings {
        /// The preferences the writes change, which the config reads follow.
        /// A test that changes them from outside hands the new value on with
        /// `changeConfig`, after `startWith` gave the ones the service started
        /// with.
        public func changeConfig(_ change: (inout BridgeConfig) -> Void) {
            updateConfig(change)
        }

        /// Gives the preferences the service starts with.
        public func startWith(_ config: BridgeConfig) {
            configState.change { $0 = config }
        }

        public func deliverMembership(_ value: BridgeMembership) {
            membership = value
            for read in membershipReads.all { read.values.deliver(value) }
        }

        /// The library's name changed to `name`.
        public func deliverLibraryName(_ name: String) {
            libraryName = name
            for read in nameReads.all { read.values.deliver(name) }
        }

        public func setDeviceStorage(_ storage: BridgeDeviceStorage) {
            deviceStorage = storage
            for read in storageReads.all { read.values.deliver(storage) }
        }

        public func deliverRatingSystems(_ systems: BridgeRatingSystems) {
            ratingSystems = systems
            for read in ratingReads.all { read.values.deliver(systems) }
        }
    }
#endif
