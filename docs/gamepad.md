# Gamepad

## Android touch controller

This build includes the native `vana-touch-pad` crate. It starts with the US PS2 layout in the table below. Keep
**Gamepad** on. In Classic and Modern the controls work over the login form, character selection and game.
Use the D-pad or left stick for menus, Cross to confirm and Circle to cancel. Cross can submit the login form.
Tap an editable field or the keyboard button with a field focused to open Android's keyboard. Login has no dictation.

**LoTekkie's Tools** is on by default. To switch the whole set off or back on, use
**Config → Extras → Misc.** in Classic or **Settings → Game → Interface** in Modern.
Off removes the drawer even at login, stops the PS2 pad, Mini Map, Navigator and keyboard toolbar,
and restores the usual map restrictions. Vana's own Touch Controls can run if enabled in Mods.
Turning Tools on again restores your saved layout and individual switches. Navigator starts
off on a fresh installation.

Tap the grid tab to open **LoTekkie’s Tools**. Drag the tab to the left, right, top or bottom.
It snaps to the nearest edge and remembers its position without moving the controls. Tap it again to
tuck the drawer away. Two squares stay visible at the edge. Tap or drag there to reveal the full grid.
**Gamepad** works at login. **Navigator** becomes available in game and has
its own switch. Hiding the drawer leaves active guidance running. **About** lists the contributors
and explains which tools ship as native controls and which use Lua.

In either **Gamepad → Edit** or **Mini Map → Edit**, tap the up arrow on the right to collapse the
editor to its header. Drag the grip or title to move the header. You can still reposition the controls
or map in the space underneath. Tap the down arrow to reopen the editor and **Save** or **Cancel**.

Tap the **gear** next to **About** to change settings in either Classic or Modern.

- **All Maps** starts off. Choose **On** and **Save** to view installed area maps without the
  corresponding key items in the game map, Navigator and Mini Map. Reopen the game map if it was
  already open. This device-wide preference leaves your character's key items alone. Areas with
  no map data still have no map. Check your server's rules before enabling it.
- **Opacity** previews the drawer and tab as you drag. **Save** keeps both choices across launches.
  **Cancel** discards both changes.

### Mini Map

In the field, open **LoTekkie’s Tools → Mini Map → Enable**. The built-in Mini Map starts off and
works independently of the downloadable Minimap mod. If both are visible, you can switch either off.
It uses the same area maps as the game map and only shows characters visible to Vana's radar.

Choose **Edit** and drag the six-dot grip or **Mini Map** title to move the editor out of the way.
Drag the map itself to position it in game. The editor opens opposite the map each time.
You can switch between Round and Square, adjust size, opacity and zoom,
or filter NPCs, mobs, players, party and alliance members, and saved pins. **Save** keeps the layout
for your next session. **Cancel** discards the preview. The map passes touches through outside Edit.

North stays up. The blue arrow shows your position and heading. When Navigator is active, the cyan line
follows its checked route. Gold marks the destination or next exit and stays at the edge when offscreen.
Purple marks saved pins on the current map page. Ending guidance clears the route and keeps saved pins.

### Gamepad controls

- Drag the left stick to move and the right one to look around. L3 and R3 have separate buttons so you can press
  them with the sticks moving. Use the D-pad for selection. Cross confirms and Circle cancels.
- In **Edit → Layout**, tap the **Move** or **Camera** stick. Each starts **Fixed**. Choose **Floating**
  and **Save** to start that stick under your thumb in open gameplay space. Drag on the left half to
  move or the right half to look around. Lift your thumb to dismiss the stick. A short tap still
  selects a target. You can hold a stick and tap a menu with another finger, in either order.
  A drag that starts on a menu stays with it. A stick can cross the menu without selecting anything.
  Full-screen maps and the in-game keyboard pause floating sticks. The sticks stay hidden at login
  and character selection. The editor keeps showing both sticks at their saved positions.
- In **Edit**, choose **Classic** for the original round D-pad and bolder buttons or **Modern** for the
  lighter, separate keys. Preview either look before saving. Both use the same touch targets, assignments,
  and layout. This choice is independent of the game's UI theme.
