# Wayfinder

Wayfinder is an optional Lua mod for this Vana Client build. It gives walking directions on a phone or desktop.
It never moves the player or sends game commands. Check your server's addon rules before connecting.
[HorizonXI publishes its own list](https://horizonxi.com/addons).

## Android

This APK includes Wayfinder. On first launch it installs the mod and turns it on. Tap **GPS** in the field.
Use **Settings → Mods → Wayfinder** to turn it off or on. The only permission it receives on first install is
`input.capture`, which lets it claim touches starting on its own controls. The mod does not need network access.

APK updates refresh an unchanged bundled copy and keep your preferences and saved pins. A manual installation
or a folder with local edits keeps its own files and switches. If you previously installed the ZIP yourself,
check that **Wayfinder** and its touch permission are enabled in **Mods**.

The PS2 pad receives touches first. If a control covers the map, fold out the side tab and switch the pad off
while placing the pin. Switch it back on afterwards.

On clients without the bundled copy, use **Settings → Mods → Install from File** in Classic or
**Get mods → Install from File** in Modern. Choose the Wayfinder ZIP and enable it. Mouse users can click
the controls directly.

## Directions

- Tap **GPS** or enter `//gps`. Tap an owned map, then **Go** for this destination or **Save & go** to keep a pin.
  **Pins** recalls a saved destination. Tap **Del** and then **Yes** to remove a pin.
- **Zones** lists known destinations. Select one to get directions to the next exit. The arrow follows the
  camera above your character. The number is estimated walking distance in yalms to the current exit or final
  pin. The rows below show the remaining zones in order. They update after every crossing.
- **Clear** ends guidance and keeps saved pins. **Close** leaves guidance running.
- Use `//gps save Home` to mark where you stand. `//gps go Home` returns to that pin.
  `//gps zone La Theine Plateau` and `//gps zone 102` select the same zone.
  `//gps pins`, `//gps zones` and `//gps clear` are shortcuts. Pins and the active destination use per-character storage.

## Scope and tests

The [zone graph](../crates/vana-client/assets/wayfinder/links.lua) contains the directed crossings from
[Vana's zone table](../crates/vana-client/data/zonelines.txt), excluding links back to the same zone.
That table is based on LandSandBoat. A shortest list of zone transitions is provisional beyond the loaded
zone. Server differences, unlock requirements, switches, ferries, lifts, teleportation and scripted transfers
can make a trip impossible. The graph cannot predict these. A missing local exit invalidates that first hop.

The mod uses `game.floor` and `game.raycast` in short slices to search the loaded zone. It samples the ground
and checks for walls along each segment. It can miss narrow passages, moving obstacles, steep surfaces and
connections between floors. It stops showing the arrow when it cannot find a path. Walk to a different spot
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
With a configured installation, run
`cargo test -p vana-client --lib -- --ignored west_ronfaure_exit_on_local_ground` to compare a local crossing
against the client's walking collision.
