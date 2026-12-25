<p align="center"><img src="assets/vana-client.png" alt="vana-client icon" width="160"></p>

# Vana Client for Android

This is my fork of [arusiasotto’s Android port](https://github.com/arusiasotto/vana-client) of
[lenonk’s Vana Client](https://github.com/lenonk/vana-client), a native FINAL FANTASY XI client written
in Rust.

**[Download the Android APK · 1.0.17-sj64](https://github.com/Sjshovan/vana-client/releases/download/android-v1.0.17-sj64/vana-client-android-aarch64.apk)** · [Release notes and checksum](https://github.com/Sjshovan/vana-client/releases/tag/android-v1.0.17-sj64) · [All releases](https://github.com/Sjshovan/vana-client/releases)

<p align="center">
  <a href="https://ko-fi.com/T8V12CVV2B" target="_blank" rel="noopener noreferrer">
    <img src="https://storage.ko-fi.com/cdn/kofi5.png?v=6" height="36" alt="Buy me a Coffee +1 on Ko-fi">
  </a>
</p>

[Getting started](#getting-started-on-android) · [Servers and game files](#servers-and-game-files) · [Playing on a touchscreen](#playing-on-a-touchscreen)

## What makes this fork different?

I started this fork because I wanted to play Final Fantasy XI comfortably on my phone without
carrying around a controller or keyboard.

What started as a few fixes quickly turned into a much larger project. I wanted to be able to
install the game, switch servers, run macros and chat with my linkshell, all from my phone.

[![Navigator in Port Windurst with the turn, guidance arrow, route controls, Mini Map and Gamepad visible](docs/screenshots/android/navigator-in-game.png)](docs/screenshots/android/navigator-in-game.png)

### What I’ve added

**A dedicated Android launcher**

I built a dashboard where you can choose a server, install or verify game files and change settings
before starting the game. When you’re ready, tap **Play now**.

The launcher checks for app updates when it opens. Tap the version under **Vana Client** to check
manually, read what’s new or download an update. Android asks before installing. You can do this
even before setting up a server. **Game files** handles each server’s updates separately.

| Launcher | Server selection |
|---|---|
| [![First launch with Choose server, Game files, Verify and Settings](docs/screenshots/android/launcher.png)](docs/screenshots/android/launcher.png) | [![Five private server presets with separate setup actions](docs/screenshots/android/servers.png)](docs/screenshots/android/servers.png) |

**Multi-server installation management**

I added installers and updaters that work with each server’s file distribution method. Each installation
keeps its own game version, resource tables and custom files. Vana stores identical DATs once and
shares them across installations automatically.

You can see how much storage each server uses, follow download speeds and estimated times, and
check progress from an Android notification while you’re in another app.

| Installing a server | Storage |
|---|---|
| [![First VanaDreams download with transfer speed and the four setup steps](docs/screenshots/android/installation.png)](docs/screenshots/android/installation.png) | [![Disk usage, exclusive files and shared files by installation](docs/screenshots/android/storage.png)](docs/screenshots/android/storage.png) |

**LoTekkie’s Tools**

I built a drawer you can tuck against any edge of the screen. Each tool has its own settings
and can be turned on or off independently.

| LoTekkie’s Tools | Touch controls |
|---|---|
| [![Gamepad, Navigator and Mini Map in one drawer](docs/screenshots/android/tools.png)](docs/screenshots/android/tools.png) | [![PS2-style touch controls with the square Mini Map in Port Windurst](docs/screenshots/android/gamepad.png)](docs/screenshots/android/gamepad.png) |

- **[PS2-style Gamepad](docs/gamepad.md#android-touch-controller)** — A native touch controller
  with fixed or floating analog sticks. Move, resize, remap or hide individual controls,
  adjust their opacity and choose whether to tap or hold the triggers for macros.

| Gamepad editor | Macro controls |
|---|---|
| [![Move stick settings with fixed and floating options](docs/screenshots/android/gamepad-editor.png)](docs/screenshots/android/gamepad-editor.png) | [![Hold or toggle L2 and R2 for macros](docs/screenshots/android/macros.png)](docs/screenshots/android/macros.png) |

- **[Navigator](docs/navigator.md)** — Plan a route across zones, search for destinations and
  preview the stops, distance and estimated travel time. Follow turn-by-turn directions, a
  terrain-aware ground trail or both. Navigator is experimental and **off by default**.
- **[Mini Map](docs/gamepad.md#mini-map)** — See your heading, saved pins and Navigator route
  while you play. Choose a round or square map and set the size, zoom, opacity and which
  players, NPCs and mobs appear.

| Navigator directions | Mini Map editor |
|---|---|
| [![Walking route from Port Windurst to West Sarutabaruta with distance and estimated travel time](docs/screenshots/android/navigator-directions.png)](docs/screenshots/android/navigator-directions.png) | [![Shape, size, opacity, zoom and entity filters](docs/screenshots/android/mini-map.png)](docs/screenshots/android/mini-map.png) |

**[Intelligent speech-to-text](docs/gamepad.md#keyboard-and-dictation-on-android)**

I added a **Speak** button to the in-game keyboard and built in recognition for common FFXI
commands, emotes and chat channels. Say “party hello” to draft `/party hello` or “emote wave”
to draft `/wave`. You can review, edit or clear the text before sending it.

[![In-game chat keyboard with Clear, Speak and Close buttons](docs/screenshots/android/speech-to-text.png)](docs/screenshots/android/speech-to-text.png)

**Under the hood**

I’ve also worked on recovering interrupted installations, reading the right resources for
different game versions, keeping game sessions connected when switching apps and making sure
floating sticks and menu taps can work at the same time.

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
| Retail | Download the game files from Square Enix or choose an existing game folder, then sign in with PlayOnline. |
| [Custom or LAN](docs/android-server-installs.md#custom-zip-profile-format) | Enter the host and choose compatible files, or use **Custom server → Add from URL** with a profile from the server operator. |

**How much space does another server take?** Vana automatically stores matching DATs once across
managed installations. If two servers need different versions of a file, each keeps its own.
**Game files → Installations** shows each server’s exclusive and shared space. The total counts
shared files once, even when they appear in several rows.

When you remove an installation, Vana keeps files other servers still use. You can follow the
file count, deletion speed, elapsed time and estimated time remaining while it works.

The launcher shows the current install step, speed and estimated time left in that step.
Allow notifications to follow progress outside the app. For interrupted downloads, updates and
repairs, see the [game files guide](docs/android-server-installs.md#files-and-updates).

## Playing on a touchscreen

- **Open the tools drawer.** Tap the grid tab to open **LoTekkie’s Tools**. Drag it to any edge.
  Collapse the Gamepad or Mini Map editor to its header to see the layout as you adjust it.
- **Use floating sticks.** Open **Gamepad → Edit → Layout**, select **Move** or **Camera**,
  choose **Floating** and tap **Save**. Drag in open space to start a stick under your thumb.
- **Open macros.** Tap L2 or R2 to toggle a macro palette. Choose **Hold** in the Macros tab
  if you prefer to release the trigger to close it.
- **Plan a route.** Enable **Navigator** in the drawer, then tap **Open**. Drop a pin or search
  for a zone, NPC, mission or quest. Preview **Walk**, **Chocobo**, **Crystal** or **Ship**.
  Guide coverage varies, and you control movement.
- **Dictate a message.** Tap the keyboard button, then **Speak**. Review the draft,
  tap **Clear** to start over or press **Enter** to send.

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

None of this would have been possible without [Lenonk](https://github.com/lenonk), who created
the [original Vana Client](https://github.com/lenonk/vana-client), and
[Arusiasotto](https://github.com/arusiasotto), who brought it to Android and maintains the
[Android port](https://github.com/arusiasotto/vana-client) I forked.

I’m [Sjshovan (LoTekkie)](https://github.com/Sjshovan). I maintain this fork and will keep
bringing in improvements from both upstream projects wherever possible.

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
