# Edit On Release Trainer

A tiny Windows app for Fortnite players switching to **Edit on Release**. It plays a sound every time you press your Edit key **while still holding Left Click** (the old "confirm edit with a click" habit), so you can hear the mistake and train it out.

## Install

Download from the [latest release](https://github.com/nickkhine/Edit-On-Release-Utility/releases/latest):

- **`EditOnReleaseTrainer-Setup.exe`**: installs to your user folder (no admin needed) and adds a Start Menu shortcut and an uninstaller.
- **`EditOnReleaseTrainer.exe`**: portable, no install. Put it anywhere and double-click it.

Windows may show **"Windows protected your PC"** because the app is new and not code-signed yet. Click **More info → Run anyway**.

## Use

1. Launch the app and leave it running in the background while you play.
2. Click the **Edit key** button and press the key (or mouse button) you edit with in Fortnite.
3. Adjust **Volume** and press **Test** to hear it.
4. Press the **Pause hotkey** (default **F8**) anywhere, including in-game, to pause or resume. A rising tone means on and a falling tone means off.

Settings are saved to `%APPDATA%\EditOnReleaseTrainer\config.json`.

### Is it safe to use with Fortnite?

The app never touches the game. It reads keyboard and mouse input the same passive way Discord push-to-talk and OBS do, and it does not inject, automate, or send any input. That said, only Epic can make guarantees about its anti-cheat.

### Troubleshooting

- **No sound while in-game:** if Fortnite or its launcher was started as administrator, run this app as administrator too (Windows blocks non-admin apps from seeing input sent to admin windows).
- **Changed audio device:** the app switches to the new default output device within about a second.

## Why it's fast

- **Raw Input instead of keyboard/mouse hooks.** Hooks (what `pynput` uses) sit in the input path, and Windows waits for them before the game gets each keypress or mouse movement. Raw Input only receives a passive copy, so the app cannot add input lag to the game.
- **Always-open audio stream with preloaded samples.** Playing the sound is a single atomic write that the audio thread picks up on its next ~10 ms buffer. There is no file loading, decoding, or thread creation per beep.
- **Native, single exe.** Written in Rust with the C runtime statically linked, so it has no Python runtime and no dependencies to install.

## Building from source

Requires [Rust](https://rustup.rs) on Windows.

```powershell
cargo build --release
# -> target\release\edit-on-release-trainer.exe
```

## Releasing

CI (`.github/workflows/build.yml`) builds every push on a Windows runner and uploads the exe and installer as a workflow artifact. To publish a release:

```bash
# bump `version` in Cargo.toml first
git tag v1.0.0
git push origin v1.0.0
```

The tag build attaches `EditOnReleaseTrainer.exe`, `EditOnReleaseTrainer-Setup.exe`, and `SHA256SUMS.txt` to a GitHub Release.

The original Python prototype is kept in `legacy-python/`.
