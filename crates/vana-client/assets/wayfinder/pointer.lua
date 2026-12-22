-- World coordinates, with negative Y up. Both the arrow and trail use Vana's depth test.
local M = {}
local gold, ink = {255,216,132,255}, {10,20,32,232}
local function face(id, a,b,c,colour)
  draw.tri(id,{a=a,b=b,c=c,colour=colour})
end

-- A shallow folded chevron, parallel to the terrain plane. No fixed screen compass axes.
local function arrow(p,goal)
  local dx,dz = goal.x-p.x, goal.z-p.z
  local length = math.sqrt(dx*dx+dz*dz)
  if length<0.01 then return end
  dx,dz=dx/length,dz/length
  local function v(f,r,h)
    return {x=p.x+dx*f-dz*r,y=p.y-2.65-h,z=p.z+dz*f+dx*r}
  end
  local tip,l,r,ridge = v(0.91,0,0),v(-0.6,-0.56,0),v(-0.6,0.56,0),v(-0.23,0,0.13)
  face("arrow1",tip,l,ridge,{255,236,161,255})
  face("arrow2",tip,ridge,r,{255,180,61,255})
  face("arrow3",tip,v(0.91,0,-0.09),l,{163,84,16,255})
  face("arrow4",tip,r,v(0.91,0,-0.09),{186,94,19,255})
  face("arrow5",l,v(-0.23,0,-0.09),ridge,{180,103,20,255})
  face("arrow6",r,ridge,v(-0.23,0,-0.09),{215,132,31,255})
end

local function trail(p,nodes)
  local n,a=0,{x=p.x,y=p.y-0.08,z=p.z}
  for _,b in ipairs(nodes) do
    local dx,dz=b.x-a.x,b.z-a.z
    local len=math.sqrt(dx*dx+dz*dz)
    if len>0.01 then
      local sx,sz=a.x,a.z
      local steps=math.ceil(len/0.85)
      local ox,oz=-dz*0.145/len,dx*0.145/len
      local function edge(q,sign)
        return {x=q.x+sign*ox,y=q.y,z=q.z+sign*oz}
      end
      for j=1,steps do
        local x,z=sx+dx*j/steps,sz+dz*j/steps
        local y=game.floor(x,z,a.y+0.08)
        if not y or math.abs(y-a.y)>1.25 then return end
        local nextp={x=x,y=y-0.08,z=z}
        local col={52,218,213,math.max(70,208-n*2)}
        face("trail"..(n+1),edge(a,-1),edge(a,1),edge(nextp,-1),col)
        face("trail"..(n+2),edge(a,1),edge(nextp,1),edge(nextp,-1),col)
        n,a=n+2,nextp
      end
    end
  end
end

local last
function M.clear()
  last=nil
  draw.clear()
  hud.remove("distance")
  hud.remove("stops")
end

function M.show(me,pin,view,name,screen,u)
  local p=me.pos
  if view~=last then
    draw.clear()
    last=view
    if draw.tri and view.trail then trail(p,view.trail) end
  end
  if view.point and draw.tri then arrow(p,view.point) end
  local at=draw.to_screen({x=p.x,y=p.y-2.65,z=p.z})
  local x,y=screen.width/2,screen.height*0.23
  if at and at.on_screen then
    x=math.max(160*u,math.min(screen.width-160*u,at.x))
    y=math.max(48*u,math.min(screen.height*0.65,at.y+22*u))
  end
  local next_zone=view.zones and view.zones[2]
  local label=next_zone and name(next_zone) or pin.label or name(pin.zone)
  local line=view.distance and ("%d y"):format(math.ceil(view.distance)) or view.status
  hud.text("distance",{x=x,y=y,text=label.."  /  "..line,align="center",size=0.93,
                        colour=gold,bg=ink,pad=3,layer=4,font="bold"})
  if next_zone and view.zones[3] then
    local stops={}
    for i=2,math.min(#view.zones,4) do stops[#stops+1]=name(view.zones[i]) end
    if #view.zones>4 then stops[#stops+1]="+"..(#view.zones-4) end
    hud.text("stops",{x=x,y=y+24*u,text=table.concat(stops,"  >  "),align="center",size=0.78,
                       colour={226,241,255,255},bg=ink,pad=2,layer=4,font="regular"})
  else hud.remove("stops") end
end
return M
