-- Optional transfers between walking legs. The player buys tickets, boards and
-- teleports. Only actual zone changes advance the route. No timers or automation.
-- Departure reference: LandSandBoat/server 736fc75d, scripts/zones/* (departures
-- gates, dock timekeepers, Kazham berth), scripts/globals/transport.lua and
-- data/enums/key_item.yaml. Servers can change service, fares and schedules.
local links=require("links")
local M={}
local ports={}
local function service(from,to,x,y,z,pass)
  ports[from]=ports[from] or {}
  table.insert(ports[from],{to=to,x=x,y=y,z=z,pass=pass,
    label=(pass==8 or pass==9) and "Airship" or "Ferry"})
end
service(232,246,-19,-8,27,8)
service(236,246,-62,1,-8,8)
service(240,246,218,-5,114,8)
service(250,246,-4,-3,14,9)
service(246,232,-76,8,54,8)
service(246,236,-61,7,-54,8)
service(246,240,3,7,-54,8)
service(246,250,-12,8,54,9)
service(248,249,17.98,-2.39,-58.8)
service(249,248,7.06,-2.36,2.49)
service(249,50,7.06,-2.36,2.49,781)
service(50,249,-12.08,2,-143.37)
service(50,53,12.08,2,143.39)
service(53,50,10.05,2,-103.45)
local passes={[8]="Airship Pass required",[9]="Kazham pass required",[781]="Boarding Permit required"}
local aboard={[46]=true,[47]=true,[58]=true,[59]=true,[220]=true,[221]=true,[223]=true,
  [224]=true,[225]=true,[226]=true,[227]=true,[228]=true}

-- Collect the itinerary once. Transfer edges are identified by their departure
-- index, so the preview never draws a walk through water or between crystals.
local function itinerary(last)
  local path={rides={}}
  local count=last.depth+1
  while last do
    path[count]=last.zone
    if last.ride then
      path.rides[count-1]=last.ride
      path.landing=path.landing or last.zone
    end
    last,count=last.prev,count-1
  end
  return path
end

local function search(from,to,lines,blocked,connections,keys)
  local live={}
  for _,line in ipairs(lines) do live[line.name:sub(1,4)]=true end
  local queue,head,seen={{zone=from,depth=0}},1,{[from]=true}
  while head<=#queue do
    local node=queue[head]
    head=head+1
    if node.zone==to then return itinerary(node) end
    local function push(zone,ride)
      if seen[zone] or node.zone==from and blocked[zone] then return end
      seen[zone]=true
      queue[#queue+1]={zone=zone,ride=ride,prev=node,depth=node.depth+1}
    end
    for _,ride in ipairs(connections[node.zone] or {}) do
      if not ride.pass or not keys or keys[ride.pass] then push(ride.to,ride) end
    end
    local row=links[node.zone] or {}
    for i=1,#row,2 do
      if node.zone~=from or live[row[i]] then push(row[i+1]) end
    end
  end
end

-- One nearest registered departure per zone. Any registered destination can
-- be reached directly, so there is never a reason to chain two teleports.
local function crystals(me,goal,points)
  local zones,nearest,exit={}, {}, {}
  local function distance(a,b)
    return (a.x-b.x)^2+(a.z-b.z)^2
  end
  for _,p in ipairs(points) do
    local z=p.zone
    if not nearest[z] then zones[#zones+1]=z end
    if not nearest[z] or z==me.zone and distance(p,me.pos)<distance(nearest[z],me.pos) then nearest[z]=p end
    if not exit[z] or z==goal.zone and goal.x and distance(p,goal)<distance(exit[z],goal) then exit[z]=p end
  end
  if #zones<2 then return end
  local expanded=false
  -- Expand the network only once, when the first reachable departure is known.
  return setmetatable({},{__index=function(_,z)
    local p=nearest[z]
    if not p or expanded then return end
    expanded=true
    local out={}
    for _,other in ipairs(zones) do
      if other~=z then
        out[#out+1]={to=other,x=p.x,y=p.y,z=p.z,label="Home Point",arrival=exit[other]}
      end
    end
    return out
  end})
end

function M.plan(me,pin,lines,blocked)
  if aboard[me.zone] then return nil,"In transit" end
  local network,keys=ports,{}
  if pin.travel=="crystal" then
    local points=nav and nav.home_points and nav.home_points()
    if not points then return nil,"Checking Home Points" end
    network=crystals(me,pin,points)
    if not network then return nil,"No registered pair" end
  else
    for _,id in ipairs(game.key_items()) do keys[id]=true end
  end
  local path=search(me.zone,pin.zone,lines,blocked,network,keys)
  if path and path.landing then return path end
  if pin.travel=="ship" then
    local possible=search(me.zone,pin.zone,lines,blocked,ports)
    if possible then
      for i=1,#possible-1 do
        local leg=possible.rides[i]
        if leg and leg.pass and not keys[leg.pass] then return nil,passes[leg.pass] end
      end
    end
  end
  if path then return nil,"Walking is more direct" end
  return nil,"No known connection"
end

return M