- **Edit → Layout** opens a floating panel. Drag its title to reach controls underneath it. The editor
  shares the drawer's Neon colors in both Classic and Modern. Choose **All controls** to change size
  (60–160%) and opacity (20–100%) with sliders. Tap any control to adjust it alone. Whole-pad changes
  retain individual adjustments within those limits. Drag a control to move it. The four face buttons
  move as a group, as do the D-pad directions. Their individual sizes and opacity can still differ.
- Tap a control and choose **Disable**, then **Save**. It disappears at login, character selection and
  in game. Other buttons keep working even if they share its action. In **Edit**, disabled controls
  have a red outline and a light red tint. Tap one and choose **Enable** to bring it back with its
  previous position, size and assignment.
- **Buttons** lists all 16 actions. Tap a button on the pad, then choose an action. **Default** restores
  the selected button only. Labels assume the default controller map. Changes in **Settings → Controller**
  also apply to touch input.
- **Macros** offers **Toggle** (the default) and **Hold**. L2 opens Ctrl macros and R2 opens Alt macros
  with the default bindings. In Toggle, tap again to close. In Hold, release to close. The D-pad selects
  a macro and Cross runs it. In a menu the triggers still work as page modifiers.
- **Save** keeps your layout across logins and server changes. **Cancel** discards edits. **Reset → Restore
  defaults** previews the original layout, bindings and macro mode with all controls enabled and both sticks fixed.
- **Disable** in the drawer hides the whole pad. Vana resumes the original Touch Controls mod if enabled in Mods.
  Tap the grid tab and **Enable** to bring the native controls back.

Settings are stored in the app data directory in `touch-pad.json`, separately from the game files and login settings.

### Keyboard and dictation on Android

The round keyboard button starts between Select and Start. In **Edit**, drag it or resize it independently, then
tap **Save**. **Reset** puts it back between the original Select and Start positions.
Tap it in game to open Vana's existing keyboard over the
active field, or opens chat if no field is active. This shortcut works even with Software Keyboard off.
Tap the microphone marked **Speak**, speak once, then review or edit the draft. Only Enter sends it.
**Clear** empties the entire unsent chat line and keeps the keyboard open for another try. It leaves your
chat log and sent history alone. **Close** hides the keyboard and keeps your draft.

In chat, try the following English cues.

| Say | Result |
| --- | --- |
| “Forward slash wave”, “command wave” or “emote wave” | `/wave` |
| “Command”, then tap **Speak** again and say “wave” | `/` followed by `wave` |
| “Emote bow” | `/bow` |
| “Link shell hello” or “linkshell hello” | `/linkshell hello` |
| “Party hello” | `/party hello` |
| “Say hello” | `/say hello` |
| “Command party ready to go” | `/party ready to go` |
| “Auto translate hello” | The game's **Hello!** phrase, if available |
| “Auto translate” | Open the dictionary. Tap **Speak** again to supply a phrase. |

Start a new line with a channel name to address just that message. The next line keeps your usual chat mode.
You can also say the channel alone, then tap **Speak** again for the message. Within an existing message,
channel names are ordinary words. Party chat requires a party and linkshell chat requires an equipped linkshell.

The active game's command table and Auto-Translate dictionary supply the matches. If a phrase is missing,
Vana keeps the words and asks the usual completion list for suggestions. Saying “wave” alone types ordinary
text. Other fields always receive plain text.

At the beginning of a draft, Vana can recognise some misheard English cues. For example, “link shelt
ready?” can become `/linkshell ready?`. If Android offers several readings of an explicit emote,
Vana can use a single matching game emote when the first reading fails. Conflicting matches leave
the words in the draft. Review the channel and text before pressing Enter.

Android's speech service handles the recording and may process audio online. Vana checks the returned
words locally. Cancel recognition to keep your draft unchanged.


## Controller assignments

Controllers work through the game's pad path: the buttons set the pad bits the game's key functions test, and
the sticks fill its stick bytes. The button settings are retail's: at start the client reads what the retail Gamepad
Config tool (FFXiPadConfig.exe, which retail's Config > Gamepad starts) saved, `padsin000`, `padexsin000` and
`padmode000`, from the registry on Windows or from a Wine prefix's `system.reg` elsewhere (the prefix the game folder is
in, `WINEPREFIX`, `~/.wine`, or a Steam prefix with PlayOnline installed). With none saved, the default is that tool's
XInput layout:

