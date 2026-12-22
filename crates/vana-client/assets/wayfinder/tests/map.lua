nav = nil -- also exercise the standalone Lua fallback without a live native world.
local me = { zone=100, pos={x=3,y=0,z=2} }
local map = {kind="map", owned=true, zone=100, number=1, origin={x=-240,y=-270},px_per_unit=2}
local ui, clicks, handlers, rpc = {}, {}, {}, {}
local heading = 1
game.player = function() return me end
game.info = function() return {} end
game.zone_lines = function() return {} end
game.floor = function() return 0 end
game.raycast = function() end
game.camera = function() return {eye={x=0,z=-heading},look={x=0,z=0}} end
game.map = function() return map end
game.map_pos = function(x,z) return x*2+240,270-z*2 end
res.zone = function(id) if id == 100 then return "West Ronfaure" end end
events.on = function(name, fn) handlers[name]=fn end
commands.register = function(name, fn) handlers[name]=fn end
mods.provide = function(name, fn) rpc[name]=fn end
draw.to_screen = function(p) assert(p.y<0) return {x=400,y=150,on_screen=true} end
hud.screen = function() return {width=800,height=400,ui_scale=1} end
hud.text = function(id,spec) ui[id]=spec end
hud.map, hud.tri, hud.rect = hud.text, hud.text, hud.text
hud.remove = function(id) ui[id], clicks[id] = nil,nil end
hud.clear = function() ui,clicks = {},{} end
hud.on = function(id,fn) clicks[id]=fn end
hud.bounds = function(id) return ui[id] end
input = { on_touch = function(fn) handlers.touch=fn end }
chat.add = function() end
storage = {character={},account={}}
local shapes={}
draw.clear=function() shapes={} end
draw.tri=function(id,s) shapes[id]=s end
local function frame() handlers.frame(0.2) end
local function tap(id, x, y)
  assert(clicks[id], id)(id, {kind="click", button="left",x=x,y=y})
  frame()
end
load(TEST.source("init.lua"), "@init.lua")()
frame()
local function touch(id,kind,x,y,blocked)
  return handlers.touch({id=id,kind=kind,x=x,y=y,blocked=blocked})
end
local gps = assert(ui.gps)
assert(not ui.gpsLabel and ui.fold1,"use the folded map icon")
local x,y = gps.x+10,gps.y+10
assert(not touch(1,"start",x,y,true))
assert(not touch(1,"start",10,200))
assert(touch(2,"start",x,y))
touch(2,"cancel",x,y,true)
frame()
assert(not ui.map)
assert(touch(3,"start",x,y))
touch(3,"end",x,y,true)
frame()
local box = assert(ui.map)
assert(box.h>=355 and box.y>=0 and box.y+box.h<=400, "use full map height")
local mx,my = box.x+box.w*266/512,box.y+box.h*266/512
assert(touch(4,"start",mx,my))
touch(4,"end",mx,my,true)
frame()
tap("directions")
for _=1,10 do frame() end
assert(ui.route1 and ui.start and not next(shapes) and not storage.character.destination)
tap("steps")
assert(ui.step1 and ui.step1.text:find("Arrive"))
tap("modeTrail")
tap("start")
for _=1,10 do frame() end
assert(shapes.trail1 and not shapes.arrow1 and storage.character.guidance=="trail")
tap("gps")
tap("directions")
tap("modeBoth")
tap("start")
frame()
local dest = assert(storage.character.destination)
assert(dest.x==13 and dest.z==2 and dest.map==1 and dest.zone==100)
local function points_east()
  local lo,hi=math.huge,-math.huge
  for id,t in pairs(shapes) do
    if id:match("^arrow") then
      for _,p in ipairs({t.a,t.b,t.c}) do lo,hi=math.min(lo,p.x),math.max(hi,p.x) end
    end
  end
  return hi>me.pos.x and hi-me.pos.x>me.pos.x-lo
end
assert(ui.distance.text:find("10 y") and points_east())
heading=-1
frame()
assert(points_east(),"world arrow stays fixed when the camera turns")
tap("gps")
tap("selected")
assert(ui.move and ui.rename and ui.remove)
-- Moving has a distinct confirmation. Back keeps the original pin.
tap("move")
tap("map",mx+10,my)
tap("cancel")
assert(storage.character.destination.x==13)
tap("selected")
tap("move")
tap("map",mx+10,my)
tap("directions")
for _=1,10 do frame() end
tap("start")
assert(storage.character.destination.x>13 and #storage.character.pins==1)
dest=storage.character.destination
me.pos.x=dest.x-2
frame()
assert(ui.arrival and ui.delete and ui.keep)
me.pos.x=dest.x-9
frame()
assert(not ui.arrival and storage.character.destination)
me.pos.x=dest.x-2
frame()
tap("keep")
frame()
assert(not ui.arrival and storage.character.destination)
me.pos.x=3
frame()
me.pos.x=dest.x
frame()
tap("delete")
assert(not storage.character.destination and #storage.character.pins==0 and not next(shapes))
-- Confirmed edits from the Android picker affect the active pin only.
me.pos.x=3
local result
nav={picker=function(z,n,label) assert(label) return true end,
     choice=function() if result then result=false return 0,"Camp" end end}
tap("gps")
tap("map",mx,my)
tap("directions")
for _=1,10 do frame() end
tap("start")
tap("gps")
tap("selected")
tap("rename")
result=true
frame()
assert(storage.character.destination.label=="Camp")
tap("selected")
tap("remove")
tap("confirm")
assert(not storage.character.destination and #storage.character.pins==0)
nav=nil
handlers.gps("save","Home")
handlers.gps("clear")
frame()
assert(not next(shapes) and not storage.character.destination)
me.zone=231
load(TEST.source("init.lua"), "@init.lua")()
frame()
handlers.gps("go","Home")
frame()
assert(storage.character.destination.zone==100 and not next(shapes))
handlers.gps("pins")
frame()
tap("del1")
tap("del1")
assert(not storage.character.destination and #storage.character.pins==0, "deleting an active saved pin stops guidance")
assert(not rpc.destination({zone=100, x=1}), "missing z")
assert(rpc.destination({zone=100, x=1, z=2, label="Next NPC"}))
assert(storage.character.destination.label=="Next NPC")
map.kind, map.owned, me.zone = "not_owned", false, 100
handlers.zone_change()
frame()
tap("gps")
assert(not ui.map and not clicks.map)
