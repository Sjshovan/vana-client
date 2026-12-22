-- Exercise the same interface used by Directions and active guidance.
local Guide=require("guide")
local me={zone=240,pos={x=0,y=0,z=0}}
local pass,points,goal={8},nil,nil
game.key_items=function() return pass end
game.zone_lines=function() return {} end
game.floor=function(x,z,y) return y or 0 end
game.raycast=function() end
nav={home_points=function() return points end,step=function(start,goals)
  goal=goals[1]
  assert(goal.x and goal.z,"don't walk across the ocean")
  return true,{{x=start.x,y=start.y,z=start.z,remaining=20},
    {x=goal.x,y=goal.y,z=goal.z,remaining=0}}
end}
local function plan(mode,to)
  return Guide.new({zone=to,travel=mode}):update(me)
end
assert(plan("walk",246).status=="No known exit")
local ship=plan("ship",246)
assert(ship.zones and ship.zones.rides[1].label=="Airship" and ship.zones[2]==246)
assert(goal.x>210 and goal.z>110 and ship.zones.landing==246)
assert(plan("ship",236).zones[3]==236,"two flights via Jeuno")
pass={}
assert(plan("ship",246).status=="Airship Pass required")
assert(plan("crystal",246).status=="Checking Home Points")
points={{zone=240,x=42,y=0,z=12},{zone=246,x=10,y=0,z=12}}
local crystal=plan("crystal",245)
assert(goal.x==42 and crystal.zones[2]==246 and crystal.zones[3]==245)
assert(crystal.zones.rides[1].label=="Home Point")
points={}
assert(plan("crystal",246).status=="No registered pair")
me.zone=249
local ferry=plan("ship",248)
assert(ferry.zones[2]==248 and ferry.zones.rides[1].label=="Ferry")
assert(plan("ship",50).status=="Boarding Permit required")
pass={781}
assert(plan("ship",53).zones[3]==53)
-- Ship and crystal modes must never add a round trip after the final transfer.
me.zone=246
game.zone_lines=function()return {{name="z6u2",centre={x=9,y=0,z=1},size={y=5},corners={}}}end
local p={zone=245,travel="ship",landing=246}
local route=Guide.new(p):update(me)
assert(route.zones[2]==245 and not route.zones.rides and goal.x==9)
me.zone=225
assert(plan("ship",245).status=="In transit")
