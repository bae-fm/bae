#if DEBUG
    import BaeKit
    import BaeKitServices

    extension LibraryRemovals {
        /// Removals over a fake host: counting what a library holds unsent
        /// answers none, and a removal leaves the library out of the host's
        /// listing, each recorded in the host's line.
        public static func fake(host: FakeBridgeHost) -> LibraryRemovals {
            let line = host.line
            return LibraryRemovals(
                makeOpenProgress: { host.openProgress() },
                makeRemovalSteps: { host.closingSteps() },
                makeFinishingSteps: { host.setupSteps() },
                unsentOfClosed: { libraryId, _ in
                    try await line.call("unsentBeforeRemoval", libraryId) {
                        false
                    }
                },
                removeClosed: { libraryId, _, _ in
                    try await line.call("removeLibrary", libraryId) {
                        host.libraries.removeAll { $0.id == libraryId }
                        return .removed
                    }
                },
                removeUnopenable: { libraryId, _ in
                    try await line.call("removeUnopenableLibrary", libraryId) {
                        host.libraries.removeAll { $0.id == libraryId }
                        return .removed
                    }
                },
                finishDeletion: { libraryId, _ in
                    try await line.call("finishDeletion", libraryId) {
                        .removed
                    }
                },
                findUnfinished: { nil },
                finishUnfinished: { _ in }
            )
        }
    }
#endif
