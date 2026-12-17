# moonterm_cli

Command-line companion for MoonTerm.

## Owner

This crate owns the `moonterm-cli` binary, including user-facing terminal commands, config inspection helpers, theme/config utilities, and install/update commands that belong outside the desktop app.

Keep reusable install logic in `moonterm_core::cli_install_core`, release metadata logic in `moonterm_core::release_core`, and desktop UI actions in `crates/desktop_app/`.

The `mux` commands control persistent sessions and layouts with JSON responses.
Repository tooling is the `xtask` binary in `src/xtask/`.

## Validation

```sh
cargo test -p moonterm_cli
```

## Forbidden Dependencies

- `gpui`
- `moonterm` / `crates/desktop_app`
