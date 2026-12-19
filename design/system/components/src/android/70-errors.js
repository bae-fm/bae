  // ==== part: errors ====
  // Android's one snackbar host: the line, an optional action (Retry), the Close button. Material's Snackbar is a pane TalkBack names Alert, and its action and close are buttons.
  function AndroidSnackbar(props) {
    var closes = props.close !== false;
    var line = React.useRef(null), wrapped = React.useState(false), setWrapped = wrapped[1];
    // Material places a line that wraps by its first baseline, not at the middle: taller than 48dp says it wraps.
    React.useLayoutEffect(function () {
      var observer = new ResizeObserver(function () { setWrapped(line.current.offsetHeight > 48); });
      observer.observe(line.current);
      return function () { observer.disconnect(); };
    }, []);
    return h('div', { className: cx('bae-a-snack', closes && 'bae-a-snack-closes'), role: 'alert', 'aria-label': 'Alert', style: props.lift ? { bottom: 12 + Number(props.lift) } : null }, h('span', { ref: line, className: cx('bae-a-snack-line', wrapped[0] && 'bae-a-snack-line-wrapped') }, props.message), props.action ? h(AndroidButton, { kind: 'text', inverse: true }, props.action) : null, closes ? h(AndroidIconButton, { icon: 'close', size: 'medium', label: 'Close', tone: 'inverse', box: 32 }) : null);
  }
