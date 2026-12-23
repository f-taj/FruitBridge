-- FruitBridge application code: Copyright (c) 2026 ftaj, GPL-3.0-or-later.
-- Phone-folder lifecycle adapted from VISE, Copyright (c) 2026 letilav0 (MIT).
-- FruitBridge for Windows: draws the pictures of FruitBridge.asi on the in-game phone.
local Draw = require("ui_kit_draw")
local phone = vise.gameui.phone
local WIDTH, HEIGHT = 690, 1206
local homeActions = {
    0x911CB09E, 0x0DC15ADD, 0x6319DB71, 0x4403F97F, 0xB1DA5574, 0x05CA7C52,
    0xAD7FCC5B, 0x1AF81D9E, 0xA65EBAB4, 0x65F9EC5B, 0x82A9B758, 0xDEB34313,
    0x43DBF61F, 0x37933367, 0xC7B5340A,
}
local tile, icon, session, retry = nil, nil, nil, 0
local VERSION = "Windows preview 1"
local options = {
    {name="Physical Android", note="USB device", provider="physical"},
    {name="Virtual Android", note="Runs on this PC", provider="virtual"},
}
local selected = 1
local provider = nil -- Kept while the phone is stowed. Android goes on running.
local hints = {
    "Tab / D-pad up   Mode menu",
    "8   Toggle touch cursor",
    "Mouse   Left: touch, right: back, wheel: home",
    "3   Volume down     4   Volume up",
    "5 Previous   6 Play/pause   7 Next",
}
local mediaKeys = {["3"]="volume_down", ["4"]="volume_up", ["5"]="previous", ["6"]="play_pause", ["7"]="next"}
local function invoke(name, signature, ...)
    local ok, value = pcall(vise.native.call, name, signature, ...)
    if ok then return value end
    return nil
end

-- Buttons come from the game's own actions too: VISE does not see every pad the game reads.
-- "menu" lists only the D-pad action. The others may follow the stick, used to walk.
local buttons = {
    menu = {key="TAB", pad="DPAD_UP", actions={0x0DC15ADD}},
    up = {key="UP", pad="DPAD_UP", actions={0x911CB09E, 0x0DC15ADD, 0x6319DB71}},
    down = {key="DOWN", pad="DPAD_DOWN", actions={0x4403F97F, 0xB1DA5574, 0x05CA7C52}},
    accept = {key="ENTER", pad="A", actions={0x43DBF61F, 0x37933367, 0xC7B5340A}},
}
local reported = {}
local function readButtons(s)
    local pressed = {}
    for name, button in buttons do
        local source = if vise.input.is_down(button.key) then "keyboard" elseif vise.input.pad_is_down(button.pad) then "pad" else nil
        for i, action in button.actions do
            if source then break end
            if invoke("PAD::IS_CONTROL_PRESSED", "i32,u32->b", 0, action) == true then source = "game " .. i end
        end
        -- A button already held when the app opens must not choose anything.
        pressed[name] = source ~= nil and s.held[name] == false
        s.held[name] = source ~= nil
        if pressed[name] and not reported[name .. source] then
            reported[name .. source] = true
            vise.log("FruitBridge: " .. name .. " from " .. source)
        end
    end
    return pressed
end

local paper, ink, muted = {247,244,231,1}, {47,51,45,1}, {84,91,78,1}
-- The game reads the phone's screen as linear light: undo the sRGB curve.
local function tone(c, brightness)
    local out = {0, 0, 0, c[4]}
    for i = 1, 3 do
        local v = c[i] / 255 * brightness / 100
        out[i] = 255 * if v <= 0.04045 then v / 12.92 else ((v + 0.055) / 1.055) ^ 2.4
    end
    return out
end
local messages = {
    physical = {
        waiting = {"Waiting for your phone", "Connect it with USB, unlock it and", "allow USB debugging."},
        missing = {"Setup required", "A file is missing next to FruitBridge.asi.", "Install the whole package again."},
    },
    virtual = {
        waiting = {"Starting Android", "This takes about 20 seconds.", "The first time takes a minute."},
        missing = {"Setup required", "Virtual Android is not installed.", "See the installation guide."},
    },
}

vise.events.on("fruitbridge.status", function(p)
    if session and type(p) == "table" then
        session.state = p.state
        session.brightness = tonumber(p.brightness) or 75
        vise.log("FruitBridge: " .. tostring(p.state))
    end
end)
vise.events.on("fruitbridge.cursor", function(p)
    if session and session.showing and type(p) == "table" then session.cursor = if p.on == true then p else nil end
end)
-- What the mouse does in the game, off while it moves Android's cursor.
local mouseActions = {}
for _, name in {"INPUT_LOOK_LR", "INPUT_LOOK_UD", "INPUT_ATTACK", "INPUT_ATTACK2", "INPUT_AIM", "INPUT_SELECT_WEAPON", "INPUT_MELEE_ATTACK",
    "INPUT_VEH_ATTACK", "INPUT_VEH_AIM", "INPUT_VEH_PASSENGER_ATTACK", "INPUT_VEH_PASSENGER_AIM"} do
    table.insert(mouseActions, vise.joaat(name))
