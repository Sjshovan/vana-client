# Android game files and server profiles

Vana keeps each server’s connection, game files and update source together. You can start with the server you want to play and keep existing game folders in place.

## Choose a server

The Android preview opens on the dashboard. Tap **Choose server** on a fresh install or **Servers** to switch. If Android asks for **All files access**, grant it and return to Vana to continue where you left off.

The launcher uses touch. Swipe to scroll, tap a row to open it and use **Back** to return. If LoTekkie’s Tools and Gamepad are enabled, the on-screen controller appears at login and stays available during character selection and gameplay.

1. Choose **Retail**, **Custom server** or a connection under **Private servers**. On **Custom server**, enter a hostname or IPv4 address. A name is optional. Use **Advanced ports** if the operator gave you different login, data or view ports. If the operator provides a [server profile](#custom-zip-profile-format), **Add from URL** works without entering a host.
2. Tap **Install** on a supported server or **Resume installation** to continue. For an existing folder, open **Other setup options** or **Manage game files** and tap **Choose existing folder**. Select the folder containing `FINAL FANTASY XI` or the game folder itself. On a custom server, tap **Choose game files**.
3. If a download review appears, check the source and size before continuing. For a saved profile with game files ready, choose **Use this server**.
4. Tap **Play now** to start the game, including the opening movie if enabled and available. Sign in with an account for the selected server. You can still change servers at login. The first installation becomes the default. Picking another private profile leaves the default folder intact. Retail uses the default, so selecting different Retail files updates that path.

Only use files you have permission to use. Confirm that the server allows this client before signing in. A listing in the [private server directory](https://github.com/XiPrivateServers/Servers/blob/main/SERVERS.md) does not establish support.

## Manage the launcher

- **Servers** shows the state of each local installation. **Ready** means the file checks passed. It doesn't check server availability or your account. **Resume** indicates an interrupted installation or a reusable base. **Check files** flags a saved folder that needs attention. **Set up** starts a new installation.
- **Edit connection** changes the login host or ports of a ready private server. Game files, DAT selections and the update source stay with the original profile. Sign in separately at the new address. **Restore default** fills in the original address. Tap **Save and use** to apply it.
- **Try this server** checks for an existing folder or a compatible base and selects it without a full scan. If a suitable folder isn't available, Vana opens **Game files**. Tap **Play now** from the dashboard to sign in.
- **Game files** lists installations on this device. Pick one to see its folder, check the files or look for updates where supported. Use **Add installation** to set up another server.
- **Installations** shows storage usage. Vana measures it in the background and updates totals after installs, updates and removals. **Exclusive** counts files used by one installation. **Shared** counts files used by multiple installations, including the Square Enix base. The total counts each shared file once. Each installation's row shows all the shared data it uses, so adding those rows together would count some files more than once.
- **Downloads** includes staged installer files. **Other game files** includes incomplete installations and unreferenced library objects. Vana keeps completed measurements across server switches and restarts. Use **Refresh sizes** to recount files changed outside Vana. A partial count means some paths could not be read or resolved.
- **Game files → Installations → [server] → Remove installation** shows the folder and other servers that will need files. For imported games, **Unlink only** keeps the files. Permanent deletion requires a separate confirmation and removes the displayed `FINAL FANTASY XI` folder, including any local settings and mods inside it. Its parent and sibling folders are left alone.
- Removing a profile or the **Square Enix base** keeps DATs referenced by any other installation. If Vana cannot check another index, it leaves the shared files in place. Servers linked directly to a deleted folder show **Needs files** until you link or install a replacement.
- **Verify** checks the selected installation. When a supported managed copy has missing mapped files, **Repair game files** uses that server’s adapter. **Done** returns to the list without switching servers.
- **Settings → Automatic updates** is on by default. **Play now** checks the active managed server for updates. Turn this off for manual checks under **Game files**. This setting does not affect the APK, retail updater or mod catalogues.

## Login methods

Vana chooses the login method separately from the file installer. Retail uses PlayOnline. Private servers default to Vana's native sign-in, including the Eden preset. A selectable profile confirms only that Vana can open the local files. Each server determines which clients it accepts.

For an explicit choice, add a `server_login_adapters` object to the local `config.json`. This example keeps the regular server online and disables login for a test server on the same host.

```json
{
  "server_login_adapters": {
    "game.example": "native",
    "game.example:55231-55230-55001": "offline",
    "playonline": "playonline"
  }
}
```

Use the lowercase profile host. Append `:login-data-view` for nonstandard ports. **Edit connection** keeps the selection with the original profile. Remove an entry or use `default` to restore automatic selection.

An unknown method or a mismatch between retail and private sign-in blocks login and account actions. You can still manage game files. A download manifest cannot register a login method. New methods require an implementation in the client.

## Files and updates

The setup screen shows completed steps, the current step and what comes next. The graph measures recent throughput in MB/s or files/s. Its history continues across package changes and app switches. The time estimate covers the current step.

HorizonXI and custom ZIP profiles use the same four steps for a fresh install or an update.

1. **Download packages** checks space for the remaining downloads and collects all required archives. The counter covers their combined size.
2. **Install game files** checks space for the unpacked files, skips superseded copies, applies the packages in version order and applies the server overlays once. The counter covers the whole file list.
3. **Verify installation** checks the final file tables, command layout and required resources before marking the new build ready.
4. **Clean up** removes the installation packages and reports how much was removed. Other servers and shared game files stay in place.

Allow enough room for both the downloads and the installed game. If you run out of space or stop before verification, choose the same server and folder to retry. Vana checks saved ZIPs and BitTorrent pieces again. It can repeat extraction. A partial HTTPS ZIP restarts from the beginning of that file.

On Android, allow notifications when you start an installation to see its progress outside Vana. Tap the ongoing **Game files** notification to return. You can still install with notifications off. To enable them later, open Android Settings → Apps → Vana → Notifications.

| Choice | How to get the files | How to update |
| --- | --- | --- |
| HorizonXI | **Install HorizonXI** downloads a complete copy. You can start here on a new device. | **Check for updates** on a managed copy uses the [install feed](https://api.horizonxi.com/api/v1/launcher/install-game) and the update feed for the installed build. |
| [CatsEyeXI](https://catseyexi.com/download) | **Install CatsEyeXI** reuses matching local files and downloads changes from the game and overlay lists. Vana can install a base first. Allow about 35 GB for a new setup. | **Check for updates** compares the lists and downloads the changes. Vana automatically tries a Square Enix base for large downloads. |
| [Eden](https://edenxi.com/install) | **Install Eden** uses the 5.8 GB build 535 archive. Allow 21 GB for setup. | **Repair game files** reinstalls the pinned build. There is no automatic patch feed. |
| [VanaDreams](https://vanadreams.org/download) | **Install VanaDreams** downloads the game directly from VanaDreams. Allow about 25 GB for the initial install. | **Check for updates** compares the installed packages with the current manifest. |
| [Phoenix](https://phoenix-xi.com/getting-started) | **Install Phoenix** applies 159 server DATs to an updated Square Enix base. | **Repair game files** reapplies the pinned DAT release. |
| [Supernova](https://supernovaffxi.wordpress.com/get-started-on-supernova/client-installation/) | **Install Supernova** applies the seven server DATs. It uses the base soundtrack. | **Repair game files** reapplies the pinned DAT release. |
| Retail | Choose an existing Square Enix folder or **Download Square Enix files**. | Use Vana’s usual game and Viewer update flow. Retail sign-in was not tested for this preview. |
| Custom or LAN | Import compatible files, download a separate Square Enix base, or use **Install from server URL** with the JSON format below. | Managed ZIP installs use their saved feed. The base downloader patches at setup. Check with the operator before updating a separate base or imported folder. |

For a server on your computer, use the PC’s LAN address on the same Wi-Fi network. `localhost` and `127.0.0.1` reach the phone itself. A login address provides no information about where to download assets. Ask the operator which game build and patches to use. Base downloads use `Game/Vana/Bases/<endpoint>`.

The picker separates profiles by host and the three ports. It remembers each profile’s game folder, saved accounts, trust choices and enabled DAT packs. Use **Account → Game files** to reassign an existing login or **Config → Game data** to change the default.

### Phoenix and Supernova

Choose **Servers**, select the server and tap **Install**. If there is no updated Square Enix base, Vana sets one up first. Allow about 35 GB for that first setup. The launcher checks the server pack against its expected size and SHA-256. If you close Vana, choose **Resume installation**. A complete, verified pack can be reused.

If SJ59 stopped at **Clean up** with “Unrecognized command layout”, update to SJ60 or later and tap **Resume installation**. Keep the base and server files in place. Vana copies the same updated `FFXiMain.dll` that the base uses at runtime. If the previous installer already removed the archive, Vana checks each saved server DAT against the release checksums. A complete match lets it finish without downloading the pack again. Vana now keeps the archive until validation succeeds.

**Link shared files** connects the profile to the base before **Apply server DATs** starts counting replacements. The profile keeps its own DLL and file tables. It reads unchanged sounds and movies directly from the base. Local overrides take priority. Files copied by an older build stay in place. Removing the base affects every profile that uses its media. Review the affected servers in the removal screen before confirming.

These presets install fixed DAT releases. Check the server’s setup guide and client rules before signing in. File verification alone cannot confirm login compatibility.

### Eden

Choose **Servers → Eden → Install Eden**. Vana uses `Eden535.zip` in Android’s Downloads folder if present. Otherwise it downloads the archive from [Eden’s published mirrors](https://edenxi.com/api/v1/misc/config). An interrupted in-app download resumes on retry. If you supplied an incomplete ZIP, finish downloading it or move it out of Downloads first.

Vana verifies the SHA-256 of the enclosed game pack before extraction. It shares identical DATs with other installations and keeps Eden’s DLL and file tables in the Eden profile. Stopping during extraction requires reading the pack again. Vana reuses matching files already in the library.

File verification does not confirm login or command compatibility. Direct sign-in failed during the TLS handshake in testing. Build 535 uses different command IDs for `/heal`, `/yes`, `/no` and `/wave`. [Eden’s rules](https://edenxi.com/rules) require the unmodified Eden bootloader.

**Servers → Eden → Account setup guide** opens [Eden’s instructions](https://edenxi.com/install). Register through **Create New Account** in the official Eden bootloader. Vana uses its standard private-server login method and does not run the Windows loader.

If a clean Square Enix installation is available, **Try this server** can reuse it. To select a different installation, open **Set up game files → Choose existing folder**. Review the file and command checks before selecting the folder. Vana keeps folders managed by other servers separate.

To inspect a local archive without installing, choose **Check Eden535.zip** on the game files page. Vana reads the command table in `FFXiMain.dll` after verifying the pack and leaves the selected installation unchanged.

### VanaDreams

Choose **Servers → VanaDreams → Install VanaDreams**. Allow about 25 GB. No other game installation is required. The preset uses `vanadreams.online`.

For a new account, choose **Play**, enter the username you want in **Account** and enter a new password. Leave **One-time code** blank. Tap **Create account** at the bottom. If the server confirms creation, tap **Log in**. The separate **Account** button opens settings for an existing account. Both buttons need a username and password first.

Vana reads the [server version](https://vanadreams.org/api/public/vanadreams/status) and requests the corresponding [launcher manifest](https://github.com/VanaDreams/vanadreams-ashita/blob/main/launcher/VanadreamsLauncher/Services/ClientInstall.cs). It installs the game packages and PlayOnline dictionary, skipping the Windows viewer and Ashita packages. Each ZIP is checked against its declared size and SHA-256. The first changed ZIP and any later packages are reapplied in order so a later DAT patch keeps precedence. Completed package hashes are recorded only after verification. This integration is experimental. File checks alone do not establish login compatibility.

### CatsEyeXI updates

The default login host is `server.catseyexi.com`. Vana can reuse a managed CatsEyeXI installation under the old `connect.catseyexi.com` folder. Leave that folder in place. A dropped transfer retries the affected request up to twice. If setup stops, retry from **Game files** to check saved work and continue.

If CatsEyeXI already lives in another library on this phone, use **Choose existing folder** and select that profile's `SquareEnix` folder. Keep the parent library and its `objects` directory together.

**Check for updates** and automatic updates on **Play now** trust the last completed installation. Vana checks the three layer revisions. When they change, it compares the new file lists with the saved list and only checks added or changed files. A timestamp change by itself does not trigger a game file scan. External edits to unchanged files can go unnoticed. Use **Verify** and **Repair game files** for a full comparison.

Older installations can save the current file list without a scan if the installed revision still matches. If the old list is unavailable and the revision has changed, choose **Verify and update** to establish a new baseline. You can skip the update on Play if the installation is ready. Interrupted installations require **Verify and resume** before play.

Vana checks the main game, Ashita DAT overlays and CatsEye UI in that order. When two lists supply the same file, the later list wins. Vana uses that list’s revision for the HTTPS download. The launcher’s short file tags help detect changes but cannot authenticate files.

Vana identifies itself as `vana-client`. Each running app starts at most ten CatsEye requests per second, including checks and retries. One update uses up to four transfers, fewer if the server sets a lower limit. These are Vana’s own limits. If the server requests a pause, wait and use **Check for updates** again. The running app shares the pause across downloads.

## Shared DAT library

The launcher keeps Square Enix bases in `Game/Vana/Bases/<endpoint>` and server profiles in `Game/Vana/Library/profiles/<endpoint>`. They use the same library of numbered ROM files. If the Square Enix base, CatsEyeXI and HorizonXI all need the same file, Vana stores one copy. If one installation needs different bytes at the same path, it gets its own version. Each installation resolves its DAT IDs through its own VTABLE and FTABLE.

Vana adds a new base to the library after patching it and before comparing server files. On upgrade the dashboard automatically organises completed bases previously installed by Vana. This one-time local operation shows progress and requires no game downloads. Vana saves the index in batches before removing the corresponding loose DATs. If interrupted, the launcher can resume with the remaining files on the next start. Imported game folders stay in place.

CatsEyeXI supplies individual file tags. Vana reads the lists before installing anything. With no local game to reuse, Vana obtains a Square Enix base first for a large list. If you installed HorizonXI first, Vana compares those files with the CatsEyeXI lists. When more than 4,096 files are still missing and no completed Square Enix base was available, Vana installs one and compares again. Once the comparison includes a completed base, Vana downloads all remaining changes, even if more than 4,096 files remain. The same request limits apply throughout. DLLs and tables come from the selected server. Matching media stays local to each profile.

HorizonXI supplies torrent archives, while VanaDreams and custom ZIP profiles supply HTTPS packages. These installs can start directly. Vana downloads the required packages and shares matching DATs during extraction. It cannot request individual DATs from an archive-only feed. Torrent updates found on Play and full archive repairs show a review before downloading.

Routine package checks use the installed build or package list. Use **Verify** if you suspect a missing file. During repair, Vana can restore a missing shared DAT from another installation if the bytes match its saved SHA-256. Existing ordinary folders can supply matching files and stay in place. A matching DAT from an ordinary folder is copied into the library on demand. The original is preserved. An imported folder without a managed update source never receives automatic server updates.

Each profile has its own `FFXiMain.dll`, file tables and update state. Its `.vana-rom-v1.json` maps numbered ROM files to SHA-256 objects in `Game/Vana/Library/objects`. An update can change one profile’s reference while others keep the old data. Phoenix and Supernova store the folder name of their shared base in `.vana-media-base`. Full game packages and CatsEyeXI keep their own media. Vana applies enabled DAT mods after resolving the profile’s files. This storage layout does not translate older command IDs or pin the lobby protocol.

The version on the login screen is the game version sent to the lobby. The launcher shows the Android app version separately. Vana reads a private server installation’s update record or `patch.ver` when you select it and checks again at sign-in. A DAT overlay can inherit its shared base’s version only when the profile’s active DLL matches the base patch manifest. If Vana can’t establish a profile version, it uses the configured default. Switching servers leaves that default unchanged.

Keep `Game/Vana/Bases` and `Game/Vana/Library` together when moving or backing up your files. Both need the shared objects. Use Vana to update them. A successful update can release files that no installation still references. Two profiles pointed at the same ordinary folder still share every change to that folder.

The file check reads the stock FTABLE and VTABLE pairs through ROM10, counts distinct referenced files with nonzero size, checks four command IDs in the selected DLL and looks for the English emote resource. It runs on a worker when you import a folder. Missing files can include content a server omits. Ask the operator if in doubt. The check cannot verify the contents of every file or the server’s login protocol. Vana reads FFXiMain.dll as data and never executes it.

## Other installation methods

Use **Custom server** for addresses outside the preset list. These examples explain why the picker asks you to choose files. None of these servers has been tested with this preview.

| Server | What to check before importing |
| --- | --- |
| [DriftwoodXI](https://xi.driftwoodgaming.com/download) | Check the specific client build required by the launcher before updating anything. A newer retail build can be incompatible. |
| [Valhalla](https://www.valhalla.group/home/doku.php?id=updating) | The update guide assumes an existing PlayOnline installation and a server that has moved to the new client version. |
| [Gaia XI](https://gaiaxi.com/res/info/guides.xi?do=setup) and [FFEra](https://ffera.fandom.com/wiki/Installation) | Their guides describe Windows setup. Vana cannot run those launchers. Confirm the required build, connection protocol and patches with the operator. |

## Optional catalogues

Under **Catalogue** at login, a server can recommend a GitHub repository for optional Lua mods and DAT packs. The [catalogue template](https://github.com/arusiasotto/vana-server-catalogue-template) reads `catalogue/mods.json` and `catalogue/dats.json` from `master`. For example, its [VanaDreams pack](https://github.com/arusiasotto/vana-server-catalogue-template/blob/master/catalogue/dats.json) is intended only for that server. Installed packs share disk space. Switching profiles restores the enabled DAT choices and leaves Lua settings alone. No catalogue is required for sign-in or a base installation.

### Publishing a replacement DAT pack

For a server with a known compatible base, use a server-specific pack ID and publish a complete set of the authorized replacements over that base. When updating a pack, Vana replaces the prior pack directory. Keep all changes still needed in the new version and drop any that should revert to the base. Increment the version and update each archive’s size and SHA-256 digest.

A scheduled workflow can compare public server manifests against a pinned base and flag changes for review. Only publish files the operator permits you to distribute. Check that each replacement is a ROM path known to the base tables. Changes to file tables, the command DLL, music or the login protocol need a different installation or client update. The current catalogue does not validate the target base build or automatically provision a server during setup.

## Managed downloads

Review the destination, version and size before downloading. The older folder controls under **Config → Game data** also allow a custom installation location.

**HorizonXI** reads the install and update feeds directly. Existing managed installations can still update in **Game/HorizonXI-Vana**. The download uses BitTorrent with uploading disabled. Peers can see your IP address. Allow about 30 GB free for a fresh installation of the verified release, including temporary files. Use Wi-Fi. You can switch apps during installation. Leave Vana in Recents and avoid force-stopping it. If a download stops, choose the same source and destination to retry. Keep other updaters and clients closed. No game assets are in this repository.

The server install is separate from the Square Enix downloader, APK updates and optional mod catalogues. A managed folder is excluded from the retail game updater. A pending write blocks using that folder until a retry succeeds. File replacement is per file. There is no complete snapshot rollback. Stock DAT and music files underneath Pivot replacements are retained in the destination so that an update can restore the stock layer before applying new overlays.

## Custom ZIP profile format

Choose **Servers → Custom server → Add from URL** and enter the public HTTPS link to the JSON file. Check the host, folder and download size before accepting. This uses the standard ports 54231, 54230 and 54001. For other ports, choose **Custom server → Advanced ports**, then **Choose game files → Install from server URL**. To get newer builds, open **Game files**, select the installation and tap **Check for updates**.

### For a server operator

If you can distribute a complete game ZIP and ordered ZIP patches, generate the profile locally with Python 3.11 or newer. Each ZIP starts with `SquareEnix/FINAL FANTASY XI/`. Keep account data, plugins and executables out of it. Use a new filename for each patch.

```sh
python scripts/server_profile.py --name "Island" --host play.example.org --url https://files.example.org/game/ base.zip patch-2.zip > server.json
```

The script checks the layout, counts bytes and calculates SHA-256. It creates no archives and uploads nothing. Host the ZIPs at the given URL and publish the JSON as UTF-8 at a stable public HTTPS address. Share only the JSON link with players. For an update, repeat the command with the same ordered files and the new patch at the end. Keep earlier builds immutable. Vana skips completed builds and rejects gaps and downgrades.

If the server already publishes a different manifest, a server-side converter can generate this JSON when the ZIPs change. A Windows installer alone is insufficient. Ask the operator for an authorized archive source or import a compatible installation. A server that uses standard files can use **Custom server → Download Square Enix files**. Use a [catalogue](https://github.com/arusiasotto/vana-server-catalogue-template) for optional DAT replacements over a known compatible base. New archive protocols or login requirements may require client changes.

### Example profile

The login hostname alone does not identify an installer. Use an existing legal installation or supply the HTTPS URL of a compatible profile from a trusted source. You can put just the URL in **Download/vana-server.txt** and tap **Read URL**. The URL is retained in the installation marker in shared storage. Use a public URL without credentials. Never put passwords, tokens or account details in a profile.

This is a new format for this build. The picker checks the declared login host against the selected server before offering a download. A profile cannot change saved credentials, grant permissions or launch a program. The optional catalogue field is shown for reference. It does not install mods automatically.

```json
{
  "format": 1,
  "name": "Example server",
  "server": "login.example.invalid",
  "catalogue": "owner/catalogue",
  "archives": [
    {
      "build": 1,
      "version": "1.0",
      "url": "https://files.example.invalid/base.zip",
      "size": 12345,
      "sha256": "0000000000000000000000000000000000000000000000000000000000000000"
    }
  ]
}
```

This example is intentionally nonfunctional. Each archive needs its real byte count and SHA-256 digest. Build 1 contains a complete authorized installation. Append ordered patches with consecutive integer builds. An optional `delete` array takes relative game file paths. The directory layout starts at `SquareEnix/FINAL FANTASY XI/`, with the file tables and FFXiMain.dll. The client also understands the PlayOnline dictionary and Horizon's Pivot file layout. Unsupported launcher protocols need an adapter. A catalogue listing optional modifications cannot supply a missing base installation.

## Verify on a device

Check the active folder for the selected host. On a server that permits the client, manually try /heal while idle and again to stand. Try /yes, /no and /wave as typed commands and as the corresponding default macros. Check the animation, chat text and a second player's view if possible. Return to the login screen and switch to the original directory. The file checks cover four command IDs and the English Horizon emote resource. They do not establish full protocol compatibility.
