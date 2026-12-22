-- Follow an unchanged leg. A side step near the edge of a direct sweep used to make
-- the ground ribbon double back to a sample behind the player, then turn 180 degrees.
local Guide=require("guide")
local walk=require("walk")
game.floor=function() return 0 end
game.zone_lines=function() return {} end
game.raycast=function() end
local function pt(x,z) return {x=x,y=0,z=z} end
local leg={}
for x=0,120,3 do
  local q=pt(x,0)
  q.remaining=120-x
  leg[#leg+1]=q
end
local calls,repairs=0,0
local me={zone=117,pos=pt(0,0)}
local g=Guide.new({zone=117,x=120,z=0})
nav={reaches=function(a,b) return walk.distance(a,b)<=6 and a.y==b.y end,
  step=function(start,goals)
    if goals[1].x==120 then calls=calls+1 return true,leg end
    repairs=repairs+1
    return true,nil
  end}
assert(g:update(me).path==leg)
me.pos=pt(4,5.9)
local view=g:update(me)
assert(view.trail and view.trail[1].x>=4,"a lateral step must never draw a U behind me")
assert(view.point.x>=4 and view.point.z<me.pos.z and calls==1)
-- Small continuous changes in position give a continuous bearing between node boundaries.
me.pos=pt(6,1.4)
local last
for i=0,160 do
  me.pos.x=6+i/10
  view=g:update(me)
  local angle=math.atan(view.point.z-me.pos.z,view.point.x-me.pos.x)
  assert(not last or math.abs(last-angle)<0.025, "bearing jumps when the next grid node changes")
  last=angle
  assert(view.trail[1].x>me.pos.x and view.path==leg)
end
assert(repairs==0 and calls==1)
-- Do not discard the main path for a distant departure, a failed search, or a large skip.
me.pos=pt(45.5,36)
local searching=g:update(me)
assert(searching.status=="Rejoining route" and g.path==leg and not searching.point)
assert(searching.leg==leg and searching.first,"keep the original route on the map during a search")
local failed=g:update(me)
assert(failed.leg==leg and not failed.point and g.path==leg and repairs==1 and calls==1)
me.pos=pt(100.6,0.1)
local ahead=g:update(me)
assert(ahead.path==leg and ahead.point.x>100.6 and calls==1)
-- Distinct levels must not be joined based on horizontal distance alone.
me.pos.y=-12
assert(not g:update(me).point and g.path==leg)

-- While returning across open ground, ease into the direction of the existing leg.
-- A perpendicular return must not snap 90 degrees when it hits the original line.
me.pos=pt(0,0)
local cross=Guide.new({zone=117,x=120,z=0})
local connections=0
nav.step=function(start,goals,repair)
  if not repair then return true,leg end
  connections=connections+1
  assert(#goals>1 and goals[1].x==12 and goals[1].z==0)
  local track={}
  for _,z in ipairs({10,7,4,0}) do
    local v=pt(12,z)
    v.remaining=z
    track[#track+1]=v
  end
  return true,track
end
cross:update(me)
me.pos=pt(12,10)
assert(cross:update(me).status=="Rejoining route")
last=nil
for i=0,50 do
  me.pos.z=10-i/5
  local v=cross:update(me)
  assert(v.point and v.trail and cross.path==leg)
  local angle=math.atan(v.point.z-me.pos.z,v.point.x-me.pos.x)
  assert(not last or math.abs(last-angle)<0.3, "snap at "..me.pos.z.." from "..tostring(last).." to "..angle)
  last=angle
end
assert(connections==1 and math.abs(last)<0.01)

-- Real fallback planner, with a tree line parallel to the route. A direct join at
-- x=12 would cross it. Approach the nearest opening and leave the original leg alone.
nav=nil
local starts=0
local search=walk.search
walk.search=function(start,goals,repair)
  if not repair then starts=starts+1 end
  return search(start,goals,repair)
end
local function wall(a,b)
  if (a.z-5)*(b.z-5)<0 then
    local x=a.x+(5-a.z)*(b.x-a.x)/(b.z-a.z)
    if x>4 and x<18 then return true end
  end
end
game.raycast=wall
game.floor=function(x,z) if x>=-10 and x<=45 and z>=-10 and z<=24 then return 0 end end
local walkaround=Guide.new({zone=117,x=40,z=0})
local function settle(x,z)
  me.pos=pt(x,z)
  for i=1,250 do
    local v=walkaround:update(me)
    if not walkaround.search then return v end
  end
  error("return search did not finish")
end
local original=settle(0,0).path
local detour=settle(12,10)
assert(detour.point and detour.point.x>12 and not wall(me.pos,detour.point),"face the nearer opening")
assert(detour.path[#detour.path]==original[#original] and walkaround.path==original)
local here=me.pos
for _,q in ipairs(detour.trail) do
  assert(not wall(here,q) and walk.reaches(here,q),"trail through tree line")
  here=q
end
local again=settle(15,17)
assert(again.point and walkaround.path==original and starts==1,"a second detour must still use the original leg")
local resumed=settle(24,0)
assert(resumed.path==original and resumed.point.x>24 and starts==1)
walk.search=search
