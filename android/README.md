# vana-client on Android

## Client releases

Tap the version in the launcher to check for a new APK, even before choosing a server.
When an update is available, **App update** opens the release notes and download.
You can leave this page while the download runs. **Install update** opens Android’s confirmation screen.
If Android asks, allow Vana to install this update. Cancelling leaves the current version installed.
Use **Game files** for server data.

The Android build uses `vanaVersionBase` and `vanaVersionCode` in `android/gradle.properties`.
Keep the base until integrating a new upstream Android version. Record individual upstream commits
and release candidates in the release notes. Increase the build code for every distributed build,
including when the base changes. For example, build 64 on base 1.0.17 produces `1.0.17-sj64`.

Publish standard releases to this fork with tags like `android-v1.0.17-sj64`. Keep the asset name
`vana-client-android-aarch64.apk` so earlier clients can find it. Include `SHA256SUMS.txt`.
Put the short player-facing changes under the first heading, before installation instructions.
The launcher checks the APK against GitHub’s published size and SHA-256 digest and compares the
package, version and signing certificate with the installed build. Use the existing release key.
Before publishing, verify a clean launch and an upgrade over the previous public APK.

The APK does **not** ship FINAL FANTASY XI game data. Square Enix’s install is many gigabytes and must live on the device’s storage separately (for example under `Download`, `Documents`, or an SD card). The client only stores a path in `config.json` (`game_dir`) that points at that tree.

## Layout the client expects

`game_dir` is the folder that **contains** `FINAL FANTASY XI` (the same as a Windows install’s `PlayOnline\SquareEnix` or similar). Inside that folder the client looks for `FINAL FANTASY XI/VTABLE.DAT` and the rest of the retail files.

On first launch, choose a server under **Servers**. Use **Game files** for [server installations and updates](../docs/android-server-installs.md), including HorizonXI.

For a manual installation or recovery, open **Settings → Advanced setup**. Under **All files access**, tap **Open settings** if access is inactive.

- **Download Square Enix files** downloads, unpacks and patches the original game. Use **Browse install folder** to choose where it goes.
- **Existing install** lets you select the folder containing `FINAL FANTASY XI`. Choose **Use these files** to accept it. This skips the server installer's command check, so use files updated for your server.
- **Back** returns to the launcher without accepting a folder. Completing setup also returns to the launcher. Choose **Play** when ready.

**Config → Game data** on the title screen changes the folder later. Config, mods, logs and caches stay in app storage.

### Clear app data

Android **Settings → Apps → vana-client → Storage → Clear data** (or **Clear storage**) removes everything in **app storage** only: `config.json`, saved logins, the app-local setup marker (`files/setup_done` under the data dir), mods under the data dir, logs and caches. It does **not** delete game files under shared storage (for example `/sdcard/Game/FFXI` or a path you chose on an SD card).

After clear data the client has no config (`installed` is false) and no setup marker. If shared storage still has game files, the client does **not** boot to the title or opening movie — it opens **recovery** first so you can **Check install complete**, wipe the folder, or continue setup. Installer archives in **Download** are also left on the device unless you removed them yourself.

Setup completion is recorded in app-private storage (`files/setup_done`), set when an install or **Existing install** finishes successfully and cleared when an install is incomplete or wiped. That marker is separate from `config.json` and from markers on shared storage (`.vana-installing`, `.staging`, and so on).

When first-start finds an **incomplete or stale** install (partial files, `.vana-installing`, `.staging`, staged installer volumes, missing setup marker after clear data with a complete tree on disk), it opens a **recovery** screen before the normal setup steps. You can **Check install complete** (validates `VTABLE.DAT`, `FTABLE.DAT`, FFXiMain, and staging markers — a complete tree continues into the game), **Wipe Game/FFXI folder** at the default path (`/storage/emulated/0/Game/FFXI`), or **Continue to setup** for a fresh or resumed local install. Custom install folders are never deleted automatically; **Wipe install folder** asks for confirmation first.

## Mods, addons, and Download

**Settings → Mods** scans **`/storage/emulated/0/Download`** (and subfolders) for zip/7z/rar packs and opens **Install from File** there. That needs **All files access** (same as playing in zones), or the folder stays empty in the app.

