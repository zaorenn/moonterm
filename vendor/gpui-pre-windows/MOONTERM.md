# What MoonTerm changed here

This folder is the crate `gpui-pre-windows` 0.3.7 as published on crates.io (GPUI's Windows platform,
Apache-2.0, `LICENSE-APACHE`) with one change of our own:

**Frames on demand** (`src/demand.rs`). The original invalidates every window at every vblank. A window in which
nothing changes then costs 4 to 5 % of a processor core on a 180 Hz screen. The platform now implements
`frame_waker` and `schedule_frame`, which GPUI's core already calls whenever a window has something to draw, and
its clock thread sleeps until then. It still wakes twice a second to look for a lost graphics device.

- `platform.rs`: the clock waits for a request, and for a vblank only when the last frame is younger than one.
- `window.rs`, `events.rs`: the requests; a window is validated before it is drawn, so an invalidation that comes
  during a long frame is kept.
- `direct_manipulation.rs`: a touchpad gesture is read once per frame, so it asks for frames while it moves.
