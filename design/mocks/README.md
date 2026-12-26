# Mocks

bae's screens as they should work, drawn on a claude.ai Design canvas. Each
`.dc.html` file is one board, named for its board: `<platform>.<area>.<screen>[.<state>]`
(`mac.settings.subsonic.port-in-use`);
`canvas.json` places the boards on pages and holds the notes beside them.
A board draws each piece of its screen with the design system's component
for it (`x-import`), and no board mounts another board. A board that every
platform shares, such as a table of states, takes `all` as its platform
(`all.settings.sync.states-table`).

`shots.txt` lists, one name a line, the boards whose screens get a shot: the
app's real view drawn in a test and checked against the board. Proposals,
boards that gather every state of a component side by side and the Mac boards
of a panel that macOS draws, such as the album's Save As, have none; a board
for a screen the code doesn't build yet joins the list when it does.

`runtime.toml` records the canvas runtime the boards were published with (the
sha256 of the canvas's `artifact-type/dc-runtime.js`), so the shot check
draws boards with the same one.

Yellow notes beside a row name what the code needs.

A canvas holds at most 512 files, so the boards are published as three
canvases, split by page:

- "bae boards: welcome, settings, library": the Welcome, Settings, Sync
  setup, Sync and devices, People, and Logo and icons pages.
- "bae boards: home, import, storage": the Library, Album, Playlists,
  Playback, Search, Import and Storage pages.
- "bae boards: Windows and Linux" includes Welcome, Library, Album, Search, Playback,
  Import, Storage, Settings, Sync setup, Sync and sharing, and People and devices.

`canvases.toml` names each canvas and the design system ("bae") by title, and
the publish finds each one on whichever claude.ai account Claude Code is
signed in to.

Each gets the boards on its pages and the part of `canvas.json` that places
them; no board mounts a part from the other canvas. These files are their
source and the published canvases are copies: an edit made on a published
page is not kept, and the next publish overwrites it with these files.

Boards mount the design system in `../system/` from a copy under `ds/bae/`,
which publishing builds from `../system/` and git doesn't hold.
