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

In the Android source preview, a clean installation opens **Set up Vana**. Tap **Open Android settings**, allow **All files access** for Vana and return to the app. This lets Vana save and read game files in shared storage. If access is already granted, setup proceeds directly to the server list.

Earlier builds show **FINAL FANTASY XI game files**. Use **Open settings** in Step 1 and then **Choose a server** in Step 2 if available. A recovery screen means Vana found files or a partial installation. Check the existing files before starting another download.

## 3. Set up the game files

Choose a server **before login**. Swipe the list to scroll, or use the D-pad, Cross and Circle. The [server guide](android-server-installs.md) explains each source and update method.

- **HorizonXI** downloads the complete game directly on the phone. Select **Install HorizonXI**, review the download and tap **Download and install**. Allow about 30 GB free. This uses BitTorrent and peers can see your IP.
- **Retail** offers **Download Square Enix files**. **Custom server** offers that same base installer or a compatible server-provided HTTPS profile. Confirm the required client build with the operator.
- **Import only** means this preview requires prepared files. The server’s desktop launcher may also be required for login. Check before downloading.
- **Choose existing folder** scans an installation already on the phone. Choose **Use these files** after checking the results.

Use **More** for manual setup. The old setup screen still lets you browse installation folders. Once you have selected or installed the game files, Vana loads the title screen. For existing installations you can also use **Config → Game data** to change the default.

## 4. Log in to a server

Use the selected server’s account and password on Vana’s sign-in form. To switch later, tap **Server** or **Host**. For retail choose **Retail** and use the PlayOnline form.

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

[Navigator](navigator.md) is off by default. To use it, turn it on in **Settings → Mods → Navigator**
and tap **GPS** in the field. Tap the map and choose **Set destination**, or use **Find a zone** to browse
regions, type or speak. Follow the trail on foot.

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