Drop LuAshitacast exports, DAT packs, or mod archives in Download, grant access, then use **Found in the Downloads folder** or **Install from File**.

## Full screen

The activity runs in **immersive** mode (status and navigation bars hidden; swipe from the edge to peek).

## Launcher icon

Mipmaps come from `crates/vana-client/assets/icon-256.png` (same as desktop). Regenerate with:

```bash
android/gen-icons.sh
```

## Release signing (sideload)

Every APK must be signed. For installs you keep updating on your own devices, use one **release keystore** (not the debug key):

```bash
android/gen-signing-key.sh
```

That creates `~/.config/vana-client-android/release.keystore` and writes `android/local.properties` (gitignored). Back up the keystore and passwords; changing the key requires uninstalling the app before installing a new APK.

Release builds pick up signing automatically. Override paths with `VANA_ANDROID_KEYSTORE` and related env vars (see `android/local.properties.example`).

CI (`.github/workflows/android.yml`) builds a debug-signed APK unless the repository has these Actions secrets, then a release-signed one:

- `VANA_ANDROID_KEYSTORE_BASE64`: the keystore file, `base64 -w0 release.keystore`
- `VANA_ANDROID_KEYSTORE_PASSWORD`, `VANA_ANDROID_KEY_PASSWORD`
- `VANA_ANDROID_KEY_ALIAS` (`vana-client` from `gen-signing-key.sh`)

## Building

`release/build-android-apk.sh` cross-compiles `libvana_client.so` (NDK 27, `cargo-ndk`) and packages the APK with Gradle as `target/assets/vana-client-android-aarch64.apk`; `VANA_ANDROID_APK_VARIANT=release` builds the signed release. Game files are never part of the APK.

The launcher shows the installed APK's `versionName` under **Vana Client**. In [gradle.properties](gradle.properties), `vanaVersionBase` sets the Android version line and `vanaVersionCode` sets the fork build number. For example, base `1.0.17` and build `41` produce `1.0.17-sj41` with Android version code `41`. Increase the build number for each new distributed APK, including when changing the base version.

For a tagged build, set `VANA_ANDROID_RELEASE_TAG=android-v1.0.17-sj41`. The APK uses the tag without `android-v` as its version name. A trailing `-sj<number>` also sets the numeric version code. Other tag formats use the configured build number. Keep the same application ID and signing key for in-place updates.

### GitHub Actions

**Actions → Android → Run workflow** (default branch `android`):

- **release_tag** — required. Use `android-v1.0.17-sj41`, or just `1.0.17-sj41` (the workflow adds the `android-v` prefix). Sets `versionName` to match and titles the release **Android 1.0.17-sj41**.
- **publish** — creates or updates a GitHub Release and attaches the APK (re-upload replaces the file on an existing tag).
- **prerelease** — leave on for release candidates.

A **push** to `android` or a **pull request** only uploads a workflow artifact; it does not publish a release. **Release builds** is for desktop binaries upstream; use **Android** for APKs.

## In-app updates

On the title screen, **Update** offers newer APKs from [Sjshovan/vana-client](https://github.com/Sjshovan/vana-client/releases), including prereleases. Choose the client update to download `vana-client-android-aarch64.apk` and confirm installation in Android. The updater looks for `android-v*` release tags. Set `VANA_RELEASE_REPO` to override the repository for testing.

Game files and mods update separately. Use **Update** for the default Square Enix installation, the matching server installer for a managed game folder, and **Settings → Mods** for [catalogue mods](../catalogue/README.md).

## Upstream rebases & optional experimental UI

The `android` and `android-clean` branches sit directly on clean upstream `lenonk/master` with the Android build/runtime stack (vendored `winit`/`unrar` + Gradle, Android platform/lobby/ANR/font fixes, and bundled `touch-controls`).

The experimental `ui-rework` / `akreao` UI and graphics changes are **optional** and are intentionally omitted here so future `lenonk/master` rebases (`git rebase lenonk/master`) stay clean without experimental UI/graphics changes.
