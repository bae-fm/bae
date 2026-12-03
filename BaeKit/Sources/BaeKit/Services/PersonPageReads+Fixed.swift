#if DEBUG
    import Foundation

    extension PersonPageReads {
        /// The reads of one person's page over fixed values, for shots and
        /// tests: each Albums or role section lists the tiles `albums` gives
        /// for it, and the Works section lists `works`. Debug builds only.
        public static func fixed(
            head: BridgePersonHead,
            sections: [BridgePersonSection],
            editText:
                @escaping @Sendable (BridgePersonEditTextRequest)
                -> BridgePersonEditText? = { _ in nil },
            shownText: BridgePersonShownText = BridgePersonShownText(
                bio: nil,
                links: nil
            ),
            languages: [BridgeLibraryLanguage] = [
                BridgeLibraryLanguage(tag: "en", name: "English")
            ],
            pictures: [BridgePersonPicture] = [],
            keptSources: Set<String> = [],
            candidates: [BridgeMergeCandidate] = [],
            preview: BridgeMergePreview? = nil,
            albums:
                @escaping @Sendable (BridgePersonSectionKind)
                -> [BridgeAlbumAppearance] = { _ in [] },
            works: [BridgeComposerDetailRow] = []
        ) -> PersonPageReads {
            let answers = UnansweredCount()
            return PersonPageReads(
                head: {
                    .fixed(answers: answers) { id in
                        id == head.artistId ? head : nil
                    }
                },
                sections: { _, _ in
                    .fixed(BridgePersonSections(sections: sections))
                },
                shownText: { _, _ in .fixed(shownText) },
                editText: {
                    .fixed(answers: answers, editText)
                },
                languages: {
                    .fixed(
                        BridgeLibraryLanguages(
                            languages: languages,
                            canChange: false,
                            showsLanguageControl: languages.count > 1
                        )
                    )
                },
                pictures: { _ in
                    .fixed(
                        BridgePersonPictures(
                            pictures: pictures,
                            count: UInt32(pictures.count)
                        )
                    )
                },
                keptPicture: { _, id in
                    .fixed(pictures.first { $0.pictureId == id })
                },
                keptSourcePicture: { _, url in
                    .fixed(
                        BridgeKeptSourcePicture(kept: keptSources.contains(url))
                    )
                },
                mergeFinder: { _, _ in
                    .fixed(candidates, answers: answers)
                },
                mergePreview: { _, _ in .fixed(preview) },
                albumQueries: { _, section in
                    .fixed(albums(section), answers: answers)
                },
                memberQueries: { _, _ in
                    .fixed([BridgePersonMember](), answers: answers)
                },
                workQueries: { _ in
                    .fixed(works, answers: answers)
                }
            )
        }
    }
#endif
