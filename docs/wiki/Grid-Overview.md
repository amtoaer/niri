# Grid overview and minimized windows

The grid shows the windows on the active workspace, including floating windows and minimized previews. By default, each monitor shows its own grid.

In the bundled configuration, tap **Mod** to toggle the grid, press **Mod+O** to toggle the ordinary overview and **Mod+N** to minimize the focused window. Select a minimized window in the grid to restore it. To use these shortcuts in an existing configuration, update the corresponding entries in `binds`.

```kdl
binds {
    Mod {
        release { toggle-grid-overview; }
    }
    Mod+O repeat=false { toggle-overview; }
    Mod+N repeat=false { minimize-window; }
}
```

## Choosing a window

- Use **H**, **J**, **K** and **L** or the usual directional focus actions. A tiled column occupies one cell. Use **J** and **K** to move between its windows. Tabs have individual cells.
- Click a cell or press **Enter** to focus that window and leave the grid. **Escape** closes the grid.
- Minimized windows appear dimmed with a frame. Choosing one restores it. Closing the grid with a minimized cell selected also restores that window.
- Press **Mod+N** on a minimized cell to restore it and keep the grid open. Press it again to minimize the window in place.
- Drag a window to rearrange it. Middle-click a cell to close its window.
- Scroll the mouse wheel over the grid or desktop background to switch workspaces, including empty ones. Bars, popups and windows excluded from the grid keep their own scrolling.

The window rules `open-minimized true` and `ignore-grid-overview true` respectively start a window minimized and keep a floating window outside the grid. A minimized window still appears in the grid so it can be restored.

## Configuration

With `default-mod-action true` (the default), tapping **Mod** toggles the grid even without an explicit binding. An existing **Mod** binding takes precedence. To disable the tap, remove the **Mod** binding and set `default-mod-action false` in `grid-overview`.

A four-finger swipe up opens the ordinary overview by default. Set `four-finger-swipe true` to use the swipe for the grid.

The following example opens the grid only on the active monitor, enables pointer navigation after 8 logical pixels of motion and slides the focus ring when the selection changes. The other ring transitions are `"grow"` (the default) and `"none"`. During entry and exit, the ring follows the stacking order of its window.

```kdl
grid-overview {
    four-finger-swipe true
    grid-all-monitors false
    focus-follows-mouse min-distance=8
    gap 16
    padding 80
    focus-ring-width 8
    focus-ring-transition "slide"
    minimized-highlight {
        color "#999999b3"
        padding 6
        dim 0.4
    }
}
```

## IPC

By default, `niri msg overview-state` reports the overview as open while the ordinary overview or a grid on any monitor is open. Clients receive `OverviewOpenedOrClosed` when this combined state changes. The state is global even with `grid-all-monitors false`.

This lets Dux Shell apply its **Blur on overview** setting to the grid. Other shell features that follow the overview state, such as the launcher overlay, can also activate. To report only the ordinary overview, set `report-as-overview` to `false`.

```kdl
grid-overview {
    report-as-overview false
}
```

The actions for the two views stay separate. Use `close-grid-overview` to close the grid and `close-overview` to close the ordinary overview.

Run `niri msg action toggle-grid-overview`, `open-grid-overview` or `close-grid-overview` to control the grid. The actions `minimize-window`, `unminimize-window` and `toggle-window-minimized` also accept `--id`. Use `niri msg --json windows` to read `is_minimized`. Event stream clients can follow `WindowMinimizedChanged`.

## Shake to enlarge the cursor

Quickly move the pointer back and forth to temporarily enlarge the cursor. The default zoom is 5× for 1.5 seconds. A straight movement across monitors does not count as shaking. To disable the effect, use `cursor { shake-to-enlarge { off; }; }`.

Lower the threshold to trigger the effect more easily. The optional `grow` flag increases the zoom during continued shaking, up to 30×.

```kdl
cursor {
    shake-to-enlarge {
        zoom-factor 5
        threshold 2000
        hold-duration-ms 1500
    }
}
```

The `animations` section accepts `grid-overview-open-close`, `focus-ring` and `cursor-enlarge` for these transitions.
