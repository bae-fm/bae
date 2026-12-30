# MacFindOnline

Identify: the Back button and Identify, the Discogs bar, a `MacNotice` with Open settings and the × that dismisses it, then Automatic and Search, each heading a button that opens its section, one open at a time. The open section's button reads selected. The children fill Search when it is open.

`commandFailure` is why the pane's last command failed: a danger `MacNotice` with Details, under the Discogs bar and above the two sections. The notice has no Retry.

`busy` is MusicBrainz keeping the identification run, the typed search or the release reads of *Not sure* waiting: a `MacProgress` that says "MusicBrainz is busy. Waiting…", once for the page, under the notices and above the two sections.

`coverFailure` and `coverError` are why the cover of the picked pressing could not be fetched. Either follows what a `found` run found and has a Retry that fetches the cover alone. `coverFailure` is a catalog that did not answer, drawn as a failed lookup's warning line. `coverError` is any other failure, a danger `MacNotice` with Retry and Details.

`runFailure`, `matchesFailure` and `searchFailure` are why a read failed: a danger `MacNotice` with Details and no Retry, in that read's place. `runFailure` fills Automatic, `matchesFailure` stands where the children of a `found` run go, and `searchFailure` follows the children of Search.

Automatic draws itself from its run's state (`automatic`), as the app's MacFindOnline draws from the run:

| `automatic` | Header | Section |
| --- | --- | --- |
| `unread` | nothing | nothing: the run's state is not read yet |
| `not-started` | nothing | Search manually alone |
| `queued` | the clock | Queued to be identified and Cancel |
| `working` | the spinner | the band, then the children |
| `failed` | the warning glyph | the band, then the children |
| `failure-lines` | the warning glyph | the band (when the run has one), then a warning line for each reason in `failures` (separated by \|) and Retry |
| `error` | the warning glyph | a quiet centred notice, "Could not identify this folder.", with Details (the error's words, `failures`, are its alert) and Retry |
| `nothing-found` | 0 | the band, then No results and Search manually |
| `no-signals` | a dash | No Disc ID, barcode, or catalog number found (or `sentence`), Search manually and the children |
| `awaiting-catalog` | a dash | the band, then the children |
| `found` (the default) | nothing | the band, then the children: what the run found |

`dimmed` names a collapsed section with nothing to show, which draws at 55%. `scanning` ends the band with the artwork wait chip, with the image being read of how many when given, such as `3 of 9`. `chips`, `titleSearch` and `offered` are the run's identifier band, a `MacIdentifierBand`, with a rule under it.

**In the code:** macOS: `MacFindOnline` (`apps/bae-macos/bae/Modules/ReleaseEditing/MacFindOnline.swift`), drawn from values, with `MacFindOnlineContainer` reading the Discogs bar's state for it, and `FindOnlineHeader`, `FindOnlineDiscogsBar`, `FindOnlineSectionHeader`, `FindOnlineAutomaticSection` and `FindOnlineSearchResults` beside it.
