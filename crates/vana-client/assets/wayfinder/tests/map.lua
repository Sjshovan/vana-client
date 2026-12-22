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
local mx,my = box.x+box.w*266/512,box.y+box.h*266/512
assert(touch(4,"start",mx,my))
touch(4,"end",mx,my,true)
frame()
tap("save")
for _=1,10 do frame() end
local dest = assert(storage.character.destination)
assert(dest.x==13 and dest.z==2 and dest.map==1 and dest.zone==100)
assert(ui.distance.text:find("10 y") and ui.arrow1.x1>0)
heading=-1
frame()
assert(ui.arrow1.x1<0)
handlers.gps("clear")
frame()
assert(not ui.arrow1 and not storage.character.destination)
-- The pin survives closing the mod and can be reselected from another zone.
me.zone=231
load(TEST.source("init.lua"), "@init.lua")()
frame()
tap("gps")
tap("pins")
tap("row1")
assert(storage.character.destination.zone==100)
assert(not ui.arrow1, "no live exit")
assert(not rpc.destination({zone=100, x=1}), "missing z")
assert(rpc.destination({zone=100, x=1, z=2, label="Next NPC"}))
assert(storage.character.destination.label=="Next NPC")
map.kind, map.owned, me.zone = "not_owned", false, 100
handlers.zone_change()
frame()
tap("gps")
assert(not ui.map and not clicks.map)
