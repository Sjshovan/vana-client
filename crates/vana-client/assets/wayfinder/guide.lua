local routes = require("routes")
local walk = require("walk")
local Guide = {}
Guide.__index = Guide

function Guide.new(pin)
  return setmetatable({pin=pin}, Guide)
end

function Guide:plan(me)
  local here, pin = me.pos, self.pin
  if nav and nav.cancel then nav.cancel() end
  self.zone, self.start = me.zone, {x=here.x,y=here.y,z=here.z}
  self.path, self.search, self.retry, self.index = nil, nil, nil, 1
  self.join, self.repair = nil, nil
  local lines = game.zone_lines()
  self.zones = routes.zones(me.zone, pin.zone, lines, self.blocked)
  if not game.floor(here.x, here.z, here.y) then
    self.status = "Waiting for ground"
    self.retry = os.clock() + 0.5
    return
  end
  if not self.zones then
    self.status = next(self.blocked) and "No walkable exit found" or "No known exit"
    self.retry = os.clock() + 8
    return
  end
  local goals = {pin}
  if self.zones[2] then
    goals = routes.exits(me.zone, self.zones[2], lines)
  elseif not pin.x then
    self.status = "Arrived"
    return
  end
  self.status = "Finding path"
  self.search = walk.search(self.start, goals)
end

-- Find the next reachable part of this leg. Only the short connector starts at the player.
-- Keep progression monotone around bends. Never let a nearest point on another floor win.
local function reconnect(self,p)
  local path,first=self.path,self.index
  local closest,best=nil,math.huge
  for i=first,math.min(#path,first+12) do
    local q=path[i]
    if math.abs(p.y-q.y)<2 then
      local d=walk.distance(p,q)
      if d<best then closest,best=i,d end
    end
  end
  if not closest then return end
  if best<=6 then
    local last=math.min(closest+3,#path)
    for _,turn in ipairs(self.turns) do
      local at=path[turn.index]
      local outgoing=path[turn.index+1]
      local ahead=turn.index>closest or (turn.index==closest and outgoing
        and (p.x-at.x)*(outgoing.x-at.x)+(p.z-at.z)*(outgoing.z-at.z)<=0)
      if ahead and walk.distance(p,at)>1.4 then
        last=math.min(last,turn.index)
        break
      end
    end
    local function reachable(i)
      local node=path[i]
      local d=walk.distance(p,node)
      return d>0.1 and d<=6 and walk.reaches(p,node)
    end
    -- Keep the join point until we approach or pass it. A fresh nearest-node decision
    -- on every sample otherwise makes the first segment flap either side of a corner.
    local i=self.join
    if i and i<=last and i>closest and walk.distance(p,path[i])>1.4 and reachable(i) then
      self.index=closest
      return i
    end
    for n=last,math.max(first,closest-1),-1 do
      if reachable(n) then
        self.index=math.min(closest,n)
        self.join=n
        return n
      end
    end
  end
  if best<=24 then return nil,math.min(#path,closest+2) end
end

-- Average headings by distance along the next few yalms, stopping at the
-- first junction. Never aim through a wall even if the average cuts a corner.
local function bearing(p,trail,first,turn)
  local a,budget=p,7
  for i,q in ipairs(trail) do
    local d=walk.distance(a,q)
    if d>=budget and d>0 then
      local f=budget/d
      a={x=a.x+f*(q.x-a.x),y=a.y+f*(q.y-a.y),z=a.z+f*(q.z-a.z)}
      break
    end
    budget=budget-d
    a=q
    if turn and first+i-1>=turn.index then break end
  end
  local len=walk.distance(p,a)
  if len<0.2 then return trail[1] end
  local f=math.min(1,5.5/len)
  local goal={x=p.x+f*(a.x-p.x),z=p.z+f*(a.z-p.z),y=p.y+f*(a.y-p.y)}
  goal.y=game.floor(goal.x,goal.z,goal.y) or goal.y
  if walk.reaches(p,goal) then return goal end
  return trail[1]
end

local function splice(path,bridge,index)
  local anchor,tail=path[index],bridge[#bridge]
  if not tail or walk.distance(anchor,tail)>0.15 or math.abs(anchor.y-tail.y)>0.5 then return end
  local joined={}
  for i=1,#bridge-1 do
    local n=bridge[i]
    joined[i]={x=n.x,y=n.y,z=n.z,remaining=n.remaining+anchor.remaining}
  end
  for i=index,#path do joined[#joined+1]=path[i] end
  return joined
end

-- Replan across zones, but give a short local repair a chance before abandoning a verified leg.
function Guide:update(me)
  local p=me.pos
  if self.zone~=me.zone or (self.retry and (os.clock()>=self.retry or walk.distance(p,self.start)>4)) then
    self.blocked={}
    self:plan(me)
  end
  local view={zones=self.zones,status=self.status}
  local repaired=false
  if self.search then
    local done,path=self.search()
    if not done then return view end
    self.search=nil
    if self.repair then
      path=path and splice(self.path,path,self.repair)
      self.repair=nil
      repaired=true
      if not path then
        self:plan(me)
        return {zones=self.zones,status=self.status}
      end
      self.index,self.join=1,nil
    end
    if not path or #path==0 then
      if self.zones[2] then
        self.blocked[self.zones[2]]=true
        self:plan(me)
        return {zones=self.zones,status=self.status}
      end
      self.status,self.retry="No walkable path found",os.clock()+8
      return {zones=self.zones,status=self.status}
    end
    self.path=path
    self.turns=routes.turns(path)
    self.status=nil
  end
  if not self.path then return view end

  local path=self.path
  local finish=path[#path]
  if walk.distance(p,finish)<1.1 and math.abs(p.y-finish.y)<1.5 and walk.reaches(p,finish) then
    if self.zones[2] then
      view.status="Cross the exit"
    elseif self.pin.map and (game.map() or {}).number~=self.pin.map then
      view.status="Different map page"
    else
      view.status="Arrived"
    end
    return view
  end

  local first,anchor=reconnect(self,p)
  if first then
    local node=path[first]
    view.distance,view.status=walk.distance(p,node)+node.remaining,nil
    view.path,view.first,view.turns=path,first,self.turns
    for _,turn in ipairs(self.turns) do
      if turn.remaining<=node.remaining then view.next_turn=turn break end
    end
    -- Bound only the world geometry. The map and itinerary can use the whole remaining path.
    view.trail={}
    for i=first,math.min(first+15,#path) do
      view.trail[#view.trail+1]=path[i]
      if node.remaining-path[i].remaining>=28 then break end
    end
    view.point=bearing(p,view.trail,first,view.next_turn)
    return view
  end
  if anchor and not repaired then
    self.repair=anchor
    self.search=walk.search({x=p.x,y=p.y,z=p.z},{path[anchor]})
    self.status="Rejoining route"
    return {zones=self.zones,status=self.status}
  end
  self:plan(me)
  return {zones=self.zones,status=self.status}
end

return Guide