end
vise.events.on("fruitbridge.frame", function(p)
    local s = session
    if not s or not s.showing or type(p) ~= "table" then return end
    s.picture = {key=p.key, name=p.name, width=p.w, height=p.h}
    s.stats.pictures += 1
end)

local function newStats() return {time=0, pictures=0, ticks=0, long=0, tick=0} end
local function report(s)
    local n = s.stats
    vise.log(string.format("FruitBridge: %.1f pictures/s, game %.1f fps, worst frame %.0f ms, frames over 50 ms %d",
        n.pictures / n.time, n.ticks / n.time, n.tick, n.long))
    s.stats = newStats()
end

local function current(entity) return invoke("0x05DB53CE80F94EE6", "h,i32->i32", entity, 0) end
local function handset()
    local ped = invoke("PLAYER::PLAYER_PED_ID", "->h")
    if not ped or not vise.native.handle_valid(ped) then return end
    local model = invoke("MOBILE::_GET_MOBILE_PHONE_MODEL_FOR_PED", "h->u32", ped)
    if not model or model == 0 then return end
    for _, getter in {"ENTITY::_GET_ENTITY_ATTACHED_TO_PED_RIGHT_HAND", "ENTITY::_GET_ENTITY_ATTACHED_TO_PED_LEFT_HAND"} do
        local entity = invoke(getter, "h->h", ped)
        if entity and vise.native.handle_valid(entity) and invoke("ENTITY::GET_ENTITY_MODEL", "h->u32", entity) == model then return entity end
    end
end

local function close(reason)
    local s = session
    session = nil
    if not s then return end
    if s.showing then vise.events.emit("fruitbridge.screen.close", {}) end
    if s.stats.time > 1 then report(s) end
    if s.target then
        if s.attached and vise.native.handle_valid(s.entity) then
            local observed = current(s.entity)
            if observed == nil or ((observed == s.previous or observed == s.target)
                and invoke("0x8322B5196D98C143", "h,i32,i32->i32", s.entity, 0, s.previous) == nil) then
                vise.log("FruitBridge: restore unavailable; keeping the target")
                return
            end
        end
        invoke("0xB349B42239365CDF", "i32->", s.target)
    end
    vise.log("FruitBridge: closed (" .. (reason or "exit") .. ")")
end

local function show(s)
    s.showing, s.state, s.picture = true, "waiting", nil
    vise.events.emit("fruitbridge.screen.open", {provider=provider})
end
local function menu(s)
    s.showing, s.picture, s.cursor = false, nil, nil
    vise.events.emit("fruitbridge.screen.close", {})
end

local function drawMenu(w, brightness)
    local paper, ink, muted = tone(paper, brightness), tone(ink, brightness), tone(muted, brightness)
    local left, width = w * .08, w * .84
    Draw.rect(0, 0, w, 1080, paper)
    Draw.rect(left, 82, 44, 4, tone({196,96,76,1}, brightness))
    Draw.text("FruitBridge", left, 112, {size=48, face="bold", color=ink, max_width=width})
    for i, option in options do
        local y = 222 + (i - 1) * 126
        local on = i == selected
        Draw.round_rect(left, y, width, 110, 16, tone(if on then {178,204,170,1} else {228,226,213,1}, brightness))
        if on then Draw.rect(left + 12, y + 22, 5, 66, ink) end
        Draw.text(option.name, left + 30, y + 18, {size=33, face=if on then "bold" else nil, color=if option.provider then ink else muted, max_width=width - 50})
        Draw.text(option.note, left + 30, y + 65, {size=22, color=muted, max_width=width - 50})
    end
    Draw.text("Default controls", left, 520, {size=29, face="bold", color=ink, max_width=width})
    for i, line in hints do
        Draw.text(line, left, 532 + i * 48, {size=23, color=ink, max_width=width})
    end
    Draw.text("Vibe coded by ftaj", left, 962, {size=21, color=muted, max_width=width})
    Draw.text(VERSION, left, 994, {size=19, color=muted, max_width=width})
end

