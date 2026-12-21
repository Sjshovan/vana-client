local Guide = require("guide")
local panel = require("panel")
local pointer = require("pointer")
local state, guide, view, screen_key
local elapsed = 0

local function open(tab, page, pin, remove)
  panel.reset()
  state = tab and {tab=tab,page=page or 1,pin=pin,remove=remove}
  screen_key = nil
  hud.clear()
end

local function go(pin)
  storage.character.destination = pin
  guide, view = nil, nil
  open(nil)
end

local function save(pin)
  local s = storage.character
  s.pins = s.pins or {}
  for i, old in ipairs(s.pins) do
    if old.label == pin.label and old.zone == pin.zone and old.map == pin.map then
      s.pins[i] = pin
      return
    end
  end
  table.insert(s.pins,1,pin)
end

-- A guide can supply the next objective as plain data, without a server-specific quest database here.
local function coordinate(n)
  return type(n) == "number" and math.abs(n) <= 32768
end
mods.provide("destination", function(pin)
  if type(pin) ~= "table" or not coordinate(pin.zone) or pin.zone%1~=0 or pin.zone<=0
    or not res.zone(pin.zone) or not coordinate(pin.x) or not coordinate(pin.z)
    or (pin.y ~= nil and not coordinate(pin.y)) or (pin.map ~= nil and not coordinate(pin.map))
    or (pin.label ~= nil and (type(pin.label)~="string" or #pin.label>80)) then return false end
  go({zone=pin.zone,x=pin.x,y=pin.y,z=pin.z,map=pin.map,label=pin.label})
  return true
end)

commands.register("gps",function(cmd,...)
  local me = game.player()
  if not me then return end
  local what, name = (cmd or ""):lower(), table.concat({...}," ")
  if what == "" then
    if state then open(nil) else open("map") end
  elseif what == "clear" then go(nil)
  elseif what == "pins" or what == "zones" then open(what)
  elseif what == "zone" then
    for _, pin in ipairs(panel.zones()) do
      if pin.zone == tonumber(name) or pin.label:lower() == name:lower() then go(pin) return end
    end
    chat.add("GPS: No matching zone. Try //gps zones.")
  elseif what == "save" and name ~= "" and #name <= 64 then
    local p = me.pos
    save({zone=me.zone,x=p.x,y=p.y,z=p.z,map=(game.map() or {}).number,label=name})
    chat.add("GPS: Saved "..name..".")
    if state then open("pins") end
  elseif what == "go" then
    for _, pin in ipairs(storage.character.pins or {}) do
      if pin.label:lower() == name:lower() then go(pin) return end
    end
    chat.add("GPS: No matching pin. Try //gps pins.")
  else
    chat.add("//gps | zones | zone <name> | pins | save <name> | go <name> | clear")
  end
end)

local function reset()
  guide, view = nil, nil
  open(nil)
end
events.on("zone_change",reset)
input.on_touch(panel.touch)
events.on("frame",function(dt)
  local me = game.player()
  local info = game.info()
  if not me or not me.pos or not me.zone or info.event or info.menu_open or info.chat_open then
    if screen_key then reset() end
    return
  end
  panel.run_tap()
  local s = hud.screen()
  local u = math.min(s.width/800,s.height/400)
  if u <= 0 then return end
  local map = state and state.tab=="map" and game.map()
  local key = table.concat({s.width,s.height,s.ui_scale,me.zone,map and map.number or 0,map and map.kind or "-"},":")
  if key ~= screen_key then
    if screen_key and state then state.pin=nil end
    hud.clear()
    panel.show(me,s,u,state,open,go,save)
    screen_key = key
  end
  local pin = storage.character.destination
  if state or not pin then return end
  guide = guide or Guide.new(pin)
  elapsed = elapsed + dt
  if not view or guide.search or elapsed >= 0.12 or guide.zone ~= me.zone then
    view = guide:update(me)
    elapsed = 0
  end
  pointer.show(me,pin,view,panel.name,s,u)
end)
