//! Liquid glass under this app's window: what is really behind it, blurred, tinted and bent at the edge, live (crates/rf-glass), cut to
//! the numbers of the shared FoolMoon look. The window itself paints see-through over it. The first half is kept the same in MoonTask and MoonTerm.

use gpui_kit::{Window, WindowBackgroundAppearance as Ground};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use foolmoon_core::{Look, theme::Glass};
use rf_glass::{GlassOptions, GlassState, Material};

/// Whether this look is liquid glass and this PC can show it now (not over a remote session, on a saved battery or with Windows'
/// transparency effects off).
pub fn wanted(look: &Look) -> bool {
    look.material.liquid() && look.finish.clear > 0.02 && rf_glass::allowed() && !foolmoon_core::system::battery_saver()
}

fn made_of(g: &Glass) -> Material {
    let c = |shift: u32| ((g.tint.0 >> shift) & 255) as f32 / 255.;
    Material {
        sigma: g.sigma as f32,
        saturate: g.saturate as f32,
        gain: g.gain as f32,
        lift: g.lift as f32,
        tint: [c(24), c(16), c(8)],
        density: g.density as f32,
        refract: g.refract as f32,
        fringe: g.fringe as f32,
        reflect: g.reflect as f32,
        angle: g.angle as f32,
    }
}

/// Puts the look's glass under the window, or changes the glass it has. False when there is none to be had: the window then keeps
/// the backdrop Windows gives it.
pub fn put(hwnd: isize, look: &Look) -> bool {
    if matches!(rf_glass::state(hwnd), GlassState::Failed(_)) {
        return false;
    }
    rf_glass::set_material(Some(hwnd), Some(made_of(&look.glass)));
    rf_glass::attach_with(hwnd, GlassOptions::window(!look.tokens.light))
}

/// Takes the glass off again.
pub fn take(hwnd: isize) {
    if !matches!(rf_glass::state(hwnd), GlassState::Off) {
        rf_glass::detach(hwnd);
    }
}

/// Whether the engine gave up on this window after it was asked.
pub fn failed(hwnd: isize) -> bool {
    matches!(rf_glass::state(hwnd), GlassState::Failed(_))
}

/// How much of the terminal's own ground stands on the glass, which is tinted and softened already: enough for sixteen colours to read.
pub const GROUND: f32 = 0.42;

/// The look the windows are to be glass of, with a number that changes when it does; and what each window was given last.
static LOOK: Mutex<(u64, Option<Look>)> = Mutex::new((0, None));
static WORN: LazyLock<Mutex<HashMap<isize, u64>>> = LazyLock::new(Default::default);

/// Said when the settings are read: the look whose glass to wear, or none.
pub fn follow(look: Option<Look>) {
    let mut now = LOOK.lock().unwrap_or_else(|e| e.into_inner());
    if now.1 != look {
        *now = (now.0 + 1, look);
    }
}

/// What the window stands on: the glass when it is to be had, and otherwise the backdrop that was worked out for it.
pub fn under(window: &Window, otherwise: Ground) -> Ground {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(RawWindowHandle::Win32(handle)) = HasWindowHandle::window_handle(window).map(|h| h.as_raw()) else {
        return otherwise;
    };
    let hwnd = handle.hwnd.get();
    let now = LOOK.lock().unwrap_or_else(|e| e.into_inner());
    let mut worn = WORN.lock().unwrap_or_else(|e| e.into_inner());
    match &now.1 {
        Some(look) if matches!(otherwise, Ground::Blurred | Ground::MicaAltBackdrop) => {
            if (worn.insert(hwnd, now.0) == Some(now.0) || put(hwnd, look)) && !failed(hwnd) { Ground::Transparent } else { otherwise }
        }
        _ => {
            if worn.remove(&hwnd).is_some() {
                take(hwnd);
            }
            otherwise
        }
    }
}
