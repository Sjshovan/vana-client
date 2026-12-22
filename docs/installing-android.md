# Installing vana-client on Android

The Android APK does **not** include FINAL FANTASY XI game data. The game files live on your device's shared storage (or an SD card), and `vana-client` points at them from `config.json` (`game_dir`).

## Requirements

- An ARM64 (`aarch64`) Android device with Vulkan support
- Enough free space on shared storage for the game files (and ~25 GB free if downloading and unpacking the installer on-device)
- A [LandSandBoat](https://github.com/LandSandBoat/server) server to connect to (or a PlayOnline / Square Enix account)

## 1. Download and install the APK

Download `vana-client-android-aarch64.apk` from the GitHub Releases page on your Android device, open the downloaded file, and tap **Install** when prompted by Android (allow installing from your browser or file manager if Android asks).

<img src="screenshots/android/01-apk-install.jpg" alt="Android package installer prompt for vana-client" width="320">

## 2. Grant All files access

On first launch, `vana-client` opens the **FINAL FANTASY XI game files** setup screen.

In **Step 1 (All files access)**, tap **Open settings** and allow **All files access** for `vana-client`. The game files and installer volumes are read as plain paths on shared storage, so **Start** stays disabled until this permission is **Active**.

![First-run screen with All files access Not active](screenshots/android/02-all-files-not-active.jpg)

Once granted, return to `vana-client` and confirm **Step 1** shows **Active**:

![First-run screen with All files access Active](screenshots/android/03-all-files-active.jpg)

## 3. Set up the game files

In **Step 2**, choose how to provide the FINAL FANTASY XI game files:

- **Download and install**: downloads Square Enix's official installer and unpacks it into the **Install to** folder (`/sdcard/Game/FFXI` by default, or tap **Browse install folder** to pick another location).
- **Existing install**: if you already copied a `FINAL FANTASY XI` folder onto your device (for example from a PC install), tap **Existing install**, browse to the folder that **contains** `FINAL FANTASY XI` (such as `/storage/emulated/0/Game` or `/sdcard/SquareEnix`), and tap **Use this folder**.

![Choosing an existing game folder](screenshots/android/04-choose-existing-folder.jpg)

Once the folder is set, tap **Start**:

![Folder set and ready to tap Start](screenshots/android/05-folder-set-start.jpg)

> [!NOTE]
> You can change the game folder later from **Config > Game data** on the title screen. App configuration, mods, logs, and caches stay in app storage.

## 4. Log in to a server

When the title screen loads, set **Server Type** to **Private** (or **PlayOnline** for retail), enter your server address, account name, and password, and optionally tick **Remember password**.

![Title and login screen](screenshots/android/06-title-login.jpg)

- Tap **Update** on the title screen if your game files need retail patches or if a newer `vana-client` APK release is available.
- If a private server uses a self-signed TLS certificate and its key changes later, see [Server certificates](certificates.md).

### Switching apps during a game

Once you enter a zone, Vana keeps the existing connection active while you switch apps or lock the screen.
Drawing and movement pause. The server keeps running, so leave your character somewhere safe.
Return through Recents or tap the **Game session** notification if you have enabled notifications for Vana.

Keeping the CPU available in the background uses extra battery. Return to the game to release the CPU lock,
or log out to stop the service. It also stops after a minute without a server response. Android deep sleep,
a network change or a server timeout can still disconnect you. Vana won't automatically sign you back in.

### Classic display on wide phones

Choose **Menu > System > Config > Misc. 2 > Aspect Ratio** in game. On phones wider than 16:9,
choose **16:9** to keep the same model and text proportions as a 16:9 display with more scenery at the sides.
Changing this slider selects **Config** under **Settings > Screen > 3D Aspect**.

If 16:9 was already saved, check **3D Aspect** once. **Window** follows the screen directly and **Config**
uses your selected ratio. **Menu Size** sets the height used to draw the Classic menus. The width adjusts
to match. These settings leave the touch controller in place.

## 5. Choose touch controls

This build enables the [native PS2 layout](gamepad.md#android-touch-controller) from the login screen onwards.
Use the D-pad or left stick to navigate. Tap the side tab and choose **Edit** to customise the layout.
Drag the tab or either tool button to dock it on the left or right.
The round keyboard button starts between Select and Start. Move or resize it separately in **Edit**.

### Built-in GPS

Tap **GPS** in the field to open [Wayfinder](wayfinder.md). Tap the map and choose **Set destination**,
or use **Find a zone** to browse regions, type or speak. Follow the trail on foot. The APK installs Wayfinder with
touch access on first launch. You can switch it off in **Settings → Mods → Wayfinder**.

### Optional legacy Touch Controls

Tap **Pad on** to switch off the native overlay before using the original mod.

The APK bundles **Touch Controls** for on-screen movement, camera, and menu buttons. When you first enter the game, check the chat log for a mod update notice (`Updates are available for 1 mod (Settings > Mods).`).

![In-game view showing the bundled Touch Controls panel and mod update notice](screenshots/android/08-touch-controls-update-notice.png)

1. Open **Menu > System > Config**:

![Opening System > Config from the menu](screenshots/android/09-menu-system-config.png)

2. Go to **Settings > System > Mods** and tap **Open Mods Window**. On the **Installed** tab, select **Touch Controls** and tap **Update**:

![Updating Touch Controls in the Mods window](screenshots/android/10-mods-update-touch-controls.png)

3. After updating, the chat log will note that Touch Controls needs permissions (`input.capture`, `ui.native`):

![Chat prompt asking to allow Touch Controls permissions](screenshots/android/11-touch-controls-permissions-prompt.png)

4. Open the **Permissions** tab on **Touch Controls** and turn **ON** both **Allow taking input** and **Allow game windows**:

![Enabling Allow taking input and Allow game windows for Touch Controls](screenshots/android/12-touch-controls-permissions.png)

5. If Touch Controls was suspended while waiting for permissions, run `/lua reload touch-controls` (or `/lua reload`) in chat to restart it.

## 6. Install server or local mods (optional)

In the **Mods** window, switch to **Get mods**:

- **Server** tab: install mods published by your server (for example **Mobile UI**, **Command Script**, or server-specific packs).
- **FOUND IN THE DOWNLOADS FOLDER** / **Install from File...**: place `.zip`, `.7z`, or `.rar` mod archives in `/storage/emulated/0/Download` and install them directly from here.

![Get mods tab and updated Touch Controls edge panels](screenshots/android/13-get-mods-and-updated-touch-controls.png)

## Tips

- **Full screen**: `vana-client` runs in immersive mode (status and navigation bars hidden; swipe from the screen edge to peek).
- **Clearing app data**: Android **Settings > Apps > vana-client > Storage > Clear data** removes `config.json`, saved logins, mods, and logs in app storage, but leaves your game files on shared storage untouched. On the next start, the client opens a recovery screen so you can verify or re-link the existing folder without re-downloading.
