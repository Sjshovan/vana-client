# Android game files and server profiles

This experimental build installs beside the original Android app. The two apps have separate settings. Both can access shared storage once you grant access. Leave the original FFXI files in place.

## Choose a server

In the Android source preview, grant **All files access** and return to Vana. On a clean install, **Choose a server** opens automatically before login. Tap **More** for manual setup. Existing players can tap **Server** or **Host** at login. Swipe to scroll and tap to select, or use the D-pad, Cross to select and Circle to go back. Your usual control layout returns when the picker closes.

1. Choose a preset or **Custom server**. Presets fill in the host. A custom profile takes a name and a hostname or IPv4 address. Use **Advanced ports** if the operator gave you different login, data or view ports.
2. Choose an installation method below. To import, open **Choose existing folder** and select the folder containing `FINAL FANTASY XI` or the game folder itself. For example, a Horizon copy from the Termux installer usually lives in `Game/HorizonXI-Vana/SquareEnix`.
3. Review the file check and select **Use these files**. For a saved profile, **Use this server** returns straight to Vana’s sign-in form. Choose **Check game files** to repeat the scan. Back out before selecting a folder to keep your current login.
4. Sign in with an account for that server. Vana still handles passwords, one-time codes and PlayOnline. The first installation becomes the default. Picking another private profile leaves the default folder intact. Retail uses the default, so selecting different Retail files updates that path.

Only use files you have permission to use. Confirm that the server allows this client before signing in. A listing in the [private server directory](https://github.com/XiPrivateServers/Servers/blob/main/SERVERS.md) does not establish support.

## Files and updates

| Choice | How to get the files | How to update |
| --- | --- | --- |
| HorizonXI | **Install HorizonXI** downloads a complete copy. You can start here on a new device. | **Check for updates** on a managed copy uses the [install feed](https://api.horizonxi.com/api/v1/launcher/install-game) and the update feed for the installed build. |
| [CatsEyeXI](https://catseyexi.com/download) | Experimental. Follow the server guide, prepare a copy on PC and import the folder. The [custom DAT repository](https://github.com/CarverXI/catseyexi_dats) alone is incomplete. | Use the server’s updater and refresh your separate copy. Native sign-in and automatic updates are unverified. |
| [Eden](https://edenxi.com/install) | Experimental. Import a copy prepared with Eden’s installer. Eden publishes a [custom loader](https://github.com/EdenServer/xiloader). | Use Eden’s updater on PC and refresh the copy. Importing files does not establish login compatibility. |
| Retail | Choose an existing Square Enix folder or **Download Square Enix files**. | Use Vana’s usual game and Viewer update flow. Retail sign-in was not tested for this preview. |
| Custom or LAN | Import compatible files, download a separate Square Enix base, or use **Install from server URL** with the JSON format below. | Managed ZIP installs use their saved feed. The base downloader patches at setup. Check with the operator before updating a separate base or imported folder. |

For a server on your computer, use the PC’s LAN address on the same Wi-Fi network. `localhost` and `127.0.0.1` reach the phone itself. A login address provides no information about where to download assets. Ask the operator which game build and patches to use. Base downloads use `Game/Vana/Bases/<endpoint>`. Server ZIP downloads use `Game/Vana/Servers/<endpoint>`.

The picker separates profiles by host and the three ports. It remembers each profile’s game folder, saved accounts, trust choices and enabled DAT packs. Shared files still change for everyone who uses them. Give each independently updated installation its own folder. Use **Account → Game files** to reassign an existing login, or **Config → Game data** to change the default.

The file check reads the stock FTABLE and VTABLE pairs through ROM10, counts distinct referenced files with nonzero size, checks four command IDs in the selected DLL and looks for the English emote resource. It runs on a worker when you import a folder. Missing files can include content a server omits. Ask the operator if in doubt. The check cannot verify the contents of every file or the server’s login protocol. Vana reads FFXiMain.dll as data and never executes it.

## Other installation methods

Use **Custom server** for addresses outside the preset list. These examples explain why the picker asks you to choose files. None of these servers has been tested with this preview.

| Server | What to check before importing |
| --- | --- |
| [Supernova](https://supernovaffxi.wordpress.com/get-started-on-supernova/client-installation/) | The guide starts with a PlayOnline installation and adds server files, including an NPC name DAT and music. Keep those replacements in the server copy. |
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

**HorizonXI** reads the install and update feeds directly. The folder defaults to **Game/HorizonXI-Vana**. The download uses BitTorrent with uploading disabled. Peers can see your IP address. Allow about 30 GB free for a fresh installation of the verified release, including temporary files. Use Wi-Fi and keep the app open. If a download stops, choose the same source and destination to retry. Keep other updaters and clients closed. Server updates are user-initiated. No game assets are in this repository.

The server install is separate from the Square Enix downloader, APK updates and optional mod catalogues. A managed folder is excluded from the retail game updater. A pending write blocks using that folder until a retry succeeds. File replacement is per file. There is no complete snapshot rollback. Stock DAT and music files underneath Pivot replacements are retained in the destination so that an update can restore the stock layer before applying new overlays.

## Custom ZIP profile format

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