| Button | Does |
|---|---|
| A / Cross | Confirm, the action menu |
| B / Circle | Cancel |
| X / Square | Main menu |
| Y / Triangle | Active window |
| D-pad | In a menu: the cursor. In the field and in a target prompt: up / down the party and alliance members, left / right the actors on screen (no actor that way: yourself) |
| Left stick / right stick | Move / camera (the camera's invert rows in Mouse/Cam. apply to the stick) |
| LB / L1 | Autorun; in a window with tabs (modern), the previous tab |
| RB / R1 | The software keyboard (with Config > Misc. 4 > Software Keyboard on); with the windows hidden, a screenshot; in a window with tabs (modern), the next tab |
| LT / L2, RT / R2 | In the field: open or close the Ctrl / Alt macro palette (the other trigger swaps; held, it opens by itself); in it the d-pad picks the macro and the set, A runs it, B closes. In a window: held, the d-pad pages lists; both held, left / right switch the item bag. In a Geo- spell's target prompt: held, the d-pad moves the spot it lands on |
| L3 | Rest, or lock on with a target; on the map, back to where you were when it opened |
| R3 | First / third person |
| Back / Select | Hide or show the windows |
| Start | Log out |

Typing on the pad: turn on Config > Misc. 4 > Software Keyboard, then RB brings up the game's software keyboard over
the text field (or opens the chat line with it). The d-pad moves its cursor, A types the key, B is Escape, LB
Backspace, RB a space, X switches to capitals and symbols, Y is Enter, LT / RT move the caret, Start is Tab and Back
closes it. Any key on a real keyboard closes it too. The modern UI draws it as one of its panels.

To change them in game, open Settings > Controller (in the modern interface): the Controller window is the tool's
XInput page. Pick a function and press the button for it (on a Movement, Camera or Menus direction, push a stick to give
that device the whole stick); Button Combination Settings are the buttons used while Button Combination is held. It also
has the tool's Enable Gamepad and background options, the stick dead zone, the XInput setup and Copy Assignment. What it
saves goes to config.json (`gamepad_padsin`, `gamepad_padexsin`) and wins over the registry; Use Retail Settings clears
them again. Its controller list picks the controller that plays (`padguid000`, saved as `gamepad_padguid`).

Many desktops do not count pad input as activity, so while the pad is in use the client keeps the screen awake
(Linux: the screen saver inhibit, or the desktop portal's; Windows: the display timer; macOS: IOKit power assertions).
Five minutes after the pad's last input it lets go, and the desktop's timeout applies again.

| Field | Default | Meaning |
|---|---|---|
| `gamepad` | `true` | Read a game controller (Settings > Client > Gamepad) |
| `gamepad_deadzone` | `0.33` | Stick travel ignored around the centre, measured round so turning the stick does not snap to its axes (Settings > Client > Stick Dead Zone) |
| `gamepad_background` | `false` | Read the pad while the window is in the background |
| `gamepad_rumble` | `true` | The pad rumbles with effects' quakes and the chat `<call>` |
| `gamepad_padsin` | empty (retail's registry value, else FFXiPadConfig's XInput default) | Button settings in `padsin000` format: 32 numbers, one per function, each an XInput button number (0 B, 1 X, 2 Y, 3 A, 4 / 5 / 6 / 7 d-pad right / left / up / down, 8 LB, 9 LT, 10 L3, 11 RB, 12 RT, 13 R3, 14 Start, 15 Back), an axis 32 + n (1 left X, 2 left Y, 4 right X, 5 right Y; negative inverts) or -1. The positions are listed in MODLOG.md, "Gamepad" |
| `gamepad_padexsin` | empty | `padexsin000`, the buttons used while the Button Combination button is held |
| `gamepad_padguid` | empty (retail's `padguid000`, else the first controller) | The controller that plays, by its DirectInput instance GUID |
| `gamepad_xinput` | unset (retail's `padmode000`, else on) | Read an XInput controller through XInput. On Windows this includes Steam Input's virtual pad (VID 28DE, PID 11FF), which retail reads through DirectInput |
| `gamepad_sliders`, `gamepad_hat` | unset (as `gamepad_xinput`) | A DirectInput controller's sliders and hat switch take axis codes 7 / 8 and 9 / 10 |
