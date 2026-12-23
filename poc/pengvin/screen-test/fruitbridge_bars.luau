-- FruitBridge application code: Copyright (c) 2026 ftaj, GPL-3.0-or-later.
-- Phone-folder lifecycle adapted from VISE, Copyright (c) 2026 letilav0 (MIT).
-- Full upstream notice: notices/VISE-MIT.txt.
-- Private PengVIn phone-display acceptance probe.
local Draw = require("ui_kit_draw")
local phone = vise.gameui.phone
local version = "@FRUITBRIDGE_VERSION@" -- Expanded from mod.toml when packaging.
local tile, icon, session
local retry = 0
local paused = false
local selected = nil
local highlighted = 1
local micLabels = {"System default"}
local micIndex, micChoice = 1, 1
local sharedCard = false -- Android draws on the same card as the game.
vise.events.on("fruitbridge.microphone.sources", function(p)
    if type(p) == "table" then sharedCard = p.shared_card == true end
    if type(p) == "table" and type(p.labels) == "table" and #p.labels > 0 then
        micLabels = p.labels
    end
end)
local modes = {"Physical Android", "Virtual Android", "Microphone"}
-- Menu actions from the game-menu, script-pad and frontend input maps.
local homeActions = {
    0x911CB09E, 0x0DC15ADD, 0x6319DB71, -- Up
    0x4403F97F, 0xB1DA5574, 0x05CA7C52, -- Down
    0xAD7FCC5B, 0x1AF81D9E, 0xA65EBAB4, -- Left
    0x65F9EC5B, 0x82A9B758, 0xDEB34313, -- Right
    0x43DBF61F, 0x37933367, 0xC7B5340A, -- Accept
}
local function input(key, button)
    return vise.input.is_key_down(key) or vise.input.pad_is_down(button)
end
vise.events.on("fruitbridge.display.retry", function()
    if session and selected == 1 then session.reconnecting = true end
end)
vise.events.on("fruitbridge.setup.required", function(payload)
    if session and type(payload) == "table" then session.setupRequired = payload.missing end
end)
-- In the large window Android owns the keys and the controller, so Back, Escape
-- and B must not close the app here. After it closes, wait until they are up.
local large, leaving = false, false
vise.events.on("fruitbridge.window.large", function(p)
    large = type(p) == "table" and p.on == true
    leaving = not large
end)
local function closeAsked()
    local held = vise.input.is_key_down(0x08) or vise.input.is_key_down(0x1B) or vise.input.pad_is_down("B")
    if large then return false end
    if leaving then leaving = held; return false end
    return held
end
vise.events.on("fruitbridge.control.menu", function()
    if session and selected then
        selected = nil
        session.keysReady = false
        vise.events.emit("fruitbridge.screen.close", {})
    end
end)
local function announce()
    if selected then
        session.setupRequired = false
        session.reconnecting = false
        vise.events.emit(if selected == 2 then "fruitbridge.screen.virtual" else "fruitbridge.screen.open", {})
    end
