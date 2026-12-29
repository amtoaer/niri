use client::ClientId;
use wayland_client::protocol::wl_surface::WlSurface;

use super::*;

fn add_window(f: &mut Fixture, id: ClientId) -> WlSurface {
    let window = f.client(id).create_window();
    let surface = window.surface.clone();
    window.commit();
    f.roundtrip(id);

    let window = f.client(id).window(&surface);
    window.attach_new_buffer();
    window.set_size(100, 100);
    window.ack_last_and_commit();
    f.double_roundtrip(id);

    surface
}

// Sets up three windows on one output with the grid overview open on the last one, and returns
// the niri window of the first one.
fn set_up() -> (Fixture, smithay::desktop::Window) {
    let mut f = Fixture::new();
    f.add_output(1, (1920, 1080));
    let id = f.add_client();
    for _ in 0..3 {
        add_window(&mut f, id);
    }

    let niri = f.niri();
    let first = niri.layout.windows().next().unwrap().1.window.clone();
    assert!(niri.layout.open_grid_overview());
    (f, first)
}

#[test]
fn focusing_a_window_in_the_grid_closes_it() {
    let (mut f, first) = set_up();
    assert_ne!(
        f.niri().layout.focus().map(|m| m.window.clone()),
        Some(first.clone())
    );

    // What focus-window and focus-window-previous do.
    f.niri_state().focus_window(&first);

    let niri = f.niri();
    assert!(!niri.layout.is_grid_overview_open());
    assert_eq!(
        niri.layout.focus().map(|m| m.window.clone()),
        Some(first.clone())
    );
}

#[test]
fn focusing_a_minimized_window_in_the_grid_restores_it() {
    let (mut f, first) = set_up();
    let niri = f.niri();
    niri.layout.close_grid_overview();
    niri.layout.set_window_minimized(&first, true);
    assert!(niri.layout.open_grid_overview());

    f.niri_state().focus_window(&first);

    let niri = f.niri();
    assert!(!niri.layout.is_grid_overview_open());
    assert!(!niri.layout.is_window_minimized(&first));
    assert_eq!(niri.layout.focus().map(|m| m.window.clone()), Some(first));
}

#[test]
fn client_can_minimize_and_grid_can_restore_it() {
    let mut f = Fixture::new();
    f.add_output(1, (1920, 1080));
    let id = f.add_client();
    let surface = add_window(&mut f, id);
    let window = f.niri().layout.focus().unwrap().window.clone();

    f.client(id).window(&surface).xdg_toplevel.set_minimized();
    f.double_roundtrip(id);
    let layout = &mut f.niri().layout;
    assert!(layout.is_window_minimized(&window));
    assert!(layout.focus().is_none());
    assert_eq!(layout.last_minimized_window(), Some(window.clone()));

    assert!(layout.open_grid_overview());
    assert!(layout.confirm_grid_selection_for_window(&window));
    assert!(!layout.is_window_minimized(&window));
    assert_eq!(layout.focus().unwrap().window, window);
    assert!(layout.last_minimized_window().is_none());
}

#[test]
fn open_minimized_rule_keeps_keyboard_focus() {
    let config = niri_config::Config::parse_mem(
        r#"window-rule { match title="background"; open-minimized true; }"#,
    )
    .unwrap();
    let mut f = Fixture::with_config(config);
    f.add_output(1, (1920, 1080));
    let id = f.add_client();
    add_window(&mut f, id);
    let first = f.niri().layout.focus().unwrap().window.clone();

    let window = f.client(id).create_window();
    window.set_title("background");
    let surface = window.surface.clone();
    window.commit();
    f.roundtrip(id);
    let window = f.client(id).window(&surface);
    window.attach_new_buffer();
    window.set_size(100, 100);
    window.ack_last_and_commit();
    f.double_roundtrip(id);

    let layout = &f.niri().layout;
    assert_eq!(layout.focus().unwrap().window, first);
    assert_ne!(layout.last_minimized_window().unwrap(), first);
}
