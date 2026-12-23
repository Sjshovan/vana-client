# Navigator

Navigator is an optional bundled Lua mod with native routing and world drawing in this Vana Client build.
It never moves the player or sends game commands. Check your server's addon rules before connecting.
[HorizonXI publishes its own list](https://horizonxi.com/addons).

## Android

Navigator is included and off by default. In the field, tap the grid tab to open
**LoTekkie’s Tools** and choose **Enable** under **Navigator**. Reopen the drawer and tap **Open**
to plan a route. The drawer uses the same switch as **Settings → Mods → Navigator**, including
any per-character or per-job settings. Gamepad can stay disabled.

The only permission Navigator receives on first install is
`input.capture`, which lets it claim touches starting on its own controls. The mod does not need network access.

APK updates refresh an unchanged bundled copy and keep your preferences and saved pins. A manual installation
or a folder with local edits keeps its own files and switches. If you previously installed the ZIP yourself,
check that **Navigator** and its touch permission are enabled in **Mods**.

The PS2 pad gets out of the way while the map is open. Closing the map restores your usual controls.
Use the matching client build for the terrain checks, filled arrow, trail and Android picker. Installing
the Lua files alone cannot add these features to an older client.

## Directions

- Tap **Open** under **Navigator** or enter `//gps`. Pinch to zoom around your fingers and drag the map to pan.
  The blue dot marks your position. A soft blue cone on both maps shows which way you're facing,
  even when you turn in place.
  Tap a visible map to drop a pin. [All Maps](gamepad.md#android-touch-controller) also shows installed
  maps without their key items. **Rename** opens Android text input. **Clear** discards a proposed destination.
- Drag a pin for fine adjustments. With a local pin already guiding you, drag it or tap a new spot to update
  the route on release. **Undo** restores the previous pin. **Move** also lets you tap a new spot.
- **Find a destination** or **Search places** opens the picker. Choose a category, then type or speak a name.
  Android speech recognition may use a network provider. Vana matches places locally.
- Tap **Directions** for a preview, then **View steps** to see the numbered turns and crossings.
  The map shows the remaining route in this zone when a map is available. Later zones are provisional
  until their terrain loads. Distances are in yalms. Tap **Start** to begin guidance to a new destination.
- Choose **Walk**, **Chocobo**, **Crystal** or **Ship**. Walk uses your character's full on-foot speed.
  Chocobo uses the same route and estimates riding speed in zones that allow mounts, then foot
  speed in towns and other restricted areas. You handle mounting and dismounting yourself.
- The estimate shows remaining travel time and distance. **Trip** includes the current path and
  straight-line estimates between later crossings. It updates as you move and load each zone.
  **This zone** covers only the visible leg. **To stop** covers the approach to a gate, dock or crystal.
  Waits, loading screens, stops and ride schedules are excluded. When your speed is zero, only
  distance is shown. Server rules and obstacles can change the actual time.
- Choose **Arrow**, **Trail** or **Both**. The arrow follows the next few yalms of the checked path up to the next turn.
  The movable turn card shows your next maneuver and distance. On straight sections **Continue to**
  names the next zone or final pin and shows the distance. Drag it and **Route / End** independently.
  On multi-zone trips, the distance label under the arrow shows your current zone and one line of
  upcoming stops. **+5** means five more zones follow. Open **Directions** to see the full route.
  Navigator remembers both positions for your account. A tap activates a button, while a drag moves the whole card. The game never moves for you.
- **Start** replaces the single active destination. Tap **Route** to review the steps or change the display.
- On an airship route, **Board Airship** means you're at the dock. **Ride Airship** means you're
  on the selected ship and can wait for departure. The walking trail disappears until you step
  back off or reach the other port. **In transit** appears during the flight.
- **X** hides Navigator. With guidance active, opening it again returns directly to **Directions** with
  **Resume**. A different preview won't displace your route until you tap **Start**. With no active route,
  a hidden preview retains your steps, zoom and map position. Each new zone gets its own leg as terrain loads.
- Enable [Mini Map](gamepad.md#mini-map) in the Tools drawer to see the current leg, destination and saved
  pins while Navigator is tucked away. Turning Mini Map off keeps guidance running.
- The **Back** arrow returns from **Steps** to **Directions**, then to the map. Guidance continues
  until you tap **End** or enter `//gps clear`. **End** inside Navigator returns to **Where to?**
  so you can pick a new destination. **End** on the HUD keeps you in the field.
  The compass switches between fitting the route and
  the full map page. The route line dims while you place a pin.
- Within four yalms on a reachable floor, choose **Remove** to finish or **Keep** to dismiss the prompt.
  Walking away keeps the pin. Saved locations remain available from **Saved pins**.
- Use `//gps save Home` to mark where you stand. `//gps go Home` returns to that pin.
  `//gps zone La Theine Plateau` and `//gps zone 102` select the same zone.
  `//gps pins`, `//gps zones` and `//gps clear` are shortcuts. Pins and the active destination use per-character storage.

## Finding an objective

In Classic, open a current quest or mission description. In Modern, select its row. With Navigator enabled,
**Get directions** opens that entry's steps. Choose the stop you need, review the route, and press **Start**.
Closing a preview leaves the previous destination active. At an objective, **Choose another step** lets you
choose the next stop. Arrival alone does not prove that you interacted with a target or finished a step.

The same search works without opening the journal first. **Missions** and **Quests** initially show
the full named catalogue from the installation. **Show active only** filters that catalogue by your
character's journal. **Show all** restores it. Browsing doesn't change your progress or unlock content.
The picker reads the full lists on a worker thread the first time you open each tab. It skips known
reserved slots in the game's name tables. A character can have no active quests and still browse the list.
Use the journal name in your search to distinguish duplicate titles. For example, **Windurst Magicite**
finds the Windurst mission.

| Category | Coverage |
| --- | --- |
| Zones | Named zones from the current installation, grouped by region. A named area may have no known walking route. |
| NPCs | Nearby visible NPCs and guide locations. Exact names can be short. Type three or more characters for partial matches in the installed name files. **Zone only** indicates a name record without coordinates. These files also contain monsters and event actors. |
| Missions and Quests | All installed logs, including unstarted and completed entries. Open the in-game journal if the active filter is waiting for progress. **Find a place** keeps the journal description available while you search manually. |
| Players | Visible nearby players. Coordinates are checked when selected and stay fixed even if the player moves. |

The starter guide covers Windurst 1-1 and 1-2, plus the hand-in locations for Teacher's Pet, Mihgo's Amigo,
The Old Lady and Elder Memories. Gizmos are selectable individually. You choose which ones to visit.
The journal does not reliably report the current substep or which gizmo is broken.

### Updating guide data

The [starter catalogue](../crates/vana-client/data/navigator.json) is the fallback. An optional full replacement
named `navigator.json` in Vana's private data directory (beside `touch-pad.json`) is read when the Navigator mod
loads. Reload the mod after changing the file. This is a local developer option. There is no automatic download.
A malformed, oversized (over 2 MiB), unsupported or incomplete file with a missing place reference falls back
to the bundled catalogue.

- Version 1 uses `places` keyed by label, with the zone ID and `pos` in Vana's X, Y, Z order. Y increases down.
  Set `npc` to true for places that should also appear under NPCs. Omit `pos` for a zone-only reference.
- Each `guides` key is `m:<mission log>:<entry index>` or `q:<quest area>:<entry number>`.
  The ordered rows pair a place label with a short action. Reuse a place for return trips.
- Optional `pages` values are paths under `https://www.bg-wiki.com/ffxi/` for the same keys.
  Optional `notes` values explain an entry that has no world pin, such as a cutscene or Mog House visit.
- Verify each log key against the installed journal and test the approach on the intended server.
  Landmarks and objectives can vary by server. Avoid marking a cutscene-only copy of an NPC.

Locations and step ordering were checked against LandSandBoat's
[zone records](https://github.com/LandSandBoat/server/tree/736fc75db6d59c202687c97681df0ff0a425aa80/data/zones),
[Windurst missions](https://github.com/LandSandBoat/server/tree/736fc75db6d59c202687c97681df0ff0a425aa80/scripts/missions/windurst)
and [quest scripts](https://github.com/LandSandBoat/server/tree/736fc75db6d59c202687c97681df0ff0a425aa80/scripts/quests).
No game files are included in the guide.

### Local reference packs

An optional offline importer adds references for more entries. It checks server records against the local
name tables, including both actor ID and name. A **Journal client** identifies the client, a **Related contact**
appears in the script, and a **Journal zone** is named in the journal text. These can be optional, past or future
locations. A **Guide stop** or **Guide option** comes from a named target in QuestHelper. Its records
include missions, quests, job unlocks and limit breaks. **Guide zone** refers to a named routing target.
**Related zone** indicates a script with interactions in the area. A **Campaign officer** issues
[Campaign Ops](https://ffxi.gamerescape.com/wiki/Campaign_Ops) for the nation in the title.
**Starting NPC**, **Wiki NPC** and **Wiki zone** identify cross-references from BG Wiki.
**Chapter opening** shows locations for the first child mission. A branch may have its own
section on a shared walkthrough page. A completion record or Mog House visit can show a note
instead of a destination. Tap that note for the original journal description.
When available, **BG Wiki ↗** opens the walkthrough in your browser, which requires internet access.
These are selectable leads. They do not imply automatic progress detection or a complete walkthrough.

For a private development build, set `FFXI_CONFIG` to a local configuration with the installed game,
`VANA_SERVER_SOURCE` to a [LandSandBoat](https://github.com/LandSandBoat/server) checkout, and
`VANA_GUIDE_OUTPUT` to a new file outside the repository. Optionally set `VANA_QUESTHELPER` to an
[Oxos QuestHelper](https://github.com/oxos-ffxi/Questhelper/tree/e1ac86a3471be18fd8e77fa7a55555613ff2402e)
checkout. Its walkthrough data credits [FFXIclopedia](https://ffxiclopedia.fandom.com/) under
[CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). The importer adapts selected location
and step references. Set `VANA_CHRONICLE` to a local [FFXI Chronicle](https://github.com/jintawk/ffxi-chronicle/tree/23727ceda3256177139fc333c84f5dffb7d01ae4)
checkout to match titles within each journal and add references to [BG Wiki](https://www.bg-wiki.com/).
The importer reads named links and page addresses, leaving walkthrough text and pictures with the contributors.
It never executes downloaded scripts. It requires Python 3 on the build host. An optional
`VANA_GUIDE_AUDIT` path writes a local report of matched and unmatched log entries for review.
Keep this report outside the repository.

Supplemental contacts and area references include [Unity Concord](https://forum.square-enix.com/ffxi/archive/index.php/t-44944.html?s=c241678801b8750d9bf4f77584beccd9),
[Records of Eminence](https://ffxi.gamerescape.com/wiki/Rolandienne), [Her Memories](https://ffxi.gamerescape.com/wiki/Her_Memories),
[The Cardians' Duty](https://ffxi.gamerescape.com/wiki/The_Cardians%27_Duty), [Sahagin Key](https://ffxi.gamerescape.com/wiki/Sahagin_Key_Quest),
[Provenance](https://ffxi.gamerescape.com/wiki/Provenance) and [Analyze](https://ffxi.gamerescape.com/wiki/Analyze%3A_Yorcia_Weald).

Run `cargo test -p vana-client --lib generate_local_guide -- --ignored --nocapture`.
Only a validated pack is written. Set `VANA_NAVIGATOR_PACK` to its absolute path when building a private APK.
Unset it for standard builds. Keep generated packs local. Data sources retain their own terms and credits.

## Scope and tests

The [zone graph](../crates/vana-client/assets/navigator/links.lua) contains the directed crossings from
[Vana's zone table](../crates/vana-client/data/zonelines.txt), excluding links back to the same zone.
The [travel data generator](../crates/vana-client/data/navigator_travel.py) uses the same LandSandBoat
zone files for mount flags and exit and arrival positions rounded to the nearest yalm. The client
uses these positions for estimates only. Walking directions use the installed zone geometry.
The shortest list of zone transitions is provisional beyond the loaded
zone. Server differences, unlock requirements, switches, ferries, lifts, teleportation and scripted transfers
can make a trip impossible. The graph cannot predict these. A missing local exit invalidates that first hop.

The [native planner](../crates/vana-navigation/src/lib.rs) runs weighted A* on a worker for the loaded zone.
For long trips it first proposes a path using ground samples and short collision sweeps. It then checks the
route with the client's walking simulation, including both sides of any detour it adds. If that fails, it
searches again with the full walking check at each step. It uses that full check from the start for short trips.
The worker straightens grid steps only after sweeping each shortcut against the terrain. It keeps samples
along the line for reconnecting, and retains the checked bends around obstacles.
The active route stays in memory for the current zone. Opening chat, using menus or dismissing a
different route preview leaves it intact. Zoning or starting a new destination replaces it. Restarting
the app or reloading the mod rebuilds the leg from the saved destination.

Navigator measures progress along the segments between samples. A small sidestep changes just the
connection from your feet to the route. The arrow follows that same line and looks ahead to the next
bend. The world draws a short stretch of the trail at a time even when the map shows the whole leg.

When a direct connection is blocked or more than six yalms away, the worker uses unweighted A*
to compare up to 64 nearby points on the remaining route, including the final step onto it. The
return can bend around terrain. At the join, Navigator checks whether a short diagonal farther
along the same route saves walking. Each segment has to pass the movement check. While a new
connection is pending, the display holds the last guidance for up to three quarters of a second.
If you stray again, the search still targets the original route. On failure the route stays in memory and Navigator retries the connection without pointing through
the obstacle. The Lua fallback uses floor samples and raycasts.
Searches have limits and can miss narrow passages, moving obstacles, steep surfaces and connections between
floors. Navigator stops showing the arrow when it cannot find a path. Walk to a different spot
to retry. A map tap uses the available floor near the player's height. Save a named pin while standing at
the destination to record an exact floor.

Other mods can set a verified objective with
`mods.call("navigator", "destination", {zone=zone_id, x=x, z=z, y=y, map=page, label=step_name})`.
Use Vana entity coordinates, with Y increasing down. Only zone, X and Z are required. The call returns whether
Navigator accepted the destination. It does not establish that the objective exists or that a path is available.
This call immediately changes the destination. The built-in journal browser previews a target before starting guidance.

The source lives in [assets/navigator](../crates/vana-client/assets/navigator). Package the folder as
`navigator/` with `mod.toml`, its top-level Lua files, PNGs and icon licence files. The Chocobo button
uses Vana's [mount icon](../crates/vana-client/assets/modern/svg/icons/mount.svg).
Keep `tests/` in the checkout. Clients without the shared drawer use the
standalone map button.
For regression checks set `VANA_MOD_TEST=navigator` and run
`cargo test -p vana-client --lib -- mod_tests navigator repo_mods_load repo_commands_declared repo_commands_unique`.
With a configured English installation, run
`cargo test -p vana-client --release --lib -- --ignored navigator --test-threads=1 --nocapture`
for region matching and offline crossings. These include two separate legs from Tahrongi Canyon
through East Sarutabaruta to Windurst Woods. The test replays the steps against walking collision
and checks the arrow, the first trail segment and the exit trigger without connecting to a server.
