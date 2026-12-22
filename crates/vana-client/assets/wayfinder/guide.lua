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
  self.progress,self.repair,self.detour,self.retry_join=nil,nil,nil,nil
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

-- Project onto edges, not grid samples. The cursor is distance along a checked leg.
-- The short window keeps adjacent arms of a hairpin separate while walking normally.
local function sample(a,b,f)
  if f<=0.00001 then return a end
  if f>=0.99999 then return b end
  return {x=a.x+(b.x-a.x)*f,y=a.y+(b.y-a.y)*f,z=a.z+(b.z-a.z)*f,
          remaining=a.remaining+(b.remaining-a.remaining)*f}
end

local function projection(p,a,b,limit)
  local x,z=b.x-a.x,b.z-a.z
  local d=x*x+z*z
  local f=d>0 and ((p.x-a.x)*x+(p.z-a.z)*z)/d or 1
  if limit and a.remaining>limit and a.remaining>b.remaining then
    f=math.max(f,(a.remaining-limit)/(a.remaining-b.remaining))
  end
  return sample(a,b,math.max(0,math.min(1,f)))
end

local function nearest(track,p)
  local path=track.path
  local best,index,dist=nil,nil,math.huge
  local start=track.index
  for i=start,#path-1 do
    if best and dist<2.5 and path[start].remaining-path[i].remaining>10 then break end
    local q=projection(p,path[i],path[i+1],track.progress)
    local d=walk.distance(p,q)
    if d<dist and math.abs(q.y-p.y)<=2.5 then
      best,index,dist=q,i,d
    end
  end
  if index and index+1<#path and best==path[index+1] then index=index+1 end
  return best,index,dist
end

-- Choose a continuous point ahead along the leg for ordinary drift. At the edge of
-- reach, slide back to the perpendicular instead of going back to an earlier node.
local function entry(track,p,q,i,d)
  if not q or d>6 then return end
  local path=track.path
  local lead=math.min(4,(6-d)*1.6)
  local stop=q.remaining-lead
  for _,turn in ipairs(track.turns) do
    if turn.remaining<q.remaining-0.2 then
      stop=math.max(stop,turn.remaining)
      break
    end
  end
  local j=i+1
  while j<#path and path[j].remaining>stop do j=j+1 end
  local function check(t)
    local len=walk.distance(p,t)
    return len>0.04 and len<=6 and walk.reaches(p,t)
  end
  local a,b=path[j-1],path[j]
  local t=sample(a,b,(a.remaining-stop)/math.max(0.0001,a.remaining-b.remaining))
  -- Interpolated points must still lie on the right floor. If a proposed chord is
  -- blocked, keep the original bend rather than smoothing across the obstacle.
  if t~=a and t~=b then
    local y=game.floor(t.x,t.z,t.y)
    if y and math.abs(y-t.y)<1.25 then t.y=y else t=nil end
  end
  if t and t.remaining<=q.remaining and check(t) and (t==b or walk.reaches(t,b)) then
    return t,t==b and j or j-1
  end
  for k=j-1,i+1,-1 do
    if path[k].remaining<=q.remaining and check(path[k]) then return path[k],k end
  end
  if check(q) and (q==path[i+1] or walk.reaches(q,path[i+1])) then
    return q,q==path[i+1] and i+1 or i
  end
  if check(path[i+1]) then return path[i+1],i+1 end
end

-- Follow the same polyline as the ribbon. Limit lookahead at a real junction and
-- fall back to its first checked edge if averaging would cut through terrain.
local function bearing(p,trail,turn,offset)
  local a,budget=p,math.min(7,9-offset/2)
  for _,q in ipairs(trail) do
    local d=walk.distance(a,q)
    if d>=budget and d>0 then
      local f=budget/d
      a={x=a.x+f*(q.x-a.x),y=a.y+f*(q.y-a.y),z=a.z+f*(q.z-a.z)}
      break
    end
    budget=budget-d
    a=q
    if turn and q.remaining<=turn.remaining then break end
  end
  local len=walk.distance(p,a)
  local first=trail[1]
  if len<0.2 or (first.x-p.x)*(a.x-p.x)+(first.z-p.z)*(a.z-p.z)<=0 then return first end
  local f=math.min(1,5.5/len)
  local goal={x=p.x+f*(a.x-p.x),z=p.z+f*(a.z-p.z),y=p.y+f*(a.y-p.y)}
  goal.y=game.floor(goal.x,goal.z,goal.y) or goal.y
  if walk.reaches(p,goal) then return goal end
  return first
end

