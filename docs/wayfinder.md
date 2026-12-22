# Wayfinder

Wayfinder is an optional bundled Lua mod with native routing and world drawing in this Vana Client build.
It never moves the player or sends game commands. Check your server's addon rules before connecting.
[HorizonXI publishes its own list](https://horizonxi.com/addons).

## Android

This APK includes Wayfinder. On first launch it installs the mod and turns it on. Tap **GPS** in the field.
Use **Settings → Mods → Wayfinder** to turn it off or on. The only permission it receives on first install is
`input.capture`, which lets it claim touches starting on its own controls. The mod does not need network access.

APK updates refresh an unchanged bundled copy and keep your preferences and saved pins. A manual installation
or a folder with local edits keeps its own files and switches. If you previously installed the ZIP yourself,
check that **Wayfinder** and its touch permission are enabled in **Mods**.

The PS2 pad gets out of the way while the map is open. Closing the map restores your usual controls.
Use the matching client build for the terrain checks, filled arrow, trail and Android picker. Installing
the Lua files alone cannot add these features to an older client.

## Directions

- Tap **GPS** or enter `//gps`. Tap a point on an owned map and choose **Set destination** or
  **Replace pin**. There is one active destination. To edit it, tap its marker. Choose **Move**,
  tap the new position and confirm. **Rename** opens Android text input. **Remove** asks for confirmation.
- Within four yalms on a reachable floor, choose **Remove** to finish or **Keep** to dismiss the prompt.
  Walking away keeps the pin. The next approach can prompt again. **Saved locations** also lists older pins.
- Choose **Find a zone** to browse nearby exits and regions on Android. Type a name or zone number,
  or tap the microphone and speak. Tap the result to start directions. **Back to map** cancels.
  Android handles speech recognition and may use a network provider. The client matches names locally
  against the installed places. It uses the same names to correct common dictation errors in chat drafts.
- Follow the turquoise trail and gold arrow. The distance in yalms covers the current leg. The itinerary
  previews up to three upcoming zones and shows a count for any others. The trail clears when you zone.
  Guidance resumes once the next area's terrain is ready. Use **X** to close the map or `//gps clear`
  to stop guidance while keeping saved pins.
- Use `//gps save Home` to mark where you stand. `//gps go Home` returns to that pin.
  `//gps zone La Theine Plateau` and `//gps zone 102` select the same zone.
  `//gps pins`, `//gps zones` and `//gps clear` are shortcuts. Pins and the active destination use per-character storage.

## Scope and tests

The [zone graph](../crates/vana-client/assets/wayfinder/links.lua) contains the directed crossings from
[Vana's zone table](../crates/vana-client/data/zonelines.txt), excluding links back to the same zone.
That table is based on LandSandBoat. A shortest list of zone transitions is provisional beyond the loaded
zone. Server differences, unlock requirements, switches, ferries, lifts, teleportation and scripted transfers
can make a trip impossible. The graph cannot predict these. A missing local exit invalidates that first hop.

The [native planner](../crates/vana-navigation/src/lib.rs) runs weighted A* on a worker for the loaded zone.
For long trips it first proposes a path using ground samples and short collision sweeps. It then checks the
route with the client's walking simulation, including both sides of any detour it adds. If that fails, it
searches again with the full walking check at each step. It uses that full check from the start for short trips.
Changing the destination or zoning cancels the old search. The Lua fallback uses floor samples and raycasts.
Searches have limits and can miss narrow passages, moving obstacles, steep surfaces and connections between
floors. Wayfinder stops showing the arrow when it cannot find a path. Walk to a different spot
to retry. A map tap uses the available floor near the player's height. Save a named pin while standing at
the destination to record an exact floor.

Other mods can set a verified objective with
`mods.call("wayfinder", "destination", {zone=zone_id, x=x, z=z, y=y, map=page, label=step_name})`.
Use Vana entity coordinates, with Y increasing down. Only zone, X and Z are required. The call returns whether
Wayfinder accepted the destination. It does not establish that the objective exists or that a path is available.
No mission text, NPC or monster database is bundled.

The source lives in [assets/wayfinder](../crates/vana-client/assets/wayfinder). Package the folder as
`wayfinder/` with `mod.toml` and its top-level Lua files. Keep `tests/` in the checkout.
For regression checks set `VANA_MOD_TEST=wayfinder` and run
`cargo test -p vana-client --lib -- mod_tests wayfinder repo_mods_load repo_commands_declared repo_commands_unique`.
With a configured English installation, run
`cargo test -p vana-client --release --lib -- --ignored wayfinder --test-threads=1 --nocapture`
for region matching and offline crossings. These include two separate legs from Tahrongi Canyon
through East Sarutabaruta to Windurst Woods. The test replays the steps against walking collision
and checks that the route reaches the exit trigger. It does not connect to a server.
