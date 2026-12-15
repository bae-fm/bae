#if DEBUG
    import BaeKit
    import BaeKitServices

    extension FakeBridgeHost {
        /// A device with no library: the welcome's first screen.
        public static func emptyDevice(line: OwedAnswers = OwedAnswers())
            -> FakeBridgeHost
        {
            FakeBridgeHost(line: line)
        }

        /// A device with one library that opens.
        public static func deviceWithALibrary(
            line: OwedAnswers = OwedAnswers()
        ) -> FakeBridgeHost {
            FakeBridgeHost(line: line, libraries: [.fake()])
        }
    }
#endif
