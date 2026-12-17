# moonterm_core::cli_install_core

Shared CLI installation helpers.

## Owner

This module owns path resolution and filesystem helpers used to install or locate MoonTerm's command-line tools. It must stay independent of GPUI and desktop app state.

Use this module when install behavior needs to be reused by the desktop app and `moonterm-cli`.

## Validation

```sh
cargo test -p moonterm_core
```

## Boundaries

GPUI and desktop application state. Shared helpers are sibling core modules.
