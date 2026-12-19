#if DEBUG
    import BaeKit

    extension FakeSettings {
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

        /// The read of what this device keeps failed with `error`.
        public func failDeviceStorage(_ error: any Error) {
            for read in storageReads.all { read.values.fail(error) }
        }

        public func deliverRatingSystems(_ systems: BridgeRatingSystems) {
            ratingSystems = systems
            for read in ratingReads.all { read.values.deliver(systems) }
        }
    }
#endif