end
local function selector_input(s)
    local padUp = vise.input.pad_is_down("DPAD_UP")
    local up = padUp or vise.input.is_key_down(0x26)
    local down = input(0x28, "DPAD_DOWN")
    local accept = input(0x0D, "A")
    if s.keysReady then
        if s.microphones then
            if up and not s.up then micIndex = math.max(1, micIndex-1) end
            if down and not s.down then micIndex = math.min(#micLabels, micIndex+1) end
            if accept and not s.accept then
                micChoice = micIndex
                vise.events.emit("fruitbridge.microphone.pick", {index=micIndex})
                s.microphones = false
            elseif vise.input.is_key_down(0x09) or vise.input.pad_is_down("Y") then
                s.microphones = false
            end
        elseif not selected then
            if up and not s.up then highlighted = math.max(1, highlighted-1) end
            if down and not s.down then highlighted = math.min(#modes, highlighted+1) end
            if accept and not s.accept then
                if highlighted == 3 then
                    s.microphones = true
                    micIndex = micChoice
                    vise.events.emit("fruitbridge.microphone.pick", {})
                else
                    selected = highlighted
                    s.startRequested = selected == 2
                    announce()
                end
            end
        end
    end
    s.keysReady = true
    s.up, s.down, s.accept = up, down, accept
end
local colors = {{247,244,231,1}, {72,90,75,1}, {190,115,97,1}, {47,51,45,1}, {166,190,166,1}, {117,76,62,1}, {226,218,196,1}}

local function invoke(name, signature, ...)
    local ok, value = pcall(vise.native.call, name, signature, ...)
    if ok then return value end
    return nil
end
-- Android's front camera looks at the character from arm's length. The face sits
-- left of centre, clear of the floating Android window.
local selfie = {wanted=false, shift=0, cam=nil}
local faceBones = {"SKEL_Head", "FACIAL_L_EyelidUpper", "FACIAL_L_LipCorner"}
vise.events.on("fruitbridge.camera.selfie", function(p)
    if type(p) ~= "table" then return end
    selfie.wanted = p.on == true
    selfie.shift = (tonumber(p.shift) or 0) / 1000
end)
local function vector(name, signature, ...)
    local ok, x, y, z = pcall(vise.native.call, name, signature, ...)
    if ok and type(x) == "number" and type(y) == "number" and type(z) == "number" then return x, y, z end
    return nil
end
local function bonePosition(ped, name)
    local hash = vise.joaat(string.lower(name))
    if hash >= 0x80000000 then hash -= 0x100000000 end
    local bone = invoke("ENTITY::GET_ENTITY_BONE_INDEX_BY_NAME", "h,i32->i32", ped, hash)
    if bone and bone >= 0 then
        local x, y, z = vector("ENTITY::GET_WORLD_POSITION_OF_ENTITY_BONE", "h,i32->v3", ped, bone)
        if x and (x ~= 0 or y ~= 0) then return x, y, z end
    end
    return nil
end
local function facePosition(ped)
    for _, name in faceBones do
        local x, y, z = bonePosition(ped, name)
        if x then return x, y, z + (if name == "SKEL_Head" then .06 else 0) end
    end
    return vector("ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS", "h,v3->v3", ped, 0, 0, .68)
end
-- Holding the phone makes the character look down at it. While the front camera
-- films, ask the game to turn the eyes and head to the lens instead. The point is
-- relative to the character, so it follows along without being repeated.
local function lookAtLens(ped, right, ahead, up)
    local look = selfie.look
    if look and math.abs(look.right-right) + math.abs(look.ahead-ahead) + math.abs(look.up-up) < .06 then return end
    local target = buffer.create(0x80)
    buffer.writef32(target, 0x00, right)
    buffer.writef32(target, 0x04, ahead)
    buffer.writef32(target, 0x08, up)
    buffer.writestring(target, 0x10, ped)
    buffer.writei32(target, 0x20, -1) -- no bone: the whole character is the origin
    buffer.writei32(target, 0x2C, -1) -- until cleared
    -- The game's own default limits. Anything else selects another code path.
    for offset, value in {[0x34]=1, [0x38]=1, [0x3C]=1, [0x44]=3, [0x48]=2, [0x4C]=2, [0x5C]=3, [0x60]=2, [0x64]=3, [0x68]=3} do
        buffer.writei32(target, offset, value)
    end
    local ok, problem = pcall(vise.native.call, "TASK::TASK_LOOK_AT_ENTITY", "h,buf,u64,i32,b,i32->", ped, target, 0, 71, false, 0)
    if not ok and not look then vise.log("FruitBridge: gaze unavailable: " .. tostring(problem)) end
    selfie.look = {right=right, ahead=ahead, up=up}
end
local function endSelfie()
    local cam = selfie.cam
    if not cam then return end
    if selfie.look and selfie.ped and vise.native.handle_valid(selfie.ped) then
        invoke("TASK::TASK_CLEAR_LOOK_AT", "h->", selfie.ped)
    end
    selfie.cam, selfie.at, selfie.shown, selfie.look, selfie.ped, selfie.age = nil, nil, nil, nil, nil, nil
    if selfie.hidden and vise.native.handle_valid(selfie.hidden) then
        invoke("ENTITY::SET_ENTITY_VISIBLE", "h,b->", selfie.hidden, true)
    end
    selfie.hidden = nil
    invoke("CAMERA::RENDER_SCRIPT_CAMS", "b,b,i32,b,b,i32->", false, false, 0, true, false, 0)
    invoke("CAMERA::SET_CAM_ACTIVE", "i32,b->", cam, false)
    invoke("CAMERA::DESTROY_CAM", "i32,b->", cam, false)
    vise.log("FruitBridge: selfie camera closed")
end
local function updateSelfie(dt)
    if not selfie.wanted then endSelfie(); return end
    local ped = invoke("PLAYER::PLAYER_PED_ID", "->h")
    if not ped or not vise.native.handle_valid(ped) then endSelfie(); return end
    local rx, ry, rz = vector("ENTITY::GET_ENTITY_COORDS", "h,b->v3", ped, true)
    local x, y, z = facePosition(ped)
    local fx, fy = vector("ENTITY::GET_ENTITY_FORWARD_VECTOR", "h->v3", ped)
    local length = if fx then math.sqrt(fx*fx + fy*fy) else 0
    if not x or not rx or length < .1 then endSelfie(); return end
    fx, fy = fx/length, fy/length
    -- Everything below is relative to the character: right, ahead and up.
    local now = {right=(x-rx)*fy - (y-ry)*fx, ahead=(x-rx)*fx + (y-ry)*fy, up=z-rz}
    local at = selfie.at or now
    -- Follow only slow changes of posture; the engine carries the camera along.
    local blend = math.min(1, dt*2.5)
    for key, value in now do at[key] += (value-at[key])*blend end
    selfie.at = at
    -- Nearer than this the lens can end up inside the head while walking. Slightly
    -- above the eyes, the hand with the phone stays below the picture.
    local reach, half = .54, math.rad(20)
    local lensRight, lensAhead, lensUp = at.right - .04, at.ahead + reach, at.up + .07
    if not selfie.cam then
        local cam = invoke("CAMERA::CREATE_CAMERA_WITH_PARAMS", "u32,v3,v3,f32,b,i32->i32",
            vise.joaat("DEFAULT_SCRIPTED_CAMERA"), x + fx*reach, y + fy*reach, z, 0, 0, math.atan2(fx, -fy), math.deg(half*2), true, 2)
        if not cam or cam == 0 or cam == -1 then
            selfie.wanted = false
            vise.log("FruitBridge: selfie camera unavailable")
            return
        end
        selfie.cam = cam
    end
    -- The engine moves and aims the camera with the character in the same frame.
    -- Doing that from this script trails by a frame and shakes while walking.
    invoke("CAMERA::ATTACH_CAM_TO_ENTITY", "i32,h,v3,b->", selfie.cam, ped, lensRight, lensAhead, lensUp, true)
    -- Aiming to the character's left moves the face left on the screen.
    invoke("CAMERA::POINT_CAM_AT_ENTITY", "i32,h,v3,b->", selfie.cam, ped,
        at.right - selfie.shift*math.tan(half)*reach, at.ahead, at.up, true)
    selfie.ped = ped
    lookAtLens(ped, lensRight, lensAhead, lensUp)
    local age = selfie.age or 0
    selfie.age = age + dt
    if age < 1.5 and age + dt >= 1.5 then
        vise.log(string.format("FruitBridge: selfie gaze state %08X", invoke("TASK::_GET_LOOK_AT_STATE", "h->u32", ped) or 0))
    end
    if not selfie.shown then
        invoke("CAMERA::SET_CAM_ACTIVE", "i32,b->", selfie.cam, true)
        invoke("CAMERA::RENDER_SCRIPT_CAMS", "b,b,i32,b,b,i32->", true, false, 0, true, false, 0)
        selfie.shown = true
        if session and session.entity and vise.native.handle_valid(session.entity) then
            selfie.hidden = session.entity
            invoke("ENTITY::SET_ENTITY_VISIBLE", "h,b->", selfie.hidden, false)
        end
        vise.log("FruitBridge: selfie camera opened")
    end
end
local vehicle, entry = nil, 0
local vehiclePoll, entryDelay = 0, 0
local function playerVehicle()
    local ped = invoke("PLAYER::PLAYER_PED_ID", "->h")
    if ped and vise.native.handle_valid(ped) then
        local v = invoke("PED::GET_VEHICLE_PED_IS_USING", "h,b->h", ped, false)
        if v and vise.native.handle_valid(v) then return v end
    end
    return nil
end
vise.events.on("fruitbridge.radio.off", function(p)
    if type(p) == "table" and p.entry == entry and vehicle and playerVehicle() == vehicle then
        invoke("0xE762788D92177600", "h,b->b", vehicle, true)
    end
end)
local function updateVehicle(dt)
    vehiclePoll -= dt
    if vehiclePoll > 0 then return end
    vehiclePoll = .2
    local observed = playerVehicle()
    if observed ~= vehicle then
        entry += 1
        vehicle = observed
        entryDelay = if vehicle then 2 else 0
    elseif entryDelay > 0 then
        entryDelay -= 1
        if entryDelay == 0 then vise.events.emit("fruitbridge.radio.check", {entry=entry}) end
    end
end
local function current(entity)
    return invoke("0x05DB53CE80F94EE6", "h,i32->i32", entity, 0)
end
local function handset()
    local ped = invoke("PLAYER::PLAYER_PED_ID", "->h")
    if not ped or not vise.native.handle_valid(ped) then return end
    local model = invoke("MOBILE::_GET_MOBILE_PHONE_MODEL_FOR_PED", "h->u32", ped)
    if not model or model == 0 then return end
    for _, getter in {"ENTITY::_GET_ENTITY_ATTACHED_TO_PED_RIGHT_HAND","ENTITY::_GET_ENTITY_ATTACHED_TO_PED_LEFT_HAND"} do
        local entity = invoke(getter, "h->h", ped)
        if entity and vise.native.handle_valid(entity) and invoke("ENTITY::GET_ENTITY_MODEL","h->u32",entity) == model then return entity end
    end
end
local function close(reason)
    local s = session
    session = nil
    vise.events.emit("fruitbridge.screen.close", {})
    vise.events.emit("fruitbridge.handset", {})
    if not s or not s.target then return end
    if s.attached and vise.native.handle_valid(s.entity) then
        local observed = current(s.entity)
        if observed == s.previous or observed == s.target then
            local restored = invoke("0x8322B5196D98C143","h,i32,i32->i32",s.entity,0,s.previous)
            if restored == nil then
                vise.log("FruitBridge: restore unavailable; retaining target")
                return
            end
        elseif observed == nil then
            vise.log("FruitBridge: unknown binding; retaining target")
            return
        end
    end
    invoke("0xB349B42239365CDF","i32->",s.target)
    vise.log("FruitBridge: bars closed (" .. (reason or "exit") .. ")")
end
local paper, ink, muted = {247,244,231,1}, {47,51,45,1}, {84,91,78,1}
local sage, surface, coral = {166,190,166,1}, {229,226,212,1}, {190,115,97,1}
local function draw(dt)
    Draw.begin_frame(dt)
    Draw.set_screen(690,1206)
    if Draw.backend() ~= "game" then Draw.end_frame(); return false end
    local default = invoke("0x92C93F43E72CA7D7","->i32")
    if not default or default < 0 then Draw.end_frame(); return false end
    local set = "0xD72A98A81AAF321E"
    local ok = pcall(function()
        vise.native.call(set,"i32->",session.target)
        local w = Draw.width()
        local left, card = w*.08, w*.84
        Draw.rect(0, 0, w, 1080, paper)
        Draw.rect(left, 82, 45, 5, coral)
        local function text(label, x, y, size, color, bold)
            Draw.text(label,x,y,{size=size,face=if bold then "bold" else "regular",
                color=color,max_width=card})
        end
        if not selected then
            text(if session.microphones then "Microphone" else "FruitBridge",left,105,49,ink,true)
            if session.microphones then
                local first = math.max(1,micIndex-4)
                for idx = first, math.min(first+4,#micLabels) do
                    local y = 220+(idx-first)*109
                    Draw.round_rect(left,y,card,90,14,if idx==micIndex then sage else surface)
                    text(micLabels[idx],left+15,y+22,23,ink,idx==micIndex)
                end
                text("Back: Tab / top face button",left,820,21,ink,false)
            else
                for i,label in modes do
                    local y = 214+(i-1)*108
                    local active = i==highlighted
                    Draw.round_rect(left,y,card,95,14,if active then sage else surface)
                    if active then Draw.rect(left+8,y+20,4,55,ink) end
                    text(label,left+24,y+10,30,ink,active)
                    text(if i==1 then "USB device" elseif i==2 then "Local Android" else "Select recording input",
                        left+24,y+51,20,ink,false)
                end
                text("Default controls",left,562,28,ink,true)
                text("Change keys in Settings > PengVIn > Mods",left,601,19,muted,false)
                text("Tab / D-pad up   Mode menu",left,639,23,ink,false)
                text("8   Toggle touch cursor",left,687,23,ink,false)
                text("9   Rotate Android screen",left,735,23,ink,false)
                text("F12   Large window, plays with your controls",left,783,23,ink,false)
                text("3   Volume down     4   Volume up",left,831,23,ink,false)
                text("5 Previous   6 Play/pause   7 Next",left,879,22,ink,false)
                text("F5   Toggle virtual microphone",left,915,22,ink,false)
            end
            text("Vibe coded by ftaj",left,948,20,muted,false)
            if version:sub(1,1) ~= "@" then Draw.text("v"..version,w-left,948,{size=20,color=muted,align="right"}) end
            return
        end
        text("FruitBridge",left,105,32,ink,true)
        if session.setupRequired then
            text(if session.setupRequired == "boot" then "Unable to start Android" else "Android setup required",left,340,32,ink,true)
            if session.setupRequired == "usb" then
                text("Set up scrcpy and your USB serial.",left,419,23,muted,false)
            elseif session.setupRequired == "boot" then
                text("Check logs and restart PengVIn.",left,419,23,muted,false)
            elseif session.setupRequired == "virtual" then
                text("Check KVM, tools and Android profile.",left,419,22,muted,false)
            else
                text("Check the supervisor or launcher.",left,419,23,muted,false)
            end
            text("See the installed mod README.",left,470,23,muted,false)
        elseif selected == 2 then
            text(if session.startRequested then "Starting Virtual Android" else "Virtual Android",left,340,37,ink,true)
            text("Waiting for first frame",left,419,25,muted,false)
            if sharedCard then
                -- Clear of the middle row, which the native watcher reads.
                Draw.round_rect(left,640,card,188,14,surface)
                Draw.rect(left+8,660,4,148,coral)
                text("Shared graphics card",left+24,656,26,ink,true)
                text("Android uses the same card as the game.",left+24,702,20,ink,false)
                text("If the game stutters, close your browser",left+24,738,20,ink,false)
                text("or other apps to free video memory.",left+24,768,20,ink,false)
            end
        elseif session.reconnecting then
            text("Phone disconnected",left,340,37,ink,true)
            text("Trying to reconnect via USB",left,419,25,muted,false)
        else
            text("Waiting for your phone",left,340,37,ink,true)
            text("Connect via USB and allow USB debugging.",left,419,23,muted,false)
        end
        -- The native watcher samples seven points on the middle row of the source target.
        for i,color in colors do Draw.rect((i-0.5)*w/#colors-2,538,4,5,color) end
    end)
    vise.native.call(set,"i32->",default)
    Draw.end_frame()
    return ok
end
vise.on_tick(function(dt)
    if not vise.native.available() or not vise.gameui.available() then return end
    -- Pause-menu navigation shares the same action hashes as the handset.
    -- Release the phone's input and video ownership before suppressing any
    -- controls while the pause UI is active. The selected provider stays alive.
    local pauseFlags = invoke("0x720E1FEEB8C2F549", "->i32")
    local pauseNow = pauseFlags == nil or pauseFlags > 0
    if pauseNow ~= paused then
        paused = pauseNow
        vise.events.emit(if paused then "fruitbridge.pause.enter" else "fruitbridge.pause.leave", {})
        if session and paused then
            session.paused = true
            vise.events.emit("fruitbridge.screen.close", {})
            vise.log("FruitBridge: pause menu input released")
        end
    end
    if paused then endSelfie(); return end
    updateSelfie(dt)
    updateVehicle(dt)
    if not tile then
        retry -= dt
        if retry > 0 then return end
        retry = 2
        icon = icon or vise.gameui.picture_load("lib/fruitbridge-icon.png","fruitbridge_pengvin_icon")
        if icon then tile = phone.app_add("fruitbridge","FruitBridge",icon) end
        if tile then vise.log("FruitBridge: phone tile registered") end
        return
    end
    local opened = phone.app_poll(tile)
    if opened and opened > 0 and not session then
        session = {elapsed=0, frames=0}
        vise.events.emit("fruitbridge.microphone.pick", {}) -- Asks for the startup details, picks nothing.
    end
    local s = session
    if not s then return end
    if not phone.is_open() or closeAsked() then close(); return end
    if s.paused then
        s.paused = false
        s.keysReady = false
        if s.attached then announce() end
        vise.log("FruitBridge: phone resumed after pause menu")
    end
    -- Frame-scoped: the home grid stops consuming navigation while the app
    -- owns the handset. Our selector reads raw keys and controller buttons.
    for _, action in homeActions do
        Draw.native_call("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b->", 0, action, false)
    end
    s.elapsed += dt
    if not s.target then
        s.entity = handset()
        if not s.entity then
            if s.elapsed > 2 then close(); vise.log("FruitBridge: handset unavailable") end
            return
        end
        s.previous = current(s.entity)
        if not s.previous or s.previous < 0 then close("no handset target"); return end
        local default = invoke("0x92C93F43E72CA7D7","->i32")
        if not default or s.previous == default then close("ambiguous target"); return end
        local allocated = invoke("0x1C97BB4B57671734","i32,i32,i32,b->i32",690,1206,28,false)
        if not allocated or allocated < 0 or allocated == s.previous or allocated == default then close("allocation unavailable"); return end
        s.target = allocated
    end
    local observed = current(s.entity)
    if not vise.native.handle_valid(s.entity) or handset() ~= s.entity or (observed ~= s.previous and observed ~= s.target) then
        close("handset or target changed")
        return
    end
    if s.attached then selector_input(s) end
    if not draw(dt) then close("draw failed"); return end
    s.frames += 1
    if s.frames == 3 then
        local result = invoke("0x8322B5196D98C143","h,i32,i32->i32",s.entity,0,s.target)
        if result == nil then close("attach unavailable"); return end
        s.attached = true
        -- The native side turns this exact phone for landscape apps.
        vise.events.emit("fruitbridge.handset", {ref=(s.entity:gsub(".", function(c) return string.format("%02X", c:byte()) end))})
        announce()
        vise.log("FruitBridge: private handset target submitted " .. tostring(s.target))
    end
end)
vise.on_unload(function(reason)
    if reason ~= "shutdown" then
        endSelfie()
        close()
        if tile then phone.app_remove(tile) end
    end
end)
