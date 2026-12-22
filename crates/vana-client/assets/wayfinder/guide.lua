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

-- A fresh route after every crossing, including an unexpected one. Skip a blocked first hop
-- when the zone table offers another route. Never carry last zone's direction through a load.
function Guide:update(me)
  local p = me.pos
  if self.zone ~= me.zone or (self.retry and (os.clock() >= self.retry or walk.distance(p, self.start) > 4)) then
    self.blocked = {}
    self:plan(me)
  end
  local view = { zones=self.zones, status=self.status }
  if self.search then
    local done, path = self.search()
    if not done then return view end
    self.search = nil
    if not path then
      if self.zones[2] then
        self.blocked[self.zones[2]] = true
        self:plan(me)
        return { zones=self.zones, status=self.status }
      end
      self.status, self.retry = "No walkable path found", os.clock() + 8
      return { zones=self.zones, status=self.status }
    end
    self.path = path
  end
  if not self.path then return view end

  local path = self.path
  local finish = path[#path]
  if walk.distance(p, finish) < 1.1 and math.abs(p.y - finish.y) < 1.5 and walk.reaches(p, finish) then
    if self.zones[2] then
      view.status = "Cross the exit"
    elseif self.pin.map and (game.map() or {}).number ~= self.pin.map then
      view.status = "Different map page"
    else
      view.status = "Arrived"
    end
    return view
  end
  -- Rejoin only a nearby, reachable segment. Looking through a bend must not skip its wall.
  local closest, distance
  for i = self.index, math.min(#path, self.index + 12) do
    local d = walk.distance(p, path[i])
    if (not distance or d < distance) and math.abs(p.y - path[i].y) < 2 then closest, distance = i, d end
  end
  if closest and distance < 4 then
    self.index = closest
    for i = math.min(closest + 2, #path), closest, -1 do
      local node = path[i]
      local d = walk.distance(p, node)
      if d > 0.2 and d <= 6 and walk.reaches(p, node) then
        view.point, view.distance, view.status = node, d + node.remaining, nil
        -- Only the confirmed leg has geometry. Start the trail at the same reachable
        -- waypoint as the arrow and stop at the next bend sequence, never the next map.
        view.trail = {}
        for n=i,math.min(i+12,#path) do
          view.trail[#view.trail+1] = path[n]
          if node.remaining-path[n].remaining > 28 then break end
        end
        return view
      end
    end
  end
  self.blocked = {}
  self:plan(me)
  return { zones=self.zones, status=self.status }
end

return Guide
