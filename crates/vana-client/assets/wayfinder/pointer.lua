-- Anchor to the character in world space. Orthographic faces stay readable as the camera zooms.
local M = {}
local gold, ink = {255,213,113,255}, {12,21,30,235}

local function arrow(x, y, u, p, goal)
  local c = game.camera()
  local fx, fz = c.look.x - c.eye.x, c.look.z - c.eye.z
  local dx, dz = goal.x - p.x, goal.z - p.z
  local length = math.sqrt((fx*fx+fz*fz)*(dx*dx+dz*dz))
  if length < 0.00001 then return false end
  -- Camera::view uses a right-handed basis and negative Y up.
  local right = (dx*fz-dz*fx)/length
  local ahead = (dx*fx+dz*fz)/length
  local function vertex(f, r, h)
    return {(f*right+r*ahead)*u, ((-f*ahead+r*right)*0.72-h)*u}
  end
  local function face(i, a, b, d, colour, layer)
    hud.tri("arrow"..i, {x=x,y=y, x1=a[1],y1=a[2], x2=b[1],y2=b[2], x3=d[1],y3=d[2],
                         colour=colour, layer=layer})
  end
  local tip, l, r, ridge = vertex(26,0,0), vertex(-18,-18,0), vertex(-18,18,0), vertex(-7,0,5)
  local base = vertex(-7,0,-2)
  face(1, tip,l,ridge, {255,236,164,255}, 3)
  face(2, tip,ridge,r, {249,170,50,255}, 3)
  face(3, l,base,ridge, {161,92,22,255}, 2)
  face(4, r,ridge,base, {193,115,26,255}, 2)
  local shadow = vertex(30,0,-1)
  face(5, shadow,vertex(-22,-21,-1),base, ink, 1)
  face(6, shadow,base,vertex(-22,21,-1), ink, 1)
  return true
end

local function stops(ids, name)
  local rows, row = {}, ""
  for i = 2, #ids do
    local next_name = name(ids[i])
    if #row + #next_name > 41 then
      rows[#rows+1], row = row, ""
    end
    row = row == "" and next_name or row .. " > " .. next_name
  end
  rows[#rows+1] = row
  return table.concat(rows, "\n")
end

function M.show(me, pin, view, name, screen, u)
  local p = me.pos
  local at = draw.to_screen({x=p.x,y=p.y-2.7,z=p.z})
  local x, y = screen.width/2, screen.height*0.23
  if at and at.on_screen then
    x = math.max(150*u, math.min(screen.width-150*u, at.x))
    y = math.max(45*u, math.min(screen.height*0.65, at.y-28*u))
  end
  local next_zone = view.zones and view.zones[2]
  local label = next_zone and name(next_zone) or pin.label or name(pin.zone)
  if not view.point or not arrow(x, y, u, p, view.point) then
    for i=1,6 do hud.remove("arrow"..i) end
  end
  local line = view.distance and ("%d y"):format(math.ceil(view.distance)) or view.status
  hud.text("distance", {x=x,y=y+22*u,text=label.."  /  "..line,align="center",size=0.93,
                        colour=gold,bg=ink,pad=3,layer=4})
  if next_zone then
    hud.text("stops", {x=x,y=y+44*u,text=stops(view.zones,name),align="center",size=0.78,
                        colour={226,241,255,255},bg=ink,pad=2,layer=4})
  else
    hud.remove("stops")
  end
end

return M
