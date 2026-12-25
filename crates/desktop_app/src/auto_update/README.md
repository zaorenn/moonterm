# moonterm::auto_update

Update notices for MoonTerm.

## Owner

This module owns what MoonTerm says about updates and the handoff to the launcher, but it should not own desktop rendering or update UI.

Use this module when changing how MoonTerm tells of updates.

## Platforms

- **macOS** uses [Sparkle](https://sparkle-project.org) (`sparkle.rs`). `scripts/build-dmg.sh` embeds `Sparkle.framework` and sets `SUFeedURL` (one appcast per architecture, served from the latest GitHub release) and `SUPublicEDKey`. The app loads the framework at runtime, so development builds without it still start; Sparkle owns the check schedule, update UI, and install/relaunch. The release workflow signs each DMG with the `SPARKLE_ED_PRIVATE_KEY` secret and attaches `appcast-<arch>.xml` (see `scripts/sparkle-appcast.py`). The private key also lives in the maintainer's login keychain under the Sparkle account `moonterm`.
- **Windows**: the FoolMoon launcher looks for new versions, checks their signature and installs them. `AutoUpdater` reads what it noted and opens its Apps page; MoonTerm downloads and starts nothing.
- **Linux** has no in-app installer.

## Validation

```sh
cargo test -p moonterm
```

## Boundaries

Application state must stay in the desktop app shell; shared headless logic belongs in core.
