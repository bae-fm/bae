#if DEBUG
    import BaeKit
    import BaeKitStore

    // One override for each call of the bridge's settings object that the
    // tests use.
    // swiftlint:disable type_body_length

    /// The fake preferences read and the calls that change its values.
    public class FakeConfigSettings: FakeStoredSettings, @unchecked Sendable {
        public let config: FakeConfig
        private let configState = Recorded<BridgeConfig?>(nil)
        public let detailWriteError = Recorded<BridgeError?>(nil)
        /// What a write of each loudness fails with, when a test sets it.
        public let loudnessWriteErrors = Recorded<
            [BridgeLoudness: BridgeError]
        >(
            [:]
        )
        private let libraryId: String

        #if os(macOS)
            public let mcpWriteError = Recorded<BridgeError?>(nil)
            /// What the server does where that isn't what its settings
            /// ask for.
            private let mcpStatus = Recorded<BridgeServerStatus?>(nil)
            private let mcpRead = Recorded<FakeMcpServerStatus?>(nil)
            public let discogsToken = Recorded<String?>(nil)
            public let discogsSaveOutcome = Recorded(
                BridgeDiscogsSaveOutcome.valid
            )
            public let discogsRecheckStatus = Recorded<
                BridgeDiscogsTokenStatus?
            >(nil)
            /// What the recheck fails with, none for a recheck that runs.
            public let discogsRecheckError = Recorded<BridgeError?>(nil)
        #endif

        init(line: OwedAnswers, libraryId: String, seed: FakeSettingsSeed?) {
            self.libraryId = libraryId
            config = FakeConfig(line: line)
            super.init(line: line, saving: seed?.saving)
            if let seed {
                startWith(seed.config)
                config.values.owe(seed.config)
            }
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        /// A freshly opened library's configuration, which the session's
        /// open reads once.
        public override func getConfig() async throws -> BridgeConfig {
            try await line.cancellableRead("getConfig") {
                configState.value ?? .fake(libraryId: libraryId)
            }
        }

        public override func subscribeConfig() -> ConfigSubscription {
            line.record("subscribeConfig")
            config.values.made()
            return config
        }

        public override func setMetadataSourceEnabled(
            source: BridgeLookupCatalog,
            service: BridgeCatalogService,
            enabled: Bool
        ) async throws {
            try await line.cancellableWrite(
                "setMetadataSourceEnabled",
                "\(source), \(service), \(enabled)"
            ) {
                try updateConfig {
                    try setSource(source, service, enabled: enabled, in: &$0)
                }
            }
        }

        /// What a write of a catalog's order fails with, when a test sets it.
        public let sourceOrderWriteError = Recorded<BridgeError?>(nil)

        public override func setMetadataSourceFirst(
            source: BridgeLookupCatalog,
            service: BridgeCatalogService
        ) async throws {
            try await line.cancellableWrite(
                "setMetadataSourceFirst",
                "\(source), \(service)"
            ) {
                if let error = sourceOrderWriteError.value { throw error }
                updateConfig { setFirst(source, service, in: &$0) }
            }
        }

        /// The app tells core the language it is shown in as it starts.
        public override func setSortLanguage(tag: String) async throws {
            try await line.cancellableWrite("setSortLanguage", tag) {}
        }

        #if os(macOS)
            public override func subscribeMcpServerStatus()
                -> McpServerStatusSubscription
            {
                let read = FakeMcpServerStatus(line: line)
                mcpRead.change { $0 = read }
                if let status = currentMcpStatus {
                    read.values.owe(status)
                }
                else {
                    read.values.owe(
                        failure: BridgeError.Diagnostic(
                            category: .internal,
                            detail: "the MCP status has no settings fixture"
                        )
                    )
                }
                return read
            }

            public override func setMcpServerConfig(enabled: Bool, port: UInt16)
                async throws
            {
                try await line.cancellableWrite(
                    "setMcpServerConfig",
                    "\(enabled), \(port)"
                ) {
                    if let error = mcpWriteError.value { throw error }
                    let config = BridgeMcpConfig(enabled: enabled, port: port)
                    let before = currentMcpStatus
                    updateConfig { $0.mcp = config }
                    if let status = currentMcpStatus, status != before {
                        mcpRead.value?.values.owe(status)
                    }
                }
            }

            public override func generateMcpToken() -> String {
                line.record("generateMcpToken")
                return "fixture-token"
            }

            public override func getMcpToken() async throws -> String {
                try await line.cancellableCall("getMcpToken") {
                    "fixture-token"
                }
            }

            public override func setMcpToken(token: String) async throws {
                try await line.cancellableCall("setMcpToken", token) {}
            }

            public override func getDiscogsToken() async throws -> String? {
                try await line.cancellableRead(
                    "getDiscogsToken"
                ) { discogsToken.value }
            }

            public override func saveDiscogsToken(token: String) async throws
                -> BridgeDiscogsSaveOutcome
            {
                try await line.cancellableWrite("saveDiscogsToken", token) {
                    let outcome = discogsSaveOutcome.value
                    switch outcome {
                    case .rejected:
                        break
                    case .valid, .unvalidated:
                        discogsToken.change { $0 = token }
                        try updateConfig {
                            try setDiscogsStatus(
                                outcome == .valid ? .valid : .unvalidated,
                                in: &$0
                            )
                        }
                    }
                    return outcome
                }
            }

            /// The app rechecks a Discogs key it saved while offline.
            public override func revalidateDiscogsToken() async throws {
                try await line.cancellableWrite("revalidateDiscogsToken") {
                    if let error = discogsRecheckError.value { throw error }
                    guard let status = discogsRecheckStatus.value else {
                        return
                    }
                    try updateConfig { try setDiscogsStatus(status, in: &$0) }
                }
            }
        #endif

        public override func setShowRemainingTime(enabled: Bool) async throws {
            try await writeConfig("setShowRemainingTime", enabled) {
                $0.showRemainingTime = enabled
            }
        }

        public override func setPauseBetweenSides(enabled: Bool) async throws {
            try await writeConfig("setPauseBetweenSides", enabled) {
                $0.pauseBetweenSides = enabled
            }
        }

        public override func setLibraryFullWidth(enabled: Bool) async throws {
            try await writeConfig("setLibraryFullWidth", enabled) {
                $0.libraryFullWidth = enabled
            }
        }

        public override func setSidePauseCountdown(
            countdown: BridgeSidePauseCountdown
        )
            async throws
        {
            try await writeConfig("setSidePauseCountdown", countdown) {
                $0.sidePauseCountdown = countdown
            }
        }

        public override func setLoudness(loudness: BridgeLoudness) async throws
        {
            try await line.write("setLoudness", "\(loudness)") {
                if let error = loudnessWriteErrors.value[loudness] {
                    throw error
                }
                changeConfig { $0.loudness = loudness }
            }
        }

        public override func setMaxConcurrentDownloads(n: UInt32) async throws {
            try await writeConfig("setMaxConcurrentDownloads", n) {
                $0.maxConcurrentDownloads = n
            }
        }

        public override func setAlbumHeadDetail(detail: BridgeAlbumHeadDetail)
            async throws
        {
            try await line.cancellableWrite("setAlbumHeadDetail", "\(detail)") {
                if let error = detailWriteError.value { throw error }
                updateConfig { $0.albumHeadDetail = detail }
            }
        }

        public override func setMaxConcurrentUploads(n: UInt32)
            async throws
        {
            try await writeConfig("setMaxConcurrentUploads", n) {
                $0.maxConcurrentUploads = n
            }
        }

        public override func setIdentifyAutomatically(enabled: Bool)
            async throws
        {
            try await writeConfig("setIdentifyAutomatically", enabled) {
                $0.identifyAutomatically = enabled
            }
        }

        public override func setImportWhenIdentified(enabled: Bool)
            async throws
        {
            try await writeConfig("setImportWhenIdentified", enabled) {
                $0.importWhenIdentified = enabled
            }
        }

        public override func setImportDestination(
            destination: BridgeImportDestination
        )
            async throws
        {
            try await writeConfig("setImportDestination", destination) {
                $0.importDestination = destination
            }
        }

        public override func setSaveEmbedCover(on: Bool)
            async throws
        {
            try await writeConfig("setSaveEmbedCover", on) {
                $0.saveExtras.embedCover = on
            }
        }

        public override func setSaveCoverFile(on: Bool)
            async throws
        {
            try await writeConfig("setSaveCoverFile", on) {
                $0.saveExtras.coverFile = on
            }
        }

        public override func setSaveLoudnessTags(on: Bool)
            async throws
        {
            try await writeConfig("setSaveLoudnessTags", on) {
                $0.saveExtras.loudnessTags = on
            }
        }

        public override func setAskBeforeUnpinning(enabled: Bool) async throws {
            try await writeConfig("setAskBeforeUnpinning", enabled) {
                $0.askBeforeUnpinning = enabled
            }
        }

    }
    // swiftlint:enable type_body_length

    extension FakeConfigSettings {
        /// The preferences the writes change, which the config reads follow.
        /// A test that changes them from outside hands the new value on with
        /// `changeConfig`, after `startWith` gave the ones the service started
        /// with.
        public func changeConfig(_ change: (inout BridgeConfig) -> Void) {
            updateConfig(change)
        }

        #if os(macOS)
            /// The status the settings ask for, unless the test published
            /// another.
            private var currentMcpStatus: BridgeServerStatus? {
                if let status = mcpStatus.value { return status }
                guard let mcp = configState.value?.mcp else { return nil }
                guard mcp.enabled else { return .disabled }
                return .running(url: "http://127.0.0.1:\(mcp.port)/mcp")
            }

            /// The read of the MCP server's status fails with `error`. A test
            /// asks for this once the app has subscribed to the status.
            public func failMcpStatus(_ error: any Error) {
                guard let read = mcpRead.value else {
                    preconditionFailure(
                        "No subscription to the MCP status exists to fail"
                    )
                }
                read.values.fail(error)
            }

            /// The MCP server settles in `status`.
            public func publishMcpStatus(_ status: BridgeServerStatus) {
                mcpStatus.change { $0 = status }
                mcpRead.value?.values.deliver(status)
            }
        #endif

        /// Gives the preferences the service starts with.
        public func startWith(_ config: BridgeConfig) {
            configState.change { $0 = config }
        }
        func updateConfig(_ change: (inout BridgeConfig) throws -> Void)
            rethrows
        {
            try configState.change { current in
                guard var value = current else {
                    preconditionFailure(
                        "the test gave no preferences to update"
                    )
                }
                try change(&value)
                guard value != current else { return }
                current = value
                config.values.owe(value)
            }
        }

        /// A preference's write, which the app may cancel: `change`, made of
        /// the preferences. `value` is what the call was given.
        func writeConfig(
            _ name: String,
            _ value: some Sendable,
            change: @Sendable (inout BridgeConfig) -> Void
        ) async throws {
            try await line.cancellableWrite(name, "\(value)") {
                updateConfig(change)
            }
        }

        private func setSource(
            _ source: BridgeLookupCatalog,
            _ service: BridgeCatalogService,
            enabled: Bool,
            in config: inout BridgeConfig
        ) throws {
            let (catalog, index) = place(of: source, service, in: config)
            guard
                enabled
                    || config.lookupCatalogs[catalog].sources[index]
                        .canChange
            else {
                throw BridgeError.Diagnostic(
                    category: .config,
                    detail: "\(source) is the only source left to search"
                )
            }
            let needsKey = source == .discogs && service == .official
            config.lookupCatalogs[catalog].sources[index].availability =
                enabled
                ? (needsKey && !Self.isUsable(config.discogsTokenStatus)
                    ? .notConfigured : .on)
                : .off
            if needsKey, !enabled {
                #if os(macOS)
                    discogsToken.change { $0 = nil }
                #endif
                config.discogsTokenStatus = .notConfigured
            }
            Self.updateCatalogChoices(&config)
        }

        /// Moves `service` of `source` to the head of that catalog's sources,
        /// which keep their place among the others, as core lists them.
        private func setFirst(
            _ source: BridgeLookupCatalog,
            _ service: BridgeCatalogService,
            in config: inout BridgeConfig
        ) {
            let catalog = place(of: source, service, in: config).catalog
            let listed = config.lookupCatalogs[catalog].sources
            config.lookupCatalogs[catalog].sources =
                listed.filter { $0.service == service }
                + listed.filter { $0.service != service }
        }

        /// Where the settings list `service` of `source`, which the test must
        /// have given.
        private func place(
            of source: BridgeLookupCatalog,
            _ service: BridgeCatalogService,
            in config: BridgeConfig
        ) -> (catalog: Int, source: Int) {
            guard
                let catalog = config.lookupCatalogs.firstIndex(where: {
                    $0.catalog == source
                }),
                let index = config.lookupCatalogs[catalog].sources
                    .firstIndex(
                        where: { $0.service == service }
                    )
            else {
                preconditionFailure("the test gave no setting for \(source)")
            }
            return (catalog, index)
        }

        private static func isUsable(
            _ status: BridgeDiscogsTokenStatus
        ) -> Bool {
            status == .valid || status == .unvalidated
        }

        private static func updateCatalogChoices(_ config: inout BridgeConfig) {
            let asked = config.lookupCatalogs.flatMap { list in
                list.sources.filter { $0.availability == .on }
                    .map { _ in list.catalog }
            }
            config.hasSourceToSearch = !asked.isEmpty
            config.discogsKeyNeeded =
                !asked.contains(.discogs)
                && config.lookupCatalogs.contains { list in
                    list.catalog == .discogs
                        && list.sources.contains {
                            $0.availability == .notConfigured
                        }
                }
            for catalog in config.lookupCatalogs.indices {
                for index in config.lookupCatalogs[catalog].sources.indices {
                    let source = config.lookupCatalogs[catalog].sources[index]
                    config.lookupCatalogs[catalog].sources[index].canChange =
                        asked.count != 1 || source.availability != .on
                }
            }
        }

        #if os(macOS)
            private func setDiscogsStatus(
                _ status: BridgeDiscogsTokenStatus,
                in config: inout BridgeConfig
            ) throws {
                config.discogsTokenStatus = status
                guard
                    let catalog = config.lookupCatalogs.firstIndex(where: {
                        $0.catalog == .discogs
                    }),
                    let index = config.lookupCatalogs[catalog].sources
                        .firstIndex(where: { $0.service == .official })
                else {
                    throw line.fail(
                        "The test's preferences have no discogs.com source."
                    )
                }
                // Saving a key switches discogs.com on, as core does.
                config.lookupCatalogs[catalog].sources[index].availability =
                    Self.isUsable(status) ? .on : .notConfigured
                Self.updateCatalogChoices(&config)
            }
        #endif
    }
#endif