local function draw(s, dt)
    Draw.begin_frame(dt)
    Draw.set_screen(WIDTH, HEIGHT)
    local default = invoke("0x92C93F43E72CA7D7", "->i32")
    if Draw.backend() ~= "game" or not default or default < 0 then Draw.end_frame(); return false end
    local set = "0xD72A98A81AAF321E"
    local ok = pcall(function()
        vise.native.call(set, "i32->", s.target)
        local w = Draw.width()
        local p = s.picture
        if not s.showing then
            drawMenu(w, s.brightness)
        elseif s.state == "live" and p then
            Draw.image(p, 0, 0, w, 1080)
            local c = s.cursor
            if c then
                local x, y = c.x / p.width * w, c.y / p.height * 1080
                local r = if c.down then 15 else 11
                Draw.round_rect(x - r - 3, y - r - 3, r * 2 + 6, r * 2 + 6, r + 3, {0,0,0,.8})
                Draw.round_rect(x - r, y - r, r * 2, r * 2, r, if c.down then tone({255,205,60,1}, 100) else {200,200,200,.85})
            end
        else
            local text = messages[provider][s.state] or messages[provider].waiting
            local left, width = w * .08, w * .84
            local paper, ink, muted = tone(paper, s.brightness), tone(ink, s.brightness), tone(muted, s.brightness)
            Draw.rect(0, 0, w, 1080, paper)
            Draw.text("FruitBridge", left, 105, {size=32, face="bold", color=ink, max_width=width})
            Draw.text(text[1], left, 340, {size=37, face="bold", color=ink, max_width=width})
            Draw.text(text[2], left, 419, {size=23, color=muted, max_width=width})
            Draw.text(text[3], left, 455, {size=23, color=muted, max_width=width})
            Draw.text("Tab / D-pad up   Mode menu", left, 960, {size=22, color=muted, max_width=width})
        end
    end)
    vise.native.call(set, "i32->", default)
    Draw.end_frame()
    return ok
end

vise.on_tick(function(dt)
    if not vise.native.available() or not vise.gameui.available() then return end
    local flags = invoke("0x720E1FEEB8C2F549", "->i32")
    if flags == nil or flags > 0 then
        if session then close("pause menu") end
        return
    end
    if not tile then
        retry -= dt
        if retry > 0 then return end
        retry = 2
        icon = icon or vise.gameui.picture_load("lib/fruitbridge-icon.png", "fruitbridge_windows_icon")
        if icon then tile = phone.app_add("fruitbridge", "FruitBridge", icon) end
        if tile then vise.log("FruitBridge: phone tile registered") end
        return
    end
    if provider then
        for key, name in mediaKeys do
            if vise.input.just_pressed(key) then vise.events.emit("fruitbridge.media", {key=name}) end
        end
    end
    local opened = phone.app_poll(tile)
    if opened and opened > 0 and not session then
        session = {elapsed=0, frames=0, state="waiting", brightness=75, stats=newStats(), showing=false, held={}}
        if provider then show(session) end
        vise.log("FruitBridge: opened")
    end
    local s = session
    if not s then return end
    if not phone.is_open() then close("phone closed"); return end
    if vise.input.is_key_down(0x08) or vise.input.is_key_down(0x1B) or vise.input.pad_is_down("B") then close(); return end
    local pressed = readButtons(s) -- Before the phone's actions are turned off for this frame.
    for _, action in homeActions do
        Draw.native_call("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b->", 0, action, false)
    end
    if s.cursor then
        for _, action in mouseActions do
            Draw.native_call("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b->", 0, action, false)
        end
    end
    if s.attached and s.showing then
        if pressed.menu then
            menu(s)
        elseif vise.input.just_pressed("8") then
            vise.events.emit("fruitbridge.touch.toggle", {})
        end
    elseif s.attached then
        if pressed.up then selected = math.max(selected - 1, 1)
        elseif pressed.down then selected = math.min(selected + 1, #options)
        elseif pressed.accept and options[selected].provider then
            provider = options[selected].provider
            show(s)
        end
    end
    s.elapsed += dt
    if not s.target then
        s.entity = handset()
        if not s.entity then
            if s.elapsed > 2 then close("no handset") end
            return
        end
        s.previous = current(s.entity)
        local default = invoke("0x92C93F43E72CA7D7", "->i32")
        if not s.previous or s.previous < 0 or not default or s.previous == default then close("no handset target"); return end
        local allocated = invoke("0x1C97BB4B57671734", "i32,i32,i32,b->i32", WIDTH, HEIGHT, 28, false)
        if not allocated or allocated < 0 or allocated == s.previous or allocated == default then close("no private target"); return end
        s.target = allocated
    end
    local observed = current(s.entity)
    if not vise.native.handle_valid(s.entity) or handset() ~= s.entity or (observed ~= s.previous and observed ~= s.target) then
        close("handset changed")
        return
    end
    if not draw(s, dt) then close("draw failed"); return end
    s.frames += 1
    if s.frames == 3 then
        if invoke("0x8322B5196D98C143", "h,i32,i32->i32", s.entity, 0, s.target) == nil then close("attach unavailable"); return end
        s.attached = true
        vise.log("FruitBridge: on the handset")
    end
    local n = s.stats
    n.time += dt; n.ticks += 1
    n.tick = math.max(n.tick, dt * 1000)
    if dt > 0.05 then n.long += 1 end
    if n.time >= 5 then report(s) end
end)
vise.on_unload(function(reason)
    if reason ~= "shutdown" then
        close("unload")
        if tile then phone.app_remove(tile) end
    end
end)
