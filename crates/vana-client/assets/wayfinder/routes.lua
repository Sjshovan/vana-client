-- The first hop must exist in the loaded scene. Later hops are provisional until we zone.
local links = require("links")
local M = {}

local function tag(line)
  return line.name:sub(1, 4)
end

function M.zones(from, to, lines, blocked)
  local live = {}
  for _, line in ipairs(lines) do live[tag(line)] = true end
  local queue, head, prev = { from }, 1, { [from] = from }
  while head <= #queue do
    local here = queue[head]
    head = head + 1
    if here == to then
      local path = { here }
      while here ~= from do
        here = prev[here]
        table.insert(path, 1, here)
      end
      return path
    end
    local row = links[here] or {}
    for i = 1, #row, 2 do
      local token, dest = row[i], row[i + 1]
      if not prev[dest] and (here ~= from or live[token] and not (blocked and blocked[dest])) then
        prev[dest] = here
        queue[#queue + 1] = dest
      end
    end
  end
end

-- Aim just inside a crossing, including either end of wide exits. The centre can be beyond a wall.
function M.exits(from, to, lines)
  local goals, row = {}, links[from] or {}
  for _, line in ipairs(lines) do
    for i = 1, #row, 2 do
      if row[i] == tag(line) and row[i + 1] == to then
        local c, s = line.centre, line.size
        local function add(x, z)
          goals[#goals + 1] = { x = x, z = z, y = c.y, tolerance = s.y / 2 }
        end
        add(c.x, c.z)
        for k, a in ipairs(line.corners) do
          local b = line.corners[k % 4 + 1]
          add(c.x * 0.1 + (a.x + b.x) * 0.45, c.z * 0.1 + (a.z + b.z) * 0.45)
        end
      end
    end
  end
  return goals
end

return M
