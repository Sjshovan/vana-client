# Android game files and server profiles

This experimental build installs beside the original Android app. The two apps have separate settings. Both can access shared storage once you grant access. Leave the original FFXI files in place.

## Using existing files

1. Open the new client, allow file access, and choose **Existing install**. Pick the folder containing **FINAL FANTASY XI**. Tap **Start**. This becomes the default game directory.
2. At login, enter or select the private server you intend to use. Open **Account → Game files → Choose folder**.
3. Browse to the server's separate installation. For a Horizon copy made by the USB or Termux installer, use **Game/HorizonXI-Vana/SquareEnix**. Tap **Use for server**.
4. To remove that assignment, choose **Account → Game files → Use default**. Change the global default separately in **Config → Game data**.

The server name selects a saved game directory. The files in that directory determine the command table and DAT index. The client reads FFXiMain.dll as data. It never executes it. Two servers with the same compatible files may use the same directory. Keep independently updated installations separate.

## New install or update

Choose **HorizonXI install / update** or **Server profile** on the first screen, under Config → Game data, or in the per-server folder picker. Select a parent and a dedicated subfolder, then tap **Check install and updates**. Review the name, destination, version and download size before selecting **Download and install**. The first screen uses your selection as the default. From the other screens, choose **Use these files** and confirm the folder assignment. You can also go back without switching.

**HorizonXI** reads the install and update feeds directly. The folder defaults to **Game/HorizonXI-Vana**. The download uses BitTorrent with uploading disabled. Peers can see your IP address. Allow about 30 GB free for a fresh installation of the verified release, including temporary files. Use Wi-Fi and keep the app open. If a download stops, choose the same source and destination to retry. Keep other updaters and clients closed. Server updates are user-initiated. No game assets are in this repository.

The server install is separate from the Square Enix downloader, APK updates and optional mod catalogues. A managed folder is excluded from the retail game updater. A pending write blocks using that folder until a retry succeeds. File replacement is per file. There is no complete snapshot rollback. Stock DAT and music files underneath Pivot replacements are retained in the destination so that an update can restore the stock layer before applying new overlays.

## Other servers

The login hostname alone does not identify an installer. Use an existing legal installation or supply the HTTPS URL of a compatible profile from a trusted source. You can put just the URL in **Download/vana-server.txt** and tap **Read URL**. The URL is retained in the installation marker in shared storage. Use a public URL without credentials. Never put passwords, tokens or account details in a profile.

This is a new format for this build. The profile declares the login host for review. You choose that host and assign the folder at login. A profile cannot change saved credentials, grant permissions or launch a program. The optional catalogue field is shown for reference. It does not install mods automatically.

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
