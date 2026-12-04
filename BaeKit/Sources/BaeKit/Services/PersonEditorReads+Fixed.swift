#if DEBUG
    import Foundation

    extension PersonEditorReads {
        /// The reads of one person's editor, pictures sheet and merge over
        /// fixed values, for shots and tests: the source pictures in
        /// `keptSources` are the ones the library keeps a copy of. Debug
        /// builds only.
        public static func fixed(
            editText:
                @escaping @Sendable (BridgePersonEditTextRequest)
                -> BridgePersonEditText?,
            languages: [BridgeLibraryLanguage],
            pictures: [BridgePersonPicture],
            keptSources: Set<String>,
            merge: (
                candidates: [BridgeMergeCandidate], preview: BridgeMergePreview?
            )
        ) -> PersonEditorReads {
            let answers = UnansweredCount()
            return PersonEditorReads(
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
                picture: { _, id in
                    .fixed(pictures.first { $0.pictureId == id })
                },
                sourcePictureKept: { _, url in
                    .fixed(keptSources.contains(url))
                },
                mergeFinder: { _, _ in
                    .fixed(merge.candidates, answers: answers)
                },
                mergePreview: { _, _ in .fixed(merge.preview) }
            )
        }
    }
#endif
