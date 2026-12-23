  // The menu bar the Windows and Linux app draws in the main window, under the caption: each menu's title, `open` the one whose menu is open. macOS shows bae's menus in the system's menu bar instead.
  function GpuiMenuBar(props) {
    var titles = ['bae', 'File', 'Edit', 'View', 'Playback', 'Window', 'Help'];
    return h('div', { className: 'bae-g bae-g-menubar', role: 'menubar' },
      titles.map(function (title) {
        var open = title === props.open;
        return h('span', { key: title, role: 'menuitem', 'aria-haspopup': 'menu', 'aria-expanded': open, className: 'bae-g-menubar-title' }, title);
      }));
  }
