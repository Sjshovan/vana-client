<p align="center"><img src="assets/vana-client.png" alt="vana-client icon" width="160"></p>

# Vana Client for Android

This is my fork of [arusiasotto’s Android port](https://github.com/arusiasotto/vana-client) of
[lenonk’s Vana Client](https://github.com/lenonk/vana-client), a native FINAL FANTASY XI client written
in Rust.

My goal is to continue their work by fixing bugs, adding features, and making XI more comfortable to
play on a phone without a controller or keyboard.

**[Download the Android APK · 1.0.17-sj61](https://github.com/Sjshovan/vana-client/releases/download/android-v1.0.17-sj61/vana-client-android-aarch64.apk)** · [Release notes and checksum](https://github.com/Sjshovan/vana-client/releases/tag/android-v1.0.17-sj61)

**Upgrading from SJ60?** Install the APK over your existing public build. If Phoenix showed
`FFXI-3331` after setup, select Phoenix and try **Play now** again. SJ61 fixes a case where
Vana sent the wrong game version at login. You can keep your game files.

<p align="center">
  <a href="https://ko-fi.com/T8V12CVV2B" target="_blank" rel="noopener noreferrer">
    <img src="https://storage.ko-fi.com/cdn/kofi5.png?v=6" height="36" alt="Buy me a Coffee +1 on Ko-fi">
  </a>
</p>

![PS2-style touch controls and the Classic menu in East Sarutabaruta on a Galaxy S24 Ultra](docs/screenshots/android/touch-controller.png)

| Speech-to-text | Navigator GPS · Experimental, off by default |
|---|---|
| [![In-game keyboard with the Speak button above the keys](docs/screenshots/android/speech-keyboard.png)](docs/screenshots/android/speech-keyboard.png) | [![Route to Tahrongi Canyon with a turquoise trail, direction arrow and 470 yalms remaining](docs/screenshots/android/navigator-route.png)](docs/screenshots/android/navigator-route.png) |

## Getting started on Android

1. Install the APK on an ARM64 Android device with Vulkan support. Grant
   [All files access](docs/installing-android.md#2-grant-all-files-access) when Android asks.
2. Tap **Choose server** and pick where you play. Tap **Install** or use
   **Other setup options → Choose existing folder** to point Vana at an up-to-date game folder.
3. When the launcher shows **Ready to play**, tap **Play now** and sign in. Use **Servers** to
   switch later. You can also switch at login.

The APK contains no game data. **Ready** means the local file checks passed. Check your server’s
client and addon rules before signing in. You can also [build Vana from source](android/README.md#building).

If you import the original 2019 installer files, update them before playing. Older command tables
can make a typed command or macro trigger a different action.

## Servers and game files

| Where you play | How setup works |
|---|---|
| HorizonXI | Download the full game via BitTorrent. You can start here on a new phone. |
| [CatsEyeXI](docs/android-server-installs.md#catseyexi-updates) | Vana reuses matching files, installs a Square Enix base if needed and downloads the remaining changes. |
| [VanaDreams](docs/android-server-installs.md#vanadreams) | Download the server’s packages directly. For a new account, enter a username and password at login and tap **Create account**. |
| [Phoenix and Supernova](docs/android-server-installs.md#phoenix-and-supernova) | Install each server’s DAT pack over a shared Square Enix base. Both can read sounds and movies from that base. |
| [Eden](docs/android-server-installs.md#eden) | Vana can install the files. Native sign-in failed in testing. [Eden requires its own bootloader](https://edenxi.com/rules). |
| Retail | Download Square Enix files or choose an existing folder. Retail sign-in is unverified in this build. |
| [Custom or LAN](docs/android-server-installs.md#custom-zip-profile-format) | Enter the host and choose compatible files, or use **Custom server → Add from URL** with a profile from the server operator. |

**How much space does another server take?** Vana automatically stores matching DATs once across
managed installations. If two servers need different versions of a file, each keeps its own.
**Game files → Installations** shows each server’s exclusive and shared space. The total counts
shared files once, even when they appear in several rows.

The launcher shows the current install step, speed and estimated time left in that step.
Allow notifications to follow progress outside the app. For interrupted downloads, updates and
repairs, see the [game files guide](docs/android-server-installs.md#files-and-updates).

## Playing on a touchscreen

Tap the grid tab to open **LoTekkie’s Tools**. Drag it to any edge to tuck it away.
The Gamepad and Mini Map editors collapse to their headers while you adjust your layout.

- **[PS2-style Gamepad](docs/gamepad.md#android-touch-controller)** starts with fixed sticks.
  In **Edit → Layout**, choose **Move** or **Camera**, select **Floating** and tap **Save**.
  Drag in open space to start a stick under your thumb. You can steer with one finger and
  tap a menu with another. Move, resize, remap or hide individual controls and adjust opacity.
  Tap L2 or R2 to toggle macro palettes, or choose **Hold** to close them when you let go.
- **[Speech-to-text](docs/gamepad.md#keyboard-and-dictation-on-android)** recognises common FFXI phrases.
  Tap the keyboard button, then **Speak**. Say “party hello” for `/party hello` or “emote wave”
  for `/wave`. Review the draft, tap **Clear** to start over or press **Enter** to send.
- **[Navigator](docs/navigator.md)** is experimental and **off by default**. Drop a pin or search
  for a zone, NPC, mission or quest. Preview the stops, distance and estimated travel time
  for **Walk**, **Chocobo**, **Crystal** or **Ship**. Follow an arrow, a ground trail or both.
  Guide coverage varies, and you control movement.
- **[Mini Map](docs/gamepad.md#mini-map)** can show your heading, Navigator route and saved pins
  while the full map is closed. Choose round or square, adjust zoom, size and opacity, and
  filter players, NPCs and mobs. Enable it separately in the drawer.

## What’s next

- **More server support.** I’m looking into more update sources, fingerprint unlock for saved logins
  and improvements to the shared DAT library.
- **Smarter voice input.** I’m improving how speech-to-text recognises FFXI phrases, commands, emotes,
  chat channels and zone names, even when your phone mishears a word. You’ll still review the message
  before sending it.
- **Navigator GPS.** I want to improve routes through tricky terrain and across zones, and verify
  more quest and mission stops in game.

I’ve got more planned, too. I’ll keep refining what’s already there, fixing bugs, and adding new
features as I go.

## Acknowledgements

- **[Lenonk](https://github.com/lenonk)** created the original [Vana Client](https://github.com/lenonk/vana-client).
- **[Arusiasotto](https://github.com/arusiasotto)** brought Vana Client to Android and developed the
  [Android port](https://github.com/arusiasotto/vana-client) this fork builds on.
- **[Sjshovan (LoTekkie)](https://github.com/Sjshovan)** maintains this fork, including the Android
  launcher, shared game files, PS2-style Gamepad, speech-to-text, Navigator and Mini Map.

## About the original client

Vana Client reads the game's data files and connects directly to [LandSandBoat](https://github.com/LandSandBoat/server)
(LSB) servers without Wine or PlayOnline.

The goal is a faithful clone of the retail client first. Its menus, sprites, fonts, motions and cameras are rebuilt
from the game's files and from the behaviour of the original executable. Improvements come after that.
Retail limits that only existed because of 2002 hardware, like the 30 fps cap, become settings.

For Linux (x86-64 and ARM), Windows and macOS (Apple Silicon and Intel), see the
[original project's desktop releases](https://github.com/lenonk/vana-client/releases).

If you're having trouble or just want to chat, join us on [Discord](https://discord.gg/9WNtDsdw9y).

## Two interfaces

The client has two interfaces, switched at any time in Config > Settings > Client > Interface:

- **Classic**: the retail client's windows, drawn from the game's menu files as the original draws them.
- **Modern**: a new interface over the same game rules: movable windows, a command menu, mouse support everywhere,
  tooltips, a minimap, a chat window with tabs, and one consistent set of controls and keys (see
  [docs/modern-ui.md](docs/modern-ui.md)).

| Modern | Classic |
|---|---|
| ![Items in the modern interface](docs/screenshots/modern-items.jpg) | ![Items in the classic interface](docs/screenshots/classic-items.jpg) |
| ![Config in the modern interface](docs/screenshots/modern-config.jpg) | ![Config in the classic interface](docs/screenshots/classic-config.jpg) |

## Status

Playable on a local LSB server: login and the lobby, zones, NPCs and events, combat, the main menu and its windows,
trading and the auction house, music, gamepads and Lua mods. The full list is in [docs/status.md](docs/status.md).

## Documentation

- [Installing](docs/installing.md): downloading the client, first-time setup, connecting to a server
- [Installing on Android](docs/installing-android.md): APK install, permissions, game files, Touch Controls, mods
- [Status](docs/status.md): what works today
- [Building](docs/building.md): requirements, build, release builds ([Windows with MSVC](docs/building-windows.md))
- [Game data](docs/game-data.md): installing and updating the game files
- [Playing and configuration](docs/configuration.md): starting the client, accounts, `config.json`
- [Gamepad](docs/gamepad.md) covers the Android PS2 overlay, button assignments and controller settings.
- [Server certificates](docs/certificates.md): how server keys are pinned, `trust-server`
- [Writing mods](docs/modding/README.md)
- [For developers](docs/developers.md): MODLOG, tests, offscreen tools

## Disclaimer

This is an unofficial fan project. It is not affiliated with, endorsed by or supported by Square Enix.
FINAL FANTASY is a registered trademark of Square Enix Holdings Co., Ltd. The repository contains no game data and
no code from the original client. You’ll need game files you have permission to use.

## License

vana-client is released under the [MIT License](LICENSE).

Bundled third-party files keep their licenses: the Fira Sans, Inter and JetBrains Mono fonts are under the SIL
Open Font License (the texts are beside them in `crates/vana-client/assets/fonts`), and SMAA's area and search textures in
`crates/vana-client/src/render/smaa` are under MIT (Jimenez et al., the text is beside them). The game's files are Square Enix's and are not
covered by this license.
