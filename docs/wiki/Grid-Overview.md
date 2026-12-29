# Grid overview and minimized windows

The grid shows the windows on the active workspace, including floating windows and minimized previews. By default, each monitor shows its own grid.

The bundled configuration uses **Mod+G** to toggle the grid, **Mod+N** to minimize the focused window and **Mod+Shift+N** to restore the most recently minimized window. Existing configurations can add these lines to their `binds` block.

```kdl
binds {
    Mod+G repeat=false { toggle-grid-overview; }
    Mod+N repeat=false { minimize-window; }
    Mod+Shift+N repeat=false { unminimize-window; }
}
```

## Choosing a window

- Use **H**, **J**, **K** and **L** or the usual directional focus actions. A tiled column occupies one cell. Use **J** and **K** to move between its windows. Tabs have individual cells.
- Click a cell or press **Enter** to focus that window and leave the grid. **Escape** closes the grid.
- Minimized windows appear dimmed with a frame. Choosing one restores it. Closing the grid with a minimized cell selected also restores that window.
- Press **Mod+N** on a minimized cell to restore it and keep the grid open. Press it again to minimize the window in place.
- Drag a window to rearrange it. Middle-click a cell to close its window.

The window rules `open-minimized true` and `ignore-grid-overview true` respectively start a window minimized and keep a floating window outside the grid. A minimized window still appears in the grid so it can be restored.

## Configuration

The ordinary overview keeps its four-finger swipe and its default **Mod** release binding. Set `four-finger-swipe true` to use the swipe for the grid. To open the grid on a bare **Mod** tap, replace `toggle-overview` with `toggle-grid-overview` inside the existing release binding. Alternatively, `default-mod-action true` enables this behavior when **Mod** has no binding.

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
