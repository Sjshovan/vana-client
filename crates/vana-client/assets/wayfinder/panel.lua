local links = require("links")
local M = {}
local ink,blue,pale={9,20,36,250},{28,47,72,255},{230,242,248,255}
local gold,teal,muted={255,204,112,255},{130,234,252,255},{159,186,201,255}
local zones

function M.name(id)
  return res.zone(id) or ("Zone "..id)
end

function M.zones()
  if zones then return zones end
  local ids = {}
  for id, list in pairs(links) do
    ids[id] = true
    for i=2,#list,2 do ids[list[i]]=true end
  end
  zones = {}
  for id in pairs(ids) do zones[#zones+1] = {zone=id, label=M.name(id)} end
  table.sort(zones, function(a,b) return a.label < b.label end)
  return zones
end

-- Android offers fingers to touch filters before converting them to game pointer events.
-- Use the actual drawn rectangles. Mouse clicks still go through hud.on.
local targets, held, pending = {}

function M.reset()
  targets, held, pending = {}, nil, nil
end

local function inside(id, e)
  local r = hud.bounds(id)
  return r and e.x >= r.x and e.x < r.x+r.w and e.y >= r.y and e.y < r.y+r.h
end

function M.touch(e)
  if e.kind == "start" then
    if e.blocked or #targets == 0 then return false end
    for i=#targets,1,-1 do
      local item = targets[i]
      if inside(item.id,e) then
        if held then return true end
        held = {id=e.id, item=item,x=e.x,y=e.y}
        return true
      end
    end
  elseif held and held.id == e.id then
    local drag=held.item.drag
    if drag and e.x and e.y and (held.moved or (e.x-held.x)^2+(e.y-held.y)^2>=64) then
      held.moved=true
      if e.kind=="end" then pending=function() drag(e) end else drag(e) end
    elseif e.kind=="cancel" and drag then
      drag(e)
    elseif e.kind == "end" and inside(held.item.id,e) then
      local item = held.item
      pending = function() item.action(e) end
    end
    if e.kind ~= "move" then held = nil end
    return true
  end
  return false
end

function M.run_tap()
  local action = pending
  pending = nil
  if action then action() end
end

local function click(id, action, drag)
  targets[#targets+1] = {id=id, action=action, drag=drag}
  hud.on(id, function(_, e)
    if e.kind == "click" and e.button == "left" then action(e)
    elseif drag and e.kind=="drag" then drag({kind="move",x=e.x,y=e.y})
    elseif drag and e.kind=="drag_end" then drag({kind="end",x=e.x,y=e.y}) end
  end)
end


function M.ids()
  local ids,nearby={},{}
  for _,p in ipairs(M.zones()) do ids[#ids+1]=p.zone end
  local me=game.player()
  local row=links[me.zone] or {}
  local live={}
  for _,line in ipairs(game.zone_lines()) do live[line.name:sub(1,4)]=true end
  for i=1,#row,2 do
    if live[row[i]] then nearby[#nearby+1]=row[i+1] end
  end
  return ids,nearby
end

local function short(s,max)
  local cut=utf8.offset(s,max+1)
  return cut and s:sub(1,cut-1).."..." or s
end

-- Draw the pin and folded-map control with the same HUD primitives in Classic and Modern.
local function triangle(id,x,y,points,colour,layer)
  hud.tri(id,{x=x,y=y,x1=points[1],y1=points[2],x2=points[3],y2=points[4],
    x3=points[5],y3=points[6],colour=colour,layer=layer})
end

local function fold(x,y,u)
  for i=0,2 do
    local h=(i==1 and 3 or -3)*u
    local sx=x+(10+9*i)*u
    local sy=y+13*u-h/2
    local c=i==1 and {55,151,193,255} or teal
    triangle("fold"..(i*2+1),sx,sy,{0,0,9*u,h,0,20*u},c,10)
    triangle("fold"..(i*2+2),sx,sy,{9*u,h,9*u,h+20*u,0,20*u},c,10)
  end
end

-- The map is in 512-pixel pages. Keep tiny steps on the same pixel together, but
-- never connect two stretches across a point outside the displayed page.
local function route_line(view,me,x,y,side,u)
  local last_x,last_y,n=nil,nil,0
  local function plot(p,final)
    local px,py=game.map_pos(p.x,p.z)
    if not px or not py or px<0 or py<0 or px>=512 or py>=512 then
      last_x,last_y=nil,nil
      return
    end
    px,py=px*side/512,py*side/512
    if last_x then
      local dx,dy=px-last_x,py-last_y
      local length=math.sqrt(dx*dx+dy*dy)
      if length<0.001 or (length<u and not final) then return end
      local ox,oy=-dy*2*u/length,dx*2*u/length
      local ax,ay=last_x,last_y
      local c={77,222,252,255}
      triangle("route"..(n+1),x,y,{ax-ox,ay-oy,ax+ox,ay+oy,px-ox,py-oy},c,7)
      triangle("route"..(n+2),x,y,{ax+ox,ay+oy,px+ox,py+oy,px-ox,py-oy},c,7)
      n=n+2
    end
    last_x,last_y=px,py
  end
  plot(me.pos)
  for i=view.first,#view.path do plot(view.path[i],i==#view.path) end
  return last_x,last_y
end

local function instructions(view,pin,detail)
  local list={}
  local function add(title,sub)
    list[#list+1]={title=title,sub=sub}
  end
  local zones=view.zones
  local d=view.distance
  if detail then
    for _,turn in ipairs(view.turns) do
      if turn.index>=view.first then
        add(turn.label,math.ceil(d-turn.remaining).." y")
        d=turn.remaining
      end
    end
    add(zones[2] and "Enter "..M.name(zones[2]) or "Arrive at pin",math.ceil(d).." y")
    for i=3,#zones do add("To "..M.name(zones[i]),"After zoning") end
  else
    add(M.name(zones[1]),math.ceil(d).." y")
    if not zones[2] then add(pin.label or "Map pin","Destination") end
    for i=2,#zones do add(M.name(zones[i]),i==#zones and "Destination" or "Next zone") end
  end
  return list
end

function M.show(me,screen,u,state,app,arrive)
  M.reset()
  local cx,cy=screen.width/2,screen.height/2
  local function rect(id,x,y,w,h,colour,layer,r)
    hud.rect(id,{x=x,y=y,w=w,h=h,colour=colour,layer=layer,round=(r or 9)*u})
  end
  local function text(id,x,y,str,size,colour,bold,align)
    hud.text(id,{x=x,y=y,text=str,align=align or "center",size=size,colour=colour or pale,
                  font=bold and "bold" or "regular",layer=11})
  end
  local function button(id,x,y,w,label,action,colour)
    rect(id,x,y,w*u,40*u,colour or blue,9,10)
    text(id.."Label",x+w*u/2,y+9*u,label,0.93,colour and ink or pale,true)
    click(id,action)
  end
  local active=storage.character.destination
  if not state then
    local x,y=cx+98*u,6*u
    rect("gps",x,y,47*u,46*u,ink,9,12)
    fold(x,y,u)
    click("gps",function() app.open("map") end)
    if arrive then
      local x,y=cx-158*u,cy-101*u
      rect("arrival",x,y,316*u,105*u,ink,7,16)
      click("arrival",function() end)
      text("arrived",cx,y+11*u,"Arrived. Remove this pin?",1.01,pale,true)
      button("keep",x+12*u,y+50*u,140,"Keep",app.keep)
      button("delete",x+164*u,y+50*u,140,"Remove",function() app.remove(false) end,gold)
    end
    return
  end

  local side=math.min(screen.height-32*u,screen.width-362*u,410*u)
  local x,y=cx-(side+316*u)/2,cy-side/2
  local a=x+side+20*u
  rect("shade",0,0,screen.width,screen.height,{3,9,17,156},4,0)
  click("shade",function() app.open(nil) end)
  rect("panel",x-8*u,y-8*u,side+324*u,side+16*u,ink,5,15)
  click("panel",function() end)
  local function left(id,offset,str,size,col,strong)
    text(id,a,y+offset*u,str,size,col,strong,"left")
  end
  local function back() app.open("map") end
  button("close",a+236*u,y+2*u,44,"X",function() app.open(nil) end)
  local preview=state.mode=="preview"
  left("brand",1,preview and (state.steps and "STEPS" or "DIRECTIONS") or "WAYFINDER",0.77,teal,true)
  local headline=preview and (state.pin.label or M.name(state.pin.zone)) or M.name(me.zone)
  left("here",21,short(headline,21),1.04,pale,true)

  -- Saved favourites from older builds remain available. Only the active pin is drawn.
  if state.tab~="map" then
    local saved=state.tab=="pins"
    local list=saved and (storage.character.pins or {}) or M.zones()
    local page=state.page or 1
    button("mapTab",a,y+68*u,280,"Back to map",back,teal)
    left("kind",126,saved and "Saved locations" or "Walking destinations",1.04,pale,true)
    for i=1,6 do
      local n=(page-1)*6+i
      local pin=list[n]
      if not pin then break end
      local ry=y+(8+(i-1)*51)*u
      button("row"..i,x+6*u,ry,side/u-(saved and 86 or 12),short(pin.label or M.name(pin.zone),24),function() app.open('map',pin,'draft') end)
      if saved then
        button("del"..i,x+side-74*u,ry,68,state.mode==n and "Yes" or "Del",function()
          if state.mode==n then app.delete_saved(n)
          else app.open("pins",nil,n,page) end
        end)
      end
    end
    if #list==0 then text("empty",x+side/2,cy,"No saved locations",0.95,muted) end
    local function page_to(i) app.open(state.tab,nil,nil,i) end
    if page>1 then button("prev",x+8*u,y+315*u,96,"Back",function() page_to(page-1) end) end
    if page*6<#list then button("next",x+side-104*u,y+315*u,96,"Next",function() page_to(page+1) end) end
    return
  end

  local map=game.map()
  local pin=state.pin or active
  local valid=map and map.owned and map.kind=="map" and map.zone==me.zone and map.px_per_unit>0
  local view=preview and state.view
  local function drop(e)
    local now=game.map()
    if not valid or not now or not now.owned or now.zone~=map.zone or now.number~=map.number then return end
    local px,py=(e.x-x)*512/side,(e.y-y)*512/side
    if px<0 or px>=512 or py<0 or py>=512 then return end
    local wx,wz=(px+map.origin.x)/map.px_per_unit,-(py+map.origin.y)/map.px_per_unit
    local h=game.floor(wx,wz,game.player().pos.y)
    if not h then chat.add("Wayfinder: Pick a point on the ground.") return end
    local title=(state.mode=="move" or e.dragged) and pin and pin.label or "Map pin"
    app.open("map",{zone=map.zone,x=wx,y=h,z=wz,map=map.number,label=title},"draft")
  end
  if valid then
    local k,o=map.px_per_unit,map.origin
    hud.map("map",{x=x,y=y,w=side,h=side,centre={x=(o.x+256)/k,z=-(o.y+256)/k},span=512,me=true,alpha=1,layer=6})
    click("map",drop)
    local tx,ty
    if view and view.path then
      local px,py=route_line(view,me,x,y,side,u)
      if px then tx,ty=x+px,y+py end
    end
    local local_pin=pin and pin.x and pin.zone==me.zone and (not pin.map or pin.map==map.number)
    if local_pin then
      local px,py=game.map_pos(pin.x,pin.z)
      if px and py and px>=0 and px<512 and py>=0 and py<512 then
        tx,ty=x+px*side/512,y+py*side/512
      end
    end
    if tx and ty then
      local red={248,100,92,255}
      local function marker(mx,my)
        my=math.max(my,y+27*u)
        triangle("pinTail",mx,my,{-9*u,-14*u,9*u,-14*u,0,0},red,8)
        rect("pinDot",mx-10*u,my-27*u,20*u,20*u,red,9,10)
        rect("pinHole",mx-4*u,my-21*u,8*u,8*u,ink,10,4)
      end
      marker(tx,ty)
      if local_pin and state.mode~="move" then
        rect("selected",tx-21*u,math.max(y,ty-36*u),42*u,46*u,{0,0,0,1},10,14)
        click("selected",function() app.open("map",pin,(state.mode=="draft" or preview and pin~=active) and "draft" or "selected") end,
          function(e)
            if e.kind=="move" and inside("map",e) then marker(e.x,e.y)
            else
              marker(tx,ty)
              if e.kind=="end" and inside("map",e) then drop({x=e.x,y=e.y,dragged=true}) end
            end
          end)
      end
    end
  else
    rect("missing",x,y,side,side,blue,6)
    text("hint",x+side/2,cy-12*u,"No owned map for this area",0.96,muted)
  end

  local title=pin and short(pin.label or M.name(pin.zone),24) or "Where to?"
  if preview then
    local function options(mode,steps,page) app.options(mode,steps,page) end
    local mode=state.guidance
    local detail=state.steps
    button("back",a,y+55*u,135,"Back",function() app.open("map",pin,"draft") end)
    if view and view.path then
      button("steps",a+145*u,y+55*u,135,detail and "Overview" or "View steps",
        function() options(mode,not detail) end)
      local items=instructions(view,pin,detail)
      local count=#items<=4 and 4 or 3
      local pages=math.ceil(#items/count)
      local page=math.min(pages,state.page or 1)
      for i=1,count do
        local n=(page-1)*count+i
        local item=items[n]
        if item then
          local at=108+(i-1)*32
          left("step"..i,at,n..". "..short(item.title,20),0.81,pale,true)
          text("sub"..i,a+279*u,y+at*u,item.sub,0.72,teal,false,"right")
        end
      end
      if pages>1 then
        if page>1 then button("prev",a,y+202*u,85,"Prev",function() options(mode,detail,page-1) end) end
        text("page",a+140*u,y+210*u,page.." / "..pages,0.8,muted)
        if page<pages then button("next",a+195*u,y+202*u,85,"Next",function() options(mode,detail,page+1) end) end
      end
      left("guide",244,"Show during guidance",0.76,muted)
      for i,label in ipairs({"Arrow","Trail","Both"}) do
        local m=label:lower()
        button("mode"..label,a+(i-1)*95*u,y+266*u,90,label,
          function() options(m,detail,page) end,m==mode and teal or nil)
      end
      local is_active=active and active.zone==pin.zone and active.x==pin.x and active.z==pin.z
      if is_active then
        button("stop",a,y+318*u,110,"End",function() app.go(nil) end)
      end
      button("start",a+(is_active and 120 or 0)*u,y+318*u,is_active and 160 or 280,
        is_active and "Resume" or "Start",app.start,teal)
    else
      left("status",118,view and view.status or "Finding path",0.95,gold,true)
      if view and view.zones then
        for i=2,math.min(6,#view.zones) do
          left("via"..i,110+i*27,(i-1)..". "..short(M.name(view.zones[i]),25),0.82,muted)
        end
      end
      if view and view.status=="Arrived" then
        button("done",a,y+318*u,280,"Done",function() app.open(nil) end,teal)
      end
    end
    return
  end

  button("zones",a,y+59*u,280,"Find a zone",function() app.picker() end)
  left("to",114,"To",0.8,muted)
  left("label",136,title,1.05,pale,true)
  local hint=valid and "Tap the map to place a pin" or "Browse zones by region"
  if state.mode=="move" then hint="Tap the new location"
  elseif state.mode=="remove" then hint="Remove this pin and stop?"
  elseif pin and pin.x then hint=("%s   (%d, %d)"):format(short(M.name(pin.zone),16),math.floor(pin.x),math.floor(pin.z))
  elseif pin then hint="Guidance to the zone entrance" end
  left("hintLine",163,hint,0.81,muted)
  local function small(id,col,row,label,fn,colour)
    button(id,a+col*145*u,y+(197+row*48)*u,135,label,fn,colour)
  end
  if state.mode=="remove" then
    small("cancel",0,0,"Cancel",back)
    small("confirm",1,0,"Remove",function() app.remove(true) end,gold)
  elseif state.mode=="move" then
    small("cancel",0,0,"Cancel",back)
  else
    if pin and pin.x then
      small("rename",0,0,"Rename",function() app.picker(pin) end)
      if valid and pin.zone==me.zone then small("move",1,0,"Move",function() app.open("map",pin,"move") end) end
    end
    if state.mode=="draft" then
      small("cancel",0,1,"Cancel",back)
    elseif pin and pin.x then
      small("remove",0,1,"Remove",function() app.open("map",pin,"remove") end)
    elseif active then
      small("stop",0,1,"End route",function() app.go(nil) end)
    end
    if #(storage.character.pins or {})>0 then small("pins",1,1,"Saved pins",function()app.open("pins")end) end
    if pin then
      button("directions",a,y+318*u,280,"Directions",function() app.preview(pin) end,teal)
    end
  end
end
return M
