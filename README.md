<p align="center"><img src="assets/vana-client.png" alt="vana-client icon" width="160"></p>

# Vana Client for Android

This is my fork of [arusiasotto’s Android port](https://github.com/arusiasotto/vana-client) of
[lenonk’s Vana Client](https://github.com/lenonk/vana-client), a native FINAL FANTASY XI client written
in Rust.

My goal is to continue their work by fixing bugs, adding features, and making XI more comfortable to
play on a phone without a controller or keyboard.

**[Download the Android APK · 1.0.17-sj60](https://github.com/Sjshovan/vana-client/releases/download/android-v1.0.17-sj60/vana-client-android-aarch64.apk)** · [Release notes and checksum](https://github.com/Sjshovan/vana-client/releases/tag/android-v1.0.17-sj60)

<p align="center">
  <a href="https://ko-fi.com/T8V12CVV2B" target="_blank" rel="noopener noreferrer">
    <img src="https://storage.ko-fi.com/cdn/kofi5.png?v=6" height="36" alt="Buy me a Coffee +1 on Ko-fi">
  </a>
</p>

![PS2-style touch controls and the Classic menu in East Sarutabaruta on a Galaxy S24 Ultra](docs/screenshots/android/touch-controller.png)

| Speech-to-text | Navigator GPS · Experimental, off by default |
|---|---|
| [![In-game keyboard with the Speak button above the keys](docs/screenshots/android/speech-keyboard.png)](docs/screenshots/android/speech-keyboard.png) | [![Route to Tahrongi Canyon with a turquoise trail, direction arrow and 470 yalms remaining](docs/screenshots/android/navigator-route.png)](docs/screenshots/android/navigator-route.png) |

## What this fork adds

- **[Android launcher and server profiles](docs/android-server-installs.md)** let you choose a server,
  install or update its files, adjust settings, then tap **Play now**. Phoenix and Supernova can
  use the same Square Enix base, including its sound and movie files.
  **Custom server → Add from URL** accepts a server owner's download profile. The CatsEyeXI installer
  has been tested on a Galaxy S24 Ultra. [Eden requires its own bootloader](https://edenxi.com/rules).
- **[LoTekkie’s Tools](docs/gamepad.md#android-touch-controller)** puts Gamepad, Navigator and Mini Map
  in one drawer. Tap the grid tab to open it or drag it to any edge. The gear next to **About** lets
  you preview drawer opacity and turn on **All Maps** (off by default).
- **[PS2-style touch controls](docs/gamepad.md#android-touch-controller)** include two analogue sticks, a D-pad,
  face buttons and shoulder buttons. Choose fixed or floating sticks. Move, hide, resize or remap
  individual controls and adjust their opacity. Tap L2 or R2
  to toggle a macro palette, or switch to **Hold** in the pad editor.
- **[Speech-to-text](docs/gamepad.md#keyboard-and-dictation-on-android)** turns “party hello” into
  `/party hello` and “emote wave” into `/wave`. Vana uses the game's commands and zone names to correct
  some recognition errors. Review the draft before pressing Enter to send it.
- **[Navigator GPS](docs/navigator.md)** is experimental and **off by default**. Search zones, NPCs, missions,
  quests and nearby players. Preview a route from your journal or a map pin. Location coverage
  depends on the installed guide. Check your server's rules before enabling it in the drawer
  or under **Settings → Mods → Navigator**.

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

## Getting started on Android

Open the downloaded APK on an ARM64 Android device with Vulkan support and tap **Install**.
If you already use a public SJ release, install the update over it to keep your settings.
You can also [build from source](android/README.md#building). The APK contains no game data.

Follow the [Android setup guide](docs/installing-android.md#2-grant-all-files-access) to grant storage access.
Tap **Choose server** and select **Install** on a supported server.
If you already have an installation updated for your server, choose **Choose existing folder** and select the
folder that contains `FINAL FANTASY XI`. You can also use this option if the built-in installer fails to
unpack the archives. Avoid using the unpatched 2019 installer files directly. Their command IDs can
cause a typed command or macro to run a different action.

## Acknowledgements

- **[Lenonk](https://github.com/lenonk)** created the original [Vana Client](https://github.com/lenonk/vana-client).
- **[Arusiasotto](https://github.com/arusiasotto)** brought Vana Client to Android and developed the
  [Android port](https://github.com/arusiasotto/vana-client) this fork builds on.
- **[Sjshovan](https://github.com/Sjshovan)** maintains this fork, including the PS2-style controller overlay,
  speech-to-text, per-server game folders and Navigator GPS.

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
no code from the original client. To use it you need the game files from Square Enix's installer.

## License

vana-client is released under the [MIT License](LICENSE).

Bundled third-party files keep their licenses: the Fira Sans, Inter and JetBrains Mono fonts are under the SIL
Open Font License (the texts are beside them in `crates/vana-client/assets/fonts`), and SMAA's area and search textures in
`crates/vana-client/src/render/smaa` are under MIT (Jimenez et al., the text is beside them). The game's files are Square Enix's and are not
covered by this license.
