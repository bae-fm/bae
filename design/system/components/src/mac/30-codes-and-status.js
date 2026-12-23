  // The desktop code previews share their layout and take the platform's spinner.
  function desktopCodes(P) {
    return { MatchCode: MatchCode('bae-m', P.Spinner), ScanCode: ScanCode('bae-m', P.qrCodes) };
  }
  MAC.qrCodes = MAC_QR;
  desktopParts(MAC, desktopCodes(MAC));
  var MacMatchCode = MAC.MatchCode;
  var MacScanCode = MAC.ScanCode;
