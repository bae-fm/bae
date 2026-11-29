# IosLibraryScreen

A library screen on an iPhone: the status bar; the bar with the Activity button (`sync`), More and the person's picture, which opens their menu; the view's name (`view`) as the large title, with the chevron of the menu that picks the view; the search field under it; the content; and the mini player (`IosNowPlayingBar`, from the `track…` props) over the foot, with `waiting` while the track waits on storage, `trackNoCover` for a track with no cover, and `casting` naming the receiver that plays the track. `collapsed`, once the content scrolls, puts the title in the bar and hides the search field. `searching` opens Search: the search field, with what the person typed (`search`) and its clear button, and Cancel take the bar's place, and the content is Search's. Menus, alerts and sheets among the children draw over the whole screen. An alert or sheet also hides the screen under it from VoiceOver, which reaches only the alert or sheet.

**In the code:** iOS: none yet.
