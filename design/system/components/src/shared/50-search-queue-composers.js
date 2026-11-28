  // ---- Queue and playback (macOS) ----

  // A receiver, wherever bae lists them (the Play on popover, Settings → Playback): its kind's icon, its name, then its kind, or Playing in the accent for the one playing, which ends in Disconnect in the accent. Clicking any other plays on it. One row per receiver. `menu` (Settings → Playback) puts a ⋯ at the end of every row in place of Disconnect: Details… and, on the one playing, Disconnect.
  // The icon, the spinner, Disconnect and the ⋯ sit at the middle of the row's two lines.
  // `waiting`: the words of a wait on this receiver (Connecting…, or Accept on <the receiver>…), in italic in place of its kind, with a small spinner at the row's end, before the ⋯ in Settings → Playback.
  var CAST_KIND = { cast: 'Chromecast', airplay: 'AirPlay', upnp: 'UPnP' };
