use std::time::Duration;

use anyhow::Context;
use niri::animation::Clock;
use niri::layout::{ActivateWindow, AddWindowTarget, LayoutElement as _, Options, SizingMode};
use niri::render_helpers::{render_to_vec, resources, shaders, RenderCtx, RenderTarget};
use niri_config::{Color, OutputName, PresetSize};
use smithay::backend::egl::ffi::make_sure_egl_is_loaded;
use smithay::backend::egl::native::EGLSurfacelessDisplay;
use smithay::backend::egl::{EGLContext, EGLDisplay};
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::output::{Mode, Output, PhysicalProperties, Subpixel};
use smithay::reexports::gbm::Format as Fourcc;
use smithay::utils::{Logical, Scale, Size, Transform};

use crate::test_window::TestWindow;

/// Run with `cargo test -p niri-visual-tests grid_ring -- --ignored` on a host with EGL.
#[test]
#[ignore = "requires surfaceless EGL"]
fn grid_ring_stays_behind_floating_window() -> anyhow::Result<()> {
    // Use a surfaceless context so the test can run without a session.
    make_sure_egl_is_loaded().context("loading EGL")?;
    let display = unsafe { EGLDisplay::new(EGLSurfacelessDisplay) }
        .context("creating surfaceless EGL display")?;
    let context = EGLContext::new(&display).context("creating EGL context")?;
    unsafe { context.make_current() }.context("making EGL context current")?;

    let mut renderer = unsafe { GlesRenderer::new(context) }.context("creating GlesRenderer")?;
    resources::init(&mut renderer);
    shaders::init(&mut renderer);

    use niri_config::GridFocusRingTransition::*;
    for transition in [Grow, Slide, None] {
        check_overlap(&mut renderer, transition)?;
    }
    Ok(())
}

fn check_overlap(
    renderer: &mut GlesRenderer,
    transition: niri_config::GridFocusRingTransition,
) -> anyhow::Result<()> {
    let mut clock = Clock::with_time(Duration::ZERO);
    let size: Size<i32, Logical> = Size::from((1280, 720));

    let output = Output::new(
        String::new(),
        PhysicalProperties {
            size: Size::from((size.w, size.h)),
            subpixel: Subpixel::Unknown,
            make: String::new(),
            model: String::new(),
            serial_number: String::new(),
        },
    );
    output.change_current_state(
        Some(Mode {
            size: size.to_physical(1),
            refresh: 60000,
        }),
        None,
        None,
        None,
    );
    output.user_data().insert_if_missing(|| OutputName {
        connector: String::new(),
        make: None,
        model: None,
        serial: None,
    });

    let options = Options {
        layout: niri_config::Layout {
            focus_ring: niri_config::FocusRing {
                off: false,
                width: 4.,
                active_color: Color::from_rgba8_unpremul(255, 163, 72, 255),
                inactive_color: Color::from_rgba8_unpremul(50, 50, 50, 255),
                ..Default::default()
            },
            ..Default::default()
        },
        grid_overview: niri_config::GridOverview {
            focus_ring_width: Some(8.),
            focus_ring_transition: transition,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut layout = niri::layout::Layout::<TestWindow>::with_options(clock.clone(), options);
    layout.add_output(output.clone(), None);

    // A green half-width tile. Its right focus ring runs under a centered red floating window.
    let mut windows = Vec::new();
    for (id, size, color) in [
        (0, (616, 688), [0.15, 0.64, 0.41, 1.]),
        (1, (400, 300), [0.88, 0.11, 0.14, 1.]),
    ] {
        let mut window = TestWindow::freeform(id);
        window.set_color(color);
        window.request_size(size.into(), SizingMode::Normal, false, None);
        window.communicate();
        layout.add_window(
            window.clone(),
            AddWindowTarget::Auto,
            Some(PresetSize::Proportion(0.5)),
            None,
            false,
            id == 1,
            ActivateWindow::Yes,
        );
        windows.push(window);
    }

    layout.activate_window(&0);

    let mut opening_overlap = false;
    let mut closing_overlap = false;
    for ms in [1000, 2000, 2016, 2032, 2048, 3000, 4000, 4100, 4150, 4200] {
        clock.set_unadjusted(Duration::from_millis(ms));
        if ms == 2000 || ms == 4000 {
            layout.toggle_grid_overview();
        }
        for window in &windows {
            if window.communicate() {
                layout.update_window(window.id(), None);
            }
        }
        layout.advance_animations();
        layout.update_render_elements(Some(&output));

        let mut elements = Vec::new();
        let ctx = RenderCtx {
            renderer,
            target: RenderTarget::Output,
            xray: None,
        };
        layout
            .monitor_for_output(&output)
            .unwrap()
            .render_workspaces(ctx, true, &mut |elem| {
                elements.push(elem);
            });

        let pixels = render_to_vec(
            renderer,
            size.to_physical(1),
            Scale::from(1.),
            Transform::Normal,
            Fourcc::Xrgb8888,
            elements.into_iter().rev(),
        )?;

        // The ring has orange pixels above and below the floating window. Wherever that
        // vertical edge would cross the opaque interior, the whole span must stay red.
        let (mut left, mut right) = (usize::MAX, 0);
        let (mut top, mut bottom) = (usize::MAX, 0);
        let mut orange = Vec::new();
        for (i, p) in pixels.chunks_exact(4).enumerate() {
            let xy = (i % size.w as usize, i / size.w as usize);
            if p[2] > 200 && p[1] < 50 && p[0] < 60 {
                left = left.min(xy.0);
                right = right.max(xy.0);
                top = top.min(xy.1);
                bottom = bottom.max(xy.1);
            } else if p[2] > 220 && (130..200).contains(&p[1]) && p[0] < 110 {
                orange.push(xy);
            }
        }
        assert!(
            left < right && top < bottom,
            "missing floating window at {ms} ms"
        );
        assert!(!orange.is_empty(), "missing focus ring at {ms} ms");
        if orange.iter().any(|&(x, _)| left < x && x < right) {
            opening_overlap |= (2000..3000).contains(&ms);
            closing_overlap |= ms > 4000;
        }
        assert!(
            !orange
                .iter()
                .any(|&(x, y)| left < x && x < right && top < y && y < bottom),
            "focus ring painted over floating window at {ms} ms"
        );
    }
    assert!(opening_overlap && closing_overlap);
    Ok(())
}
