local links = require("links")
local M = {}
local ink, blue, pale = {11,21,33,243}, {34,67,87,255}, {222,242,252,255}
local gold = {255,211,109,255}
local zones

function M.name(id)
  return res.zone(id) or ("Zone "..id)
end

function M.zones()
  if zones then return zones end
  local ids = {}
  for id, list in pairs(links) do
    ids[id] = true
    for i=2,#list,2 do ids[list[i]]=true end
  end
  zones = {}
  for id in pairs(ids) do zones[#zones+1] = {zone=id, label=M.name(id)} end
  table.sort(zones, function(a,b) return a.label < b.label end)
  return zones
end

-- Android offers fingers to touch filters before converting them to game pointer events.
-- Use the actual drawn rectangles. Mouse clicks still go through hud.on.
local targets, held, pending = {}

function M.reset()
  targets, held, pending = {}, nil, nil
end

local function inside(id, e)
  local r = hud.bounds(id)
  return r and e.x >= r.x and e.x < r.x+r.w and e.y >= r.y and e.y < r.y+r.h
end

function M.touch(e)
  if e.kind == "start" then
    if e.blocked or #targets == 0 then return false end
    for i=#targets,1,-1 do
      local item = targets[i]
      if inside(item.id,e) then
        held = {id=e.id, item=item}
        return true
      end
    end
  elseif held and held.id == e.id then
    if e.kind == "end" and inside(held.item.id,e) then
      local item = held.item
      pending = function() item.action(e) end
    end
    if e.kind ~= "move" then held = nil end
    return true
  end
  return false
end

function M.run_tap()
  local action = pending
  pending = nil
  if action then action() end
end

local function click(id, action)
  targets[#targets+1] = {id=id, action=action}
  hud.on(id, function(_, e)
    if e.kind == "click" and e.button == "left" then action(e) end
  end)
end

function M.show(me, screen, u, state, open, go, save)
  M.reset()
  local cx, cy = screen.width*0.5, screen.height*0.5
  local function text(id, x, y, value, colour)
    hud.text(id, {x=x,y=y,text=value,align="center",size=0.88,colour=colour or pale,layer=9})
  end
  local function button(id, x, y, w, label, action, active)
    hud.rect(id,{x=x-w*u/2,y=y-17*u,w=w*u,h=34*u,round=6*u,colour=active and gold or blue,layer=8})
    text(id.."Label", x, y-9*u, label, active and ink or pale)
    click(id,action)
  end
  if not state then
    button("gps",cx+132*u,23*u,60,"GPS",function() open("map") end)
    return
  end

  local side = 256*u
  local x, y = cx-side/2, cy-side/2
  hud.rect("panel", {x=cx-176*u,y=cy-186*u,w=352*u,h=372*u,round=12*u,colour=ink,layer=5})
  click("panel", function() end)
  for index, tab in ipairs({"Map","Pins","Zones","Clear","Close"}) do
    local id = tab:lower()
    button(id=="map" and "mapTab" or id,cx+(index-3)*68*u,cy-161*u,64,tab,function()
      if id == "clear" then go(nil)
      elseif id == "close" then open(nil)
      else open(id) end
    end, state.tab==id)
  end

  local pins = storage.character.pins or {}
  if state.tab ~= "map" then
    local is_pins = state.tab == "pins"
    local list = is_pins and pins or M.zones()
    local pages = math.max(1,math.ceil(#list/6))
    local page = math.min(state.page,pages)
    if #list == 0 then text("hint",cx,cy-10*u,"Tap the map, then Save & go.") end
    for i=1,6 do
      local n = (page-1)*6+i
      local pin = list[n]
      if not pin then break end
      local row_y = y+(20+(i-1)*43)*u
      local label = pin.label or M.name(pin.zone)
      if is_pins then
        button("row"..i,cx-28*u,row_y,268,label,function() go(pin) end)
        button("del"..i,cx+137*u,row_y,50,state.remove==n and "Yes" or "Del",function()
          if state.remove == n then table.remove(pins,n) open("pins",page)
          else open("pins",page,nil,n) end
        end)
      else
        button("row"..i,cx,row_y,320,label,function() go(pin) end)
      end
    end
    local bottom = cy+161*u
    if page>1 then button("prev",cx-109*u,bottom,90,"Back",function() open(state.tab,page-1) end) end
    text("page",cx,bottom-9*u,page.." / "..pages)
    if page<pages then button("next",cx+109*u,bottom,90,"Next",function() open(state.tab,page+1) end) end
    return
  end

  local map = game.map()
  if not map or not map.owned or map.kind ~= "map" or map.zone ~= me.zone or map.px_per_unit <= 0 then
    text("hint",cx,cy-12*u,"No owned map for this area")
    return
  end
  local k, o = map.px_per_unit,map.origin
  hud.map("map",{x=x,y=y,w=side,h=side,centre={x=(o.x+256)/k,z=-(o.y+256)/k},span=512,me=true,alpha=1,layer=6})
  click("map", function(e)
    local now = game.map()
    if not now or not now.owned or now.zone ~= map.zone or now.number ~= map.number then return end
    local px, py = (e.x-x)*512/side, (e.y-y)*512/side
    if px<0 or px>=512 or py<0 or py>=512 then return end
    local wx,wz = (px+o.x)/k,-(py+o.y)/k
    local h = game.floor(wx,wz,me.pos.y)
    if not h then chat.add("GPS: Pick a point on the ground.") return end
    open("map",1,{zone=map.zone,x=wx,y=h,z=wz,map=map.number,
      label=("%s (%d, %d)"):format(M.name(map.zone), math.floor(wx),math.floor(wz))})
  end)
  local function marker(id, pin, colour)
    if not pin or pin.zone ~= me.zone or (pin.map and pin.map ~= map.number) or not pin.x then return end
    local px,py = game.map_pos(pin.x,pin.z)
    if not px or px<0 or px>=512 or py<0 or py>=512 then return end
    hud.rect(id,{x=x+px*side/512-4*u,y=y+py*side/512-4*u,w=8*u,h=8*u,round=4*u,colour=colour,layer=7})
  end
  for i,pin in ipairs(pins) do marker("pin"..i,pin,pale) end
  marker("selected",state.pin or storage.character.destination,gold)
  if state.pin then
    button("go",cx-76*u,cy+161*u,142,"Go",function() go(state.pin) end)
    button("save",cx+76*u,cy+161*u,142,"Save & go",function() save(state.pin) go(state.pin) end,true)
  else
    text("hint",cx,cy+152*u,"Tap a destination on the map",gold)
  end
end
return M
