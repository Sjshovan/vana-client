local links = require("links")
local M = {}
local ink,blue,pale={12,24,36,253},{33,57,73,255},{230,242,248,255}
local gold,teal,muted={255,204,112,255},{94,227,208,255},{159,186,201,255}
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
        held = {id=e.id, item=item}
        return true
      end
    end
  elseif held and held.id == e.id then
    if e.kind == "end" and inside(held.item.id,e) then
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

local function click(id, action)
  targets[#targets+1] = {id=id, action=action}
  hud.on(id, function(_, e)
    if e.kind == "click" and e.button == "left" then action(e) end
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
    button("gps",cx+98*u,6*u,65,"GPS",function() app.open("map") end)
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
  left("brand",1,"WAYFINDER",0.77,teal,true)
  left("here",21,short(M.name(me.zone),20),1.04,pale,true)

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
      button("row"..i,x+6*u,ry,side/u-(saved and 86 or 12),short(pin.label or M.name(pin.zone),24),function() app.go(pin) end)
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
  if valid then
    local k,o=map.px_per_unit,map.origin
    hud.map("map",{x=x,y=y,w=side,h=side,centre={x=(o.x+256)/k,z=-(o.y+256)/k},span=512,me=true,alpha=1,layer=6})
    click("map",function(e)
      local now=game.map()
      if not now or not now.owned or now.zone~=map.zone or now.number~=map.number then return end
      local px,py=(e.x-x)*512/side,(e.y-y)*512/side
      if px<0 or px>=512 or py<0 or py>=512 then return end
      local wx,wz=(px+o.x)/k,-(py+o.y)/k
      local h=game.floor(wx,wz,game.player().pos.y)
      if not h then chat.add("GPS: Pick a point on the ground.") return end
      local title=state.mode=="move" and pin and pin.label or M.name(map.zone)
      app.open("map",{zone=map.zone,x=wx,y=h,z=wz,map=map.number,label=title},"draft")
    end)
    if pin and pin.x and pin.zone==me.zone and (not pin.map or pin.map==map.number) then
      local px,py=game.map_pos(pin.x,pin.z)
      if px and px>=0 and px<512 and py>=0 and py<512 then
        local tx,ty=x+px*side/512,y+py*side/512
        rect("pinHalo",tx-13*u,ty-24*u,26*u,26*u,ink,7,13)
        rect("pinDot",tx-10*u,ty-21*u,20*u,20*u,gold,8,10)
        rect("pinHole",tx-4*u,ty-15*u,8*u,8*u,ink,9,4)
        rect("selected",tx-21*u,ty-32*u,42*u,46*u,{0,0,0,1},10,14)
        if state.mode~="move" then
          click("selected",function() app.open("map",pin,state.mode=="draft" and "draft" or "selected") end)
        end
      end
    end
  else
    rect("missing",x,y,side,side,blue,6)
    text("hint",x+side/2,cy-12*u,"No owned map for this area",0.96,pale,true)
  end
  button("zones",a,y+63*u,280,"Find a zone",function() app.picker() end,teal)
  rect("separator",a,y+119*u,280*u,u,blue,7,0)
  left("mode",134,state.mode=="draft" and "NEW PIN" or state.mode=="move" and "MOVE PIN" or
       (pin and "DESTINATION" or "MAP PIN"),0.77,gold,true)
  left("label",157,pin and short(pin.label or M.name(pin.zone),23) or "Choose a destination",1.07,pale,true)
  local hint=valid and "Tap the map to place a pin" or "Browse zones by region"
  if state.mode=="move" then hint="Tap the new location"
  elseif state.mode=="remove" then hint="Remove this pin and stop?"
  elseif pin and pin.x then hint=("%s   (%d, %d)"):format(short(M.name(pin.zone),18),math.floor(pin.x),math.floor(pin.z))
  elseif pin then hint="Guidance to the zone entrance" end
  left("hintLine",188,hint,0.81,muted,false)
  local function small(id,col,row,label,fn,colour)
    button(id,a+col*145*u,y+(230+row*50)*u,135,label,fn,colour)
  end
  if state.mode=="remove" then
    small("cancel",0,0,"Cancel",back)
    small("confirm",1,0,"Remove",function() app.remove(true) end,gold)
  elseif state.mode=="move" then
    small("cancel",0,0,"Cancel",back)
  elseif state.mode=="draft" then
    button("go",a,y+230*u,280,active and "Replace pin" or "Set destination",function() app.place(pin) end,gold)
    small("cancel",0,1,"Cancel",back)
    small("rename",1,1,"Rename",function() app.picker(pin) end)
  elseif pin and pin.x then
    small("rename",0,0,"Rename",function() app.picker(pin) end)
    if valid and pin.zone==me.zone then small("move",1,0,"Move",function() app.open("map",pin,"move") end) end
    small("remove",0,1,"Remove",function() app.open("map",pin,"remove") end)
    small("resume",1,1,"Resume",function() app.open(nil) end,gold)
  elseif pin then
    small("stop",0,0,"End route",function() app.go(nil) end)
    small("resume",1,0,"Resume",function() app.open(nil) end,gold)
  end
  if not state.mode and #(storage.character.pins or {})>0 then
    button("pins",a,y+326*u,280,"Saved locations",function() app.open("pins") end)
  end
end
return M
