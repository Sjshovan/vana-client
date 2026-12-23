-- Run from crates/vana-client/assets/navigator with Lua 5.4 (or the standalone
-- test runner). Exercise all pairs independently of a character or map files.
local links=require("links")
local routes=require("routes")
local Guide=require("guide")
local estimate=require("estimate")
local nodes,lines,edges={},{},{}
local count,total,connected,failed=0,0,0,0
local longer,alternate,isolated=0,0,0
for zone,row in pairs(links) do
  nodes[zone],lines[zone],edges[zone]=true,{},{}
  for i=1,#row,2 do
    nodes[row[i+1]],edges[zone][row[i+1]]=true,true
    table.insert(lines[zone],{name=row[i],centre={x=20,y=0,z=0},size={y=4},corners={}})
  end
end
for _ in pairs(nodes) do count=count+1 end
game=game or {}
game.floor=function() return 0 end
nav={step=function() return true,nil end}
for dest in pairs(nodes) do
  -- Independent reference: propagate shortest hop counts backwards from
  -- the destination. Every forward hop must decrease the count by one.
  local distance={[dest]=0}
  repeat
    local changed=false
    for from,row in pairs(edges) do
      for to in pairs(row) do
        if distance[to] and (not distance[from] or distance[from]>distance[to]+1) then
          distance[from],changed=distance[to]+1,true
        end
      end
    end
  until not changed
  for src in pairs(nodes) do
    if src~=dest then
      total=total+1
      game.zone_lines=function() return lines[src] or {} end
      local function check(path)
        assert(path and path[1]==src and path[#path]==dest and #path==distance[src]+1,src.." -> "..dest)
        for j=1,#path-1 do
          assert(edges[path[j]][path[j+1]] and distance[path[j+1]]==distance[path[j]]-1)
        end
      end
      local route=routes.zones(src,dest,game.zone_lines())
      if distance[src] then
        connected=connected+1
        check(route)
        -- Compare the same route at two speeds. Supplying a stand-in first
        -- endpoint tests data coverage without loading every zone's terrain.
        local leg={zones=route,distance=100,path={{x=0,z=0}}}
        local walk=estimate.remaining(leg,{travel="walk"},5,10)
        local ride=estimate.remaining(leg,{travel="chocobo"},5,10)
        assert(walk.scope=="trip",("Missing crossing data for %d -> %d"):format(src,dest))
        assert(walk.yalms>=100 and walk.yalms==ride.yalms and ride.seconds<=walk.seconds)
        -- What the old blanket blacklist did when it removed the entire
        -- first connection, including every door to the same zone.
        local old=routes.zones(src,dest,game.zone_lines(),{[route[2]]=true})
        if not old then isolated=isolated+1
        elseif #old>#route then longer=longer+1
        else alternate=alternate+1 end
        local guide=Guide.new({zone=dest})
        local view=guide:update({zone=src,pos={x=0,y=0,z=0}})
        check(view.zones)
        local attempts=0
        while guide.search do
          attempts=attempts+1
          assert(attempts<=#lines[src],"unbounded retries")
          view=guide:update({zone=src,pos={x=0,y=0,z=0}})
          check(view.zones)
        end
        assert(guide.retry and not view.point,"retain the itinerary and wait to retry")
        failed=failed+1
      else
        assert(not route)
      end
    end
  end
end
print(string.format("Previous failure policy: longer trip %d, lost route %d, equal alternative %d",longer,isolated,alternate))
print(string.format("Zones %d, ordered pairs %d, reachable %d, disconnected %d, simulated failed approaches %d",
  count,total,connected,total-connected,failed))