local function follow(track,p,zones,q,i,d)
  local node,k=entry(track,p,q,i,d)
  if not node then return end
  -- Only actual progress can retire a segment, never a lookahead or a repair target.
  track.progress,track.index=q.remaining,i
  local path=track.path
  local view={zones=zones,path=path,first=k,turns=track.turns,entry=node,
              distance=walk.distance(p,node)+node.remaining,trail={node}}
  for _,turn in ipairs(track.turns) do
    if turn.remaining<=node.remaining then view.next_turn=turn break end
  end
  for j=k+1,math.min(k+15,#path) do
    view.trail[#view.trail+1]=path[j]
    if node.remaining-path[j].remaining>=28 then break end
  end
  view.point=bearing(p,view.trail,view.next_turn,d)
  view.heading={x=view.point.x-p.x,z=view.point.z-p.z}
  return view
end

-- Only collect targets when the player actually leaves the route. Give the worker
-- several landing points so a tree in front of the closest one need not force a U-turn.
local function targets(self,p)
  local path,choices=self.path,{}
  local function add(q,i)
    if not self.progress or q.remaining<=self.progress+0.001 then
      choices[#choices+1]={at=q,index=i,d=walk.distance(p,q)}
    end
  end
  for i=self.index,#path-1 do
    local a,b=path[i],path[i+1]
    add(a,i)
    local q=projection(p,a,b,self.progress)
    if q~=a and q~=b then add(q,i) end
  end
  add(path[#path],#path)
  table.sort(choices,function(a,b)
    if a.d==b.d then return a.index<b.index end
    return a.d<b.d
  end)
  local goals={}
  for i=1,math.min(#choices,64) do
    local q=choices[i].at
    goals[i]={x=q.x,y=q.y,z=q.z,tolerance=0.35}
  end
  return goals,choices
end

-- A connector is a temporary view of the route. Never splice into the main leg,
-- even when a second deviation happens before the first repair is complete.
local function connect(self,bridge,choices)
  local last=bridge and bridge[#bridge]
  if not last then return end
  for i=1,math.min(#choices,64) do
    local target=choices[i]
    local anchor=target.at
    if walk.distance(anchor,last)<0.15 and math.abs(anchor.y-last.y)<0.5 then
      local joined={}
      for j=1,#bridge-1 do
        local n=bridge[j]
        joined[j]={x=n.x,y=n.y,z=n.z,remaining=n.remaining+anchor.remaining}
      end
      joined[#joined+1]=anchor
      for j=target.index+1,#self.path do joined[#joined+1]=self.path[j] end
      return {path=joined,index=1,turns=routes.turns(joined)}
    end
  end
end

local function rejoin(self,p)
  if self.repair then
    local done,bridge=self.search()
    if not done then return end
    self.detour=connect(self,bridge,self.repair)
    self.search,self.repair=nil,nil
    if not self.detour then
      self.retry_join=os.clock()+2
      return
    end
    self.retry_join=nil
  end
  if self.detour then
    local q,i,d=nearest(self.detour,p)
    if d<=3 then
      local view=follow(self.detour,p,self.zones,q,i,d)
      if view then return view end
    end
    self.detour=nil
  end
  if self.retry_join and os.clock()<self.retry_join and walk.distance(p,self.departure)<1.5 then return end
  local goals,choices=targets(self,p)
  self.departure={x=p.x,y=p.y,z=p.z}
  self.repair,self.retry_join=choices,nil
  self.search=walk.search(self.departure,goals,true)
end

function Guide:update(me)
  local p=me.pos
  if self.zone~=me.zone or (self.retry and (os.clock()>=self.retry or walk.distance(p,self.start)>4)) then
    self.blocked={}
    self:plan(me)
  end
  local view={zones=self.zones,status=self.status}
  if self.search and not self.repair then
    local done,path=self.search()
    if not done then return view end
    self.search=nil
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
  local finish=self.path[#self.path]
  if walk.distance(p,finish)<1.1 and math.abs(p.y-finish.y)<1.5 and walk.reaches(p,finish) then
    if self.zones[2] then view.status="Cross the exit"
    elseif self.pin.map and (game.map() or {}).number~=self.pin.map then view.status="Different map page"
    else view.status="Arrived" end
    return view
  end
  local q,i,d=nearest(self,p)
  if d<=6 then
    local direct=follow(self,p,self.zones,q,i,d)
    if direct then
      if self.repair and nav and nav.cancel then nav.cancel() end
      self.repair,self.search,self.detour,self.retry_join=nil,nil,nil,nil
      return direct
    end
  end
  -- Keep the known route visible on the map while there is no checked connection to it.
  return rejoin(self,p) or {zones=self.zones,leg=self.path,first=self.index,
      status=self.retry_join and "No safe return found" or "Rejoining route"}
end

return Guide
