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
-- PengVIn paints Android itself, over the screen that shows these in the middle.
local markColors = {{250,10,10,1}, {10,250,10,1}, {10,10,250,1}, {250,250,10,1}, {10,250,250,1}, {250,10,250,1}, {130,130,130,1}}
local tile, icon, session, retry = nil, nil, nil, 0
local VERSION = "0.3.2"
local options = {
    {name="Physical Android", note="USB or Wi-Fi", provider="physical"},
    {name="Virtual Android", note="Runs on this PC", provider="virtual"},
}
local selected = 1
-- The PC's microphones, where the mod can list them. Picked: 0 if it is not connected.
local mics = {picked=1}
vise.events.on("fruitbridge.microphones.list", function(p)
    if type(p) ~= "table" or type(p.s) ~= "string" then return end
    if not options[3] then options[3] = {name="Microphone", microphones=true} end
    mics = {picked=tonumber(p.picked) or 0}
    for text in string.gmatch(p.s, "[^\n]+") do table.insert(mics, text) end
end)
local provider = nil -- Kept while the phone is stowed. Android goes on running.
-- The usual keys. Where the player can change them, the mod tells which ones they are
-- and when one is pressed: see "fruitbridge.keys". The script then reads none itself.
local keys = {menu="Tab / D-pad up", large="F12", touch="8", rotate="9", microphone="F5",
    volume_down="3", volume_up="4", previous="5", play_pause="6", next="7", answer="PAGEUP", decline="PAGEDOWN"}
local mediaKeys = {"volume_down", "volume_up", "previous", "play_pause", "next"}
local told = nil -- Those the mod has told about since the last frame.
local hints
local function writeHints()
    local k = keys
    hints = {
        k.menu .. "   Mode menu",
        k.touch .. "   Touch cursor     " .. k.rotate .. "   Rotate Android",
        k.large .. "   Large window, plays with your controls",
        "Mouse   Left: touch, right: back, wheel: home",
        k.volume_down .. "   Volume down     " .. k.volume_up .. "   Volume up",
        k.previous .. " Previous   " .. k.play_pause .. " Play/pause   " .. k.next .. " Next",
        k.microphone .. "   Microphone     Ctrl+V   Paste from the PC",
        k.answer .. "   Answer, open message",
    }
end
writeHints()
local bound = {} -- The same keys in numbers, and those of the controller.
vise.events.on("fruitbridge.keys", function(p)
    if type(p) ~= "table" or type(p.s) ~= "string" then return end
    told = told or {}
    if p.s == keys.all then return end
    keys.all = p.s
    bound = {}
    for name, key, held, buttons in string.gmatch(p.s, "([%w_]+)#=(%d+):(%d+):(%d+)") do
        bound[name] = {key=tonumber(key), held=tonumber(held), buttons=tonumber(buttons)}
    end
    for name, key in string.gmatch(p.s, "([%w_]+)=([^\n]*)") do keys[name] = if key == "" then "-" else key end
    writeHints()
end)
vise.events.on("fruitbridge.key", function(p)
    if type(p) == "table" and type(p.s) == "string" then
        told = told or {}
        told[p.s] = true
    end
end)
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
    leave = {key="TAB", pad="Y", actions={}}, -- The list of microphones.
}
local reported = {}
-- Some ports turn numbers of the keyboard into a controller's D-pad: 1 is up in LarpCity.
local function numberDown()
    for i = 0, 9 do
        if vise.input.is_key_down(0x30 + i) or vise.input.is_key_down(0x60 + i) then return true end
    end
    return false
end
-- And the rest of the keyboard into its other buttons and its left stick: whether a key or a mouse button is down.
local function keyboardDown()
    for key = 1, 254 do
        if (key < 195 or key > 218) and vise.input.is_key_down(key) then return true end -- Those are a controller's own.
    end
    return false
end
local function readButtons(s)
    local pressed = {}
    local number = numberDown()
    for name, button in buttons do
        -- Where the mod tells about the keys, it does so for this one.
        local source = if vise.input.is_down(button.key) and not (told and name == "menu") then "keyboard" elseif vise.input.pad_is_down(button.pad) then "pad" else nil
        for i, action in button.actions do
            if source then break end
            if invoke("PAD::IS_CONTROL_PRESSED", "i32,u32->b", 0, action) == true then source = "game " .. i end
        end
        -- Some ports turn the keyboard's arrows into a controller's.
        if name == "menu" and source ~= "keyboard" and vise.input.is_down("UP") then source = nil end
        -- A button already held when the app opens must not choose anything.
        -- Nor one that comes from a number: it counts again once it was up.
        pressed[name] = source ~= nil and s.held[name] == false and (source == "keyboard" or not number)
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
local oldVise = {"VISE is too old", "FruitBridge needs a newer VISE.", "Update it and start the game again."}
local messages = {
    physical = {
        waiting = {"Waiting for your phone", "Connect it with USB and unlock it,", "or press Enter to use Wi-Fi."},
        missing = {"Setup required", "The phone's tools are not installed.", "See the installation guide."},
    },
    virtual = {
        waiting = {"Starting Android", "This takes about 20 seconds.", "The first time takes a minute."},
        missing = {"Setup required", "Virtual Android is not installed.", "See the installation guide."},
        failed = {"Android did not start", "See virtual.log and emulator.log.", "Choose it again to try once more."},
    },
}

vise.events.on("fruitbridge.status", function(p)
    if session and type(p) == "table" then
        session.state = p.state
        session.brightness = tonumber(p.brightness) or 75
        -- Android's quarter turns, where the mod can tell. Beside: in a small window, as the 3D phone does not turn.
        session.turn, session.beside = tonumber(p.turn) or 0, p.beside == true
        vise.log("FruitBridge: " .. tostring(p.state))
    end
end)
-- Getting into a car while Android is heard turns the car's radio off. Only once:
-- the player can turn it on again.
local loud, car = false, {next=0}
vise.events.on("fruitbridge.loud", function(p) loud = type(p) == "table" and p.on == true end)
local function updateCar(dt)
    car.next -= dt
    if car.next > 0 then return end
    car.next = .2
    local ped = invoke("PLAYER::PLAYER_PED_ID", "->h")
    local now = ped and vise.native.handle_valid(ped) and invoke("PED::GET_VEHICLE_PED_IS_USING", "h,b->h", ped, false) or nil
    if now and not vise.native.handle_valid(now) then now = nil end
    if now ~= car.now then
        car.now, car.wait = now, if now then 2 else nil
    elseif car.wait then
        car.wait -= 1
        if car.wait == 0 then
            car.wait = nil
            if loud then
                invoke("0xE762788D92177600", "h,b->b", now, true)
                vise.log("FruitBridge: car radio off, Android is playing")
            end
        end
    end
end
vise.events.on("fruitbridge.cursor", function(p)
    if session and session.showing and type(p) == "table" then session.cursor = if p.on == true then p else nil end
end)
vise.events.on("fruitbridge.large", function(p)
    if not session then return end
    session.large = type(p) == "table" and p.on == true
    session.pad, session.sticks = nil, 0
    -- What is still held was meant for Android: wait until it is let go.
    session.leaving = not session.large
end)
-- What the mouse does in the game, off while it moves Android's cursor.
local mouseActions = {}
for _, name in {"INPUT_LOOK_LR", "INPUT_LOOK_UD", "INPUT_ATTACK", "INPUT_ATTACK2", "INPUT_AIM", "INPUT_SELECT_WEAPON", "INPUT_MELEE_ATTACK",
    "INPUT_VEH_ATTACK", "INPUT_VEH_AIM", "INPUT_VEH_PASSENGER_ATTACK", "INPUT_VEH_PASSENGER_AIM"} do
    table.insert(mouseActions, vise.joaat(name))
end
-- In the large window the controller belongs to Android too.
local padActions = {}
for _, name in {"MOVE_LR", "MOVE_UD", "MOVE_UP_ONLY", "MOVE_DOWN_ONLY", "MOVE_LEFT_ONLY", "MOVE_RIGHT_ONLY", "SPRINT", "JUMP", "ENTER",
    "COVER", "DUCK", "RELOAD", "CONTEXT", "CONTEXT_A", "CONTEXT_Y", "SPECIAL_ABILITY", "OPEN_WHEEL_MENU", "CHARACTER_WHEEL", "HUD_SPECIAL",
    "PHONE", "NEXT_CAMERA", "LOOK_BEHIND", "MELEE_ATTACK_LIGHT", "MELEE_ATTACK_HEAVY", "CELLPHONE_CANCEL",
    "GAME_MENU_UP", "GAME_MENU_DOWN", "GAME_MENU_LEFT", "GAME_MENU_RIGHT", "GAME_MENU_ACCEPT", "GAME_MENU_CANCEL", "GAME_MENU_OPTION",
    "GAME_MENU_TAB_LEFT", "GAME_MENU_TAB_RIGHT", "FRONTEND_UP", "FRONTEND_DOWN", "FRONTEND_LEFT", "FRONTEND_RIGHT", "FRONTEND_ACCEPT",
    "FRONTEND_CANCEL", "FRONTEND_X", "FRONTEND_Y", "FRONTEND_PAUSE", "FRONTEND_PAUSE_ALTERNATE", "VEH_MOVE_LR", "VEH_MOVE_UD",
    "VEH_ACCELERATE", "VEH_BRAKE", "VEH_HANDBRAKE", "VEH_EXIT", "VEH_HORN"} do
    table.insert(padActions, vise.joaat("INPUT_" .. name))
end
-- By bit, as the receiver knows them.
local padButtons = {"A", "B", "X", "Y", "LB", "RB", "BACK", "START", "GUIDE", "LS", "RS", "DPAD_UP", "DPAD_DOWN", "DPAD_LEFT", "DPAD_RIGHT"}
local function sendPad(s, dt)
    if not vise.input.pad_connected() then return end
    local bits = 0
    for i, name in padButtons do
        if vise.input.pad_is_down(name) then bits += 2 ^ (i - 1) end
    end
    local function stick(name, sign) return math.round(vise.input.pad_axis(name) * sign * 32767) end
    local function trigger(name) return math.round(vise.input.pad_axis(name) * 255) end
    local state = string.format("%d,%d,%d,%d,%d,%d,%d", bits, stick("LX", 1), stick("LY", -1), stick("RX", 1), stick("RY", -1),
        trigger("LT"), trigger("RT"))
    if state ~= (s.pad or "0,0,0,0,0,0,0") then vise.events.emit("fruitbridge.pad", {s=state}) end
    s.pad = state
    -- Both sticks for four seconds: out. Long enough not to happen in a game.
    s.sticks = if vise.input.pad_is_down("LS") and vise.input.pad_is_down("RS") then (s.sticks or 0) + dt else 0
    if s.sticks >= 4 then
        s.sticks = 0
        vise.events.emit("fruitbridge.large.toggle", {})
    end
end
vise.events.on("fruitbridge.frame", function(p)
    local s = session
    if not s or not s.showing or type(p) ~= "table" then return end
    -- Without a key the mod paints it, not this script.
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

-- Texts travel in hexadecimal to the plugin and back: nothing to escape.
local function send(what, text)
    vise.events.emit("fruitbridge.text", {s=what .. string.gsub(text, ".", function(c) return string.format("%02x", string.byte(c)) end)})
end
-- What the game's own phone gets from other scripts, Virtual Android gets too.
local mirrored = {} -- The game has shown these already.
local paused = nil
vise.events.on("vise.phone.sms_received", function(p)
    if provider ~= "virtual" or type(p) ~= "table" or type(p.body) ~= "string" then return end
    mirrored[p.body] = 20
    send("1", tostring(p.name or "") .. "\n" .. p.body)
end)
vise.events.on("vise.phone.call_started", function(p)
    if provider ~= "virtual" or type(p) ~= "table" or p.direction ~= "in" then return end
    mirrored["Incoming call"] = 20
    send("2", tostring(p.name or ""))
end)
vise.events.on("vise.phone.call_ended", function(p)
    if provider == "virtual" and type(p) == "table" and p.direction == "in" then send("3", "") end
end)
local function plain(hex) return (string.gsub(hex, "%x%x", function(pair) return string.char(tonumber(pair, 16)) end)) end
-- The cards of notifications and calls, newest first. FruitBridge draws them itself:
-- the game's own cards have no place for a key. Their look follows vice-real-phone by bwcon.
local cards = {}
local ring = nil -- The call that rings.
local noted = 99 -- Seconds since the last notification: its key opens it for a while.
local function hasCards() return #cards > 0 or (ring and ring.shown) end
local letters = nil -- What the game's font can draw. It lacks many letters with an accent.
-- For a text with one of those: Noto Sans, a picture that assets/letters.py makes, with the widths of its letters.
local own = {picture=nil, at={}, count=0, ranges={{33,126}, {161,383}, {0x218,0x21B}, {0x386,0x3CE}, {0x401,0x45F}, {0x490,0x491}, {0x1EA0,0x1EF9}, {0x2013,0x2026}, {0x20AC,0x20AC}, {0x2116,0x2116}, {0x2122,0x2122}},
    plain="16>;EA022;;1315;;;;;;;;;;11;;;7G>>>A;:AA42=:GBC=C=;;A=H<;;353;72;=8=;4==11:1H====685=:C::85;5;1;;;;;9<D4:;(D97;442=>1045:BCC7>>>>>>F>;;;;4444ABCCCCC;CAAAA;=>;;;;;;F8;;;;1111=======;=====:=:>;>;>;>8>8>8>8A=A=;;;;;;;;;;A=A=A=A=A=A=4141414141=:21=:::1:1:1:2:1B=B=B=@B=C=C=C=HH=6=6=6;8;8;8;8;5;5;5A=A=A=A=A=A=HC;:;;8;8;83;8;5@1AG:<G<CE4>>9>;;AC4==GB=CA=<;;;E<DA4;=8=4<==:<88=<4::=:9=?<9=9<A<BC4<=<C;A:>;222JKA=B=A>=>:A;G<BB>@GABA=>;=D<A?KK@E=>J>;<;7=;B9==:<B=<==98:A:=<GG=B;9C<;;=798111EF=:=:=:7>;>;>;>;>;>;>;>;>;>;>;>;;;;;;;;;;;;;;;;;4141C=C=C=C=C=C=C=C=C=C=C=C=A=A=C?C?C?C?C?;:;:;:;:9JJ;6..1.557599559:C;KB",
    condensed="18>;FA133:;2316;;;;;;;;;;12;;;8G??>A;:AB53>;HCC=C>;;B>I>=<363;64<=9=<5=>22<2I>===796>;E;;95;5;2;;;;;9<D5<;(D96;554>>1155<DED8??????H>;;;;5555ACCCCCC;CBBBB==?<<<<<<G9<<<<2222=>=====;=>>>>;=;?<?<?<>9>9>9>9A=A>;<;<;<;<;<A=A=A=A=B>B>5252525252@<32><<;2;2;2;4;2C>C>C>BC>C=C=C=II>7>7>7;9;9;9;9;6;6;6B>B>B>B>B>B>IE=;=<9<9<95;9;6B1BI=<H<FG5??:?;<BC5>>HC=CB=<<;=F>EA5=>9>5=>=;=98>=5<;?;:=A=9>:=C=DE5===E;B;>;333KLB?C>B?>>;B;I<CC?AHBBB=>;>F>B@LLAG>>J?<=<8=<E9??<=D>=>=:9;C;>=HH>D<:E<<<>8:9222FG><?;>;9?<?<?<?<?<?<?<?<?<?<?<?<;<;<;<;<;<;<;<;<5252C=C=C=C=C=C=C=D?D?D?D?D?B>B>EAEAEAEAEA=;=;=;=;9JJ;6//1/66969:559;E;KB"}
for _, range in own.ranges do
    for code = range[1], range[2] do own.at[code] = own.count; own.count += 1 end
end
local function lettersOf(text)
    local list = {}
    for letter in string.gmatch(text, "[%z\1-\127\192-\255][\128-\191]*") do -- VISE has no utf8 library.
        local code = string.byte(letter)
        if code >= 192 then
            code = code % (if code >= 240 then 8 elseif code >= 224 then 16 else 32)
            for i = 2, #letter do code = code * 64 + string.byte(letter, i) % 64 end
        end
        table.insert(list, {code=code, text=letter})
    end
    return list
end
local function lacking(list)
    if own.picture then
        for _, l in list do
            -- Not known yet: the game's font has at least these.
            if l.code ~= 32 and not (if letters then letters[l.code] else l.code < 127) then return true end
        end
    end
    return false
end
-- Draws a text of a card, or only measures it without `x`. Returns its width.
local function write(text, size, face, x, y, color, room)
    local list = lettersOf(text)
    if not lacking(list) then
        if x then Draw.text(text, x, y, {size=size, face=face, color=color, max_width=room}) end
        return Draw.measure(text, size, face)
    end
    for i = #list, 1, -1 do -- What only the game's font has is left out next to letters that only ours has.
        if list[i].code ~= 32 and not own.at[list[i].code] then table.remove(list, i) end
    end
    local widths, title = own[face], face == "condensed"
    local scale = size / 34 * (if title then .84 else .92)
    local squeeze = if title then scale * .86 else scale
    local function advance(l) return (if l.code == 32 then 9 else string.byte(widths, own.at[l.code] + 1) - 40) * squeeze end
    local total = 0
    for _, l in list do total += advance(l) end
    if not x then return total end
    if room and total > room then
        local dots = {code=0x2026}
        while #list > 0 and total + advance(dots) > room do total -= advance(table.remove(list)) end
        table.insert(list, dots)
    end
    local rows = math.ceil(own.count / 34)
    local high = rows * 2
    for _, l in list do
        if l.code ~= 32 then
            local i = own.at[l.code]
            local column, row = i % 34, i // 34 + (if title then rows else 0)
            Draw.image(own.picture, x - 5 * squeeze, y + size * (if title then .92 else .93) - 41 * scale, 50 * squeeze, 54 * scale, color,
                {column / 34, row / high, (column + 1) / 34, (row + 1) / high})
        end
        x += advance(l)
    end
    return total
end
-- It is large and takes some 40 ms: when the game starts, never when a message comes.
local function loadLetters()
    if own.asked then return end
    own.asked = true
    local ok, key = pcall(vise.gameui.picture_load, "lib/fruitbridge-letters.png", "fruitbridge_letters")
    if ok and key then own.picture = {key=key, name="fruitbridge_letters"} end
end
-- The text without what the font lacks, such as emoji, and how much of it that was.
local function readable(text)
    if not letters then
        local ok, atlas = pcall(function() return vise.gameui.game_atlas() end)
        if ok and type(atlas) == "table" and type(atlas.fonts) == "table" then
            letters = {}
            for _, font in atlas.fonts do
                for i = 1, #font.glyphs, 7 do letters[font.glyphs[i]] = true end
            end
        end
    end
    local kept, all, lost = {}, 0, 0
    for _, l in lettersOf((string.gsub(text, "%s+", " "))) do
        all += 1
        if l.code == 32 or (letters and letters[l.code]) or (own.picture and own.at[l.code]) or (not letters and l.code > 32 and l.code < 127) then
            table.insert(kept, l.text)
        else
            lost += 1
        end
    end
    return (string.gsub(table.concat(kept), "^%s+", "")), if all > 0 then lost / all else 0
end
local function card(title, body, hint)
    if title == "" then title = "Android" end
    local head, lostHead = readable(title)
    local text, lostText = readable(body)
    if Draw.backend() ~= "overlay" and lostHead < .4 and lostText < .4 and head ~= "" then
        table.insert(cards, 1, {title=head, body=text, age=0, left=7})
        cards[3] = nil
        return
    end
    -- Another alphabet: the game's own card can show it.
    if #body > 120 then
        local cut = 117
        -- Never in the middle of a letter with an accent.
        while cut > 0 and bit32.band(string.byte(body, cut + 1), 0xC0) == 0x80 do cut -= 1 end
        body = string.sub(body, 1, cut) .. "..."
    end
    if hint then body = "[" .. hint .. "] " .. body end
    local shown, why = vise.gameui.notice("card", title, body, icon or nil, 6)
    if not shown then vise.log("FruitBridge: notice refused: " .. tostring(why)) end -- Never the text itself.
end
-- Only a mod that tells about its keys knows these two.
local function named(name) return if keys.all and keys[name] ~= "-" and string.find(keys.all, name .. "=", 1, true) then keys[name] else nil end
vise.events.on("fruitbridge.note", function(p)
    if type(p) ~= "table" or type(p.s) ~= "string" or (session and session.showing) then return end
    local title, body = string.match(plain(p.s), "^([^\n]*)\n(.*)$")
    if not title or mirrored[body] then return end
    noted = 0
    card(title, body, named("answer"))
end)
-- A call in Android. It is told again and again while it rings, and once more without
-- a text when it is over. The phone itself can be answered from here, an app only opened.
vise.events.on("fruitbridge.ring", function(p)
    if type(p) ~= "table" or type(p.s) ~= "string" then return end
    local kind, title, body = string.match(plain(p.s), "^([pa])([^\n]*)\n(.*)$")
    if not kind then ring = nil; return end
    ring = ring or {card=0, hidden=0}
    ring.phone, ring.title, ring.body, ring.age = kind == "p", title, body, 0
end)
local function updateRing(dt)
    local r = ring
    if not r then return end
    r.age += dt
    r.card -= dt
    r.hidden -= dt
    if r.age > 5 then ring = nil; return end
    -- The game's own phone rings for this one already.
    if r.hidden > 0 or mirrored[r.body] or (session and session.showing) then r.shown = nil; return end
    if r.shown then
        r.shown.age += dt
        return
    end
    local head, lost = readable(r.title)
    if lost < .4 and head ~= "" then
        r.shown = {title=head, body=readable(r.body), age=0, left=9, call=r.phone}
    elseif r.card <= 0 then
        r.card = 7
        card(r.title, r.body, named("answer"))
    end
end
-- Takes out the game's phone as its own key does, and opens FruitBridge on it.
local raise = nil
local function updateRaise(dt)
    local r = raise
    if not r then return end
    r.left -= dt
    if session or r.left <= 0 or not phone.open_app then
        if not session then vise.log("FruitBridge: the phone did not come out") end
        raise = nil
    elseif phone.is_open() then
        r.wait -= dt
        if r.wait <= 0 then
            r.wait = .2
            phone.open_app(tile) -- Refused until the phone's own screen is there.
        end
    else
        -- The game films an idle player from other cameras, and no phone comes out then.
        -- The start of a step ends that. Then a moment later the phone's key.
        if invoke("CAMERA::IS_CINEMATIC_IDLE_CAM_RENDERING", "->b") == true then
            invoke("PAD::SET_CONTROL_VALUE_NEXT_FRAME", "i32,u32,f32->b", 0, 0x4D8FB4C1, .4)
            r.press = -.7
        end
        r.press -= dt
        if r.press > 0 then
            invoke("PAD::SET_CONTROL_VALUE_NEXT_FRAME", "i32,u32,f32->b", 0, 0x4CF871D0, 1)
        elseif r.press < -1 then
            r.press = .12
        end
    end
end
-- PengVIn's home screen for a phone on its side does not open the apps of scripts. The mod
-- says which tile is chosen there: 0 while that screen does not take the player's keys. It
-- keeps Enter on ours from PengVIn. A controller's A it cannot keep.
local aside = {tile=0, held=true}
local function raiseAside()
    if not session and phone.is_open() then raise = {left=2, press=0, wait=0} end
end
vise.events.on("fruitbridge.aside", function(p)
    if type(p) == "table" then aside.tile = tonumber(p.s) or 0 end
end)
vise.events.on("fruitbridge.aside.open", raiseAside)
local function updateAside()
    local down = vise.input.pad_is_down("A")
    if down and not aside.held and tile and aside.tile == tile then raiseAside() end
    aside.held = down
end
local function answer(what)
    noted = 99
    vise.events.emit("fruitbridge.answer", {s=what})
    if ring then ring.hidden = 3 end -- It comes back if the call still rings then.
    if what == "open" then cards = {} end
    if what == "open" and not session then raise = {left=5, press=.12, wait=0} end
end

-- Where the mod leaves the controller to the script: L1 with the D-pad's right opens or answers,
-- with its left declines. Only while there is something to do. The game gets them a moment later then,
-- so that its wheel of weapons does not open for this, but still does for who holds L1.
local shoulder = {held={}, actions={}, time=0}
for _, name in {"OPEN_WHEEL_MENU", "SELECT_WEAPON", "CHARACTER_WHEEL", "HUD_SPECIAL", "GAME_MENU_LEFT", "GAME_MENU_RIGHT", "FRONTEND_LEFT",
    "FRONTEND_RIGHT"} do
    table.insert(shoulder.actions, vise.joaat("INPUT_" .. name))
end
for _, action in homeActions do table.insert(shoulder.actions, action) end
function shoulder.read(dt)
    noted += dt
    if keys.buttons ~= "script" then return nil end
    local open = ring ~= nil or (noted < 8 and not (session and session.showing))
    local down = vise.input.pad_is_down("LB")
    shoulder.time = if down then shoulder.time + dt else 0
    local result = nil
    for button, what in {DPAD_RIGHT="answer", DPAD_LEFT="decline"} do
        local both = down and vise.input.pad_is_down(button)
        if both and not shoulder.held[button] and open and (what == "answer" or (ring and ring.phone)) then
            result = what
            shoulder.time = -math.huge -- Until L1 is let go.
        end
        shoulder.held[button] = both
    end
    if down and (shoulder.time < 0 or (open and shoulder.time < .4 and not keyboardDown())) then
        for _, action in shoulder.actions do Draw.native_call("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b->", 0, action, false) end
    end
    return result
end

-- Pairing a phone over Wi-Fi: the player types the six digits that it shows.
local pairSteps = {["1"]="Pairing...", ["2"]="Paired. Connecting...", ["3"]="Not accepted. Look at the code again.",
    ["4"]="No phone found. Is its code still shown?"}
vise.events.on("fruitbridge.paired", function(p)
    local pairing = session and session.pairing
    if not pairing or type(p) ~= "table" then return end
    pairing.step = tostring(p.s)
    if pairing.step == "3" or pairing.step == "4" then pairing.digits = "" end
end)
local digitKeys = {0x08}
for i = 0, 9 do table.insert(digitKeys, 0x30 + i); table.insert(digitKeys, 0x60 + i) end
local function newPairing()
    local p = {digits="", next=0, held={}}
    for _, key in digitKeys do p.held[key] = true end -- Until it is seen up.
    return p
end
local function updatePairing(p, pressed)
    local digit = nil
    local busy = p.step == "1" or p.step == "2" -- The code is on its way: it stays as it is.
    for _, key in digitKeys do
        local down = vise.input.is_key_down(key)
        if down and not p.held[key] then
            if key ~= 0x08 then digit = key % 16 elseif not busy then p.digits = string.sub(p.digits, 1, -2) end
        end
        p.held[key] = down
    end
    if busy then return end
    -- With a controller: down changes the digit, A takes it.
    if pressed.down then p.next = (p.next + 1) % 10 elseif pressed.up then p.next = (p.next + 9) % 10 end
    if pressed.accept then digit = p.next end
    if digit and #p.digits < 6 then
        p.digits ..= tostring(digit)
        p.next, p.step = 0, nil
        if #p.digits == 6 then
            p.step = "1"
            vise.events.emit("fruitbridge.pair", {s=p.digits})
        end
    end
end

-- What Android's apps use now: the camera (1 back, 2 front) and the microphone.
-- The receiver repeats it, so nothing stays on without one.
local live = {lens=0, mic=0, age=0}
vise.events.on("fruitbridge.live", function(p)
    if type(p) ~= "table" then return end
    live.lens, live.mic, live.age = tonumber(p.lens) or 0, tonumber(p.mic) or 0, 0
end)

-- ---- The game's camera while an app films. Only the game's own functions.
local function vector(name, signature, ...)
    local ok, x, y, z = pcall(vise.native.call, name, signature, ...)
    if ok and type(x) == "number" and type(y) == "number" and type(z) == "number" then return x, y, z end
    return nil
end
local function facePosition(ped)
    for _, name in {"SKEL_Head", "FACIAL_L_EyelidUpper", "FACIAL_L_LipCorner"} do
        local hash = vise.joaat(string.lower(name))
        if hash >= 0x80000000 then hash -= 0x100000000 end
        local bone = invoke("ENTITY::GET_ENTITY_BONE_INDEX_BY_NAME", "h,i32->i32", ped, hash)
        if bone and bone >= 0 then
            local x, y, z = vector("ENTITY::GET_WORLD_POSITION_OF_ENTITY_BONE", "h,i32->v3", ped, bone)
            if x and (x ~= 0 or y ~= 0) then return x, y, z + (if name == "SKEL_Head" then .06 else 0) end
        end
    end
    return vector("ENTITY::GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS", "h,v3->v3", ped, 0, 0, .68)
end
-- Holding the phone makes the character look down at it. For the front camera, ask
-- the game to turn the eyes and head to the lens. The point follows the character.
local function lookAtLens(film, ped, right, ahead, up)
    local look = film.look
    if look and math.abs(look.right-right) + math.abs(look.ahead-ahead) + math.abs(look.up-up) < .06 then return end
    local target = buffer.create(0x80)
    buffer.writef32(target, 0x00, right)
    buffer.writef32(target, 0x04, ahead)
    buffer.writef32(target, 0x08, up)
    buffer.writestring(target, 0x10, ped)
    buffer.writei32(target, 0x20, -1) -- No bone: the whole character is the origin.
    buffer.writei32(target, 0x2C, -1) -- Until cleared.
    -- The game's own default limits. Anything else selects another code path.
    for offset, value in {[0x34]=1, [0x38]=1, [0x3C]=1, [0x44]=3, [0x48]=2, [0x4C]=2, [0x5C]=3, [0x60]=2, [0x64]=3, [0x68]=3} do
        buffer.writei32(target, offset, value)
    end
    local ok, problem = pcall(vise.native.call, "TASK::TASK_LOOK_AT_ENTITY", "h,buf,u64,i32,b,i32->", ped, target, 0, 71, false, 0)
    if not ok and not look then vise.log("FruitBridge: gaze unavailable: " .. tostring(problem)) end
    film.look = {right=right, ahead=ahead, up=up}
end
local film = nil
local function endFilm()
    local f = film
    film = nil
    if not f then return end
    if f.lens == 1 then vise.events.emit("fruitbridge.around", {s="0"}) end
    if f.look and vise.native.handle_valid(f.ped) then invoke("TASK::TASK_CLEAR_LOOK_AT", "h->", f.ped) end
    if f.hidden and vise.native.handle_valid(f.hidden) then invoke("ENTITY::SET_ENTITY_VISIBLE", "h,b->", f.hidden, true) end
    if f.cam then
        invoke("CAMERA::RENDER_SCRIPT_CAMS", "b,b,i32,b,b,i32->", false, false, 0, true, false, 0)
        invoke("CAMERA::SET_CAM_ACTIVE", "i32,b->", f.cam, false)
        invoke("CAMERA::DESTROY_CAM", "i32,b->", f.cam, false)
    end
    vise.log("FruitBridge: camera closed")
end
-- Android stands at the right edge meanwhile. The receiver films the rest: both
-- must agree on this shape (`crop` in meeting.rs).
local function filmPlace(w, h)
    local height = h * .84
    return w - height * 576 / 1024 - h * .012, h * .08, height * 576 / 1024, height
end
local function filmShift(w, h, wide)
    local free = w - h * .84 * 576 / 1024 - h * .02
    local across = math.min(free, if wide then h * 4 / 3 else h * 3 / 4)
    local x = math.min((w - across) / 2, free - across)
    return (w / 2 - (x + across / 2)) / (h / 2)
end
-- With the phone out the game does not look around: the way of the mouse comes from
-- the plugin, and only while an app uses a camera.
local mouse = {x=0, y=0}
vise.events.on("fruitbridge.look", function(p)
    if type(p) ~= "table" then return end
    mouse.x += math.clamp(tonumber(p.x) or 0, -400, 400)
    mouse.y += math.clamp(tonumber(p.y) or 0, -400, 400)
end)
-- To the right and down, in radians. The right stick does it too, unless it is Android's.
local function turned(s, dt)
    local x, y = mouse.x * .0022, mouse.y * .0022
    mouse.x, mouse.y = 0, 0
    if not s.large and vise.input.pad_connected() then
        x += vise.input.pad_axis("RX") * dt * 2
        y -= vise.input.pad_axis("RY") * dt * 1.5
    end
    return x, y
end
-- How much of the way from one point to another is free, for the camera.
local function free(ped, kinds, from, to)
    local ok, ray = pcall(vise.native.call, "SHAPETEST::START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE", "v3,v3,i32,h,i32->i32",
        from[1], from[2], from[3], to[1], to[2], to[3], kinds, ped, 4)
    if not ok or not ray or ray == 0 then return 1 end
    local hit, at, normal, entity = buffer.create(16), buffer.create(32), buffer.create(32), buffer.create(32)
    local done, status = pcall(vise.native.call, "SHAPETEST::GET_SHAPE_TEST_RESULT", "i32,buf,buf,buf,buf,b->i32", ray, hit, at, normal, entity, false)
    if not done or status ~= 2 or buffer.readi32(hit, 0) == 0 then return 1 end
    local way, whole = 0, 0
    for i = 1, 3 do
        way += (buffer.readf32(at, i * 4 - 4) - from[i])^2
        whole += (to[i] - from[i])^2
    end
    return math.clamp(math.sqrt(way / whole) - .06, .12, 1)
end
-- The front camera films the character. The back one shares the game as it is,
-- until the player looks around: the game holds its own camera at the phone, so
-- this one goes around the character instead, as the game's does without a phone.
local wish = 0
local function updateFilm(s, lens, dt)
    if film and film.lens ~= lens then endFilm() end
    if lens == 0 then wish = 0; return end
    local x, y = turned(s, dt)
    if lens == 1 and not film then
        wish = math.max(0, wish - dt * .03) + math.abs(x) + math.abs(y)
        if wish < .08 then return end
        wish = 0
    end
    local ped = invoke("PLAYER::PLAYER_PED_ID", "->h")
    if not ped or not vise.native.handle_valid(ped) then endFilm(); return end
    local rx, ry, rz = vector("ENTITY::GET_ENTITY_COORDS", "h,b->v3", ped, true)
    local hx, hy, hz = facePosition(ped)
    local fx, fy = vector("ENTITY::GET_ENTITY_FORWARD_VECTOR", "h->v3", ped)
    local length = if fx then math.sqrt(fx*fx + fy*fy) else 0
    if not hx or not rx or length < .1 then endFilm(); return end
    fx, fy = fx/length, fy/length
    local front = lens == 2
    local f = film or {ped=ped, lens=lens, shift=0, turn=0, rise=if front then 0 else .15, free=1}
    if f.failed then return end
    -- Relative to the character: right, ahead and up. Only slow changes of
    -- posture are followed; the engine carries the camera along.
    local now = {right=(hx-rx)*fy - (hy-ry)*fx, ahead=(hx-rx)*fx + (hy-ry)*fy, up=hz-rz}
    f.at = f.at or now
    for key, value in now do f.at[key] += (value-f.at[key])*math.min(1, dt*2.5) end
    local at = f.at
    if not f.cam then
        local side = if front then .54 else -2.4
        local cam = invoke("CAMERA::CREATE_CAMERA_WITH_PARAMS", "u32,v3,v3,f32,b,i32->i32",
            vise.joaat("DEFAULT_SCRIPTED_CAMERA"), hx + fx*side, hy + fy*side, hz, 0, 0, if front then math.atan2(fx, -fy) else math.atan2(-fx, fy), if front then 40 else 50, true, 2)
        film = f
        if not cam or cam == 0 or cam == -1 then
            f.failed = true
            vise.log("FruitBridge: game camera unavailable")
            return
        end
        f.cam = cam
    end
    local car = invoke("PED::IS_PED_IN_ANY_VEHICLE", "h,b->b", ped, false) == true
    if front then
        -- Nearer than this the lens can end up inside the head while walking.
        -- Slightly above the eyes, the hand with the phone stays out of the picture.
        local reach = .54
        -- It goes around the face, as far as an arm could hold it. A car has less room.
        local most = if car then .5 else 1.1
        f.turn = math.clamp(f.turn + x, -most, most)
        f.rise = math.clamp(f.rise + y, -.45, .6)
        local level = math.cos(f.rise) * reach
        local right, ahead, up = at.right - .04 + math.sin(f.turn)*level, at.ahead + math.cos(f.turn)*level, at.up + .07 + math.sin(f.rise)*reach
        invoke("CAMERA::ATTACH_CAM_TO_ENTITY", "i32,h,v3,b->", f.cam, ped, right, ahead, up, true)
        -- Aiming to the character's left moves the face left on the screen.
        local aside = f.shift*math.tan(math.rad(20))*reach
        invoke("CAMERA::POINT_CAM_AT_ENTITY", "i32,h,v3,b->", f.cam, ped,
            at.right - aside*math.cos(f.turn), at.ahead + aside*math.sin(f.turn), at.up, true)
        lookAtLens(f, ped, right, ahead, up)
    else
        -- All the way around, further away from a car, and never behind a wall.
        f.turn = (f.turn + x) % (2 * math.pi)
        f.rise = math.clamp(f.rise + y, if car then -.05 else -.35, 1.2)
        local far = if car then 6.5 else 2.6
        local sin, cos = math.sin(f.turn), math.cos(f.turn)
        -- Over the shoulder on foot.
        local side = if car then 0 else .4
        local right, ahead, up = at.right + side*cos, at.ahead - side*sin, at.up + (if car then .5 else .1)
        local level = math.cos(f.rise)
        local function world(r, a, u) return {rx + r*fy + a*fx, ry - r*fx + a*fy, rz + u} end
        local function place(part) return right - sin*level*far*part, ahead - cos*level*far*part, up + math.sin(f.rise)*far*part end
        -- The world, and on foot objects too. Its own car would always be in the way.
        local open = free(ped, if car then 1 else 1 + 16, world(right, ahead, up), world(place(1)))
        -- At once towards the character, slowly away again.
        f.free = if open < f.free then open else f.free + (open - f.free) * math.min(1, dt*3)
        local cr, ca, cu = place(f.free)
        invoke("CAMERA::ATTACH_CAM_TO_ENTITY", "i32,h,v3,b->", f.cam, ped, cr, ca, cu, true)
        invoke("CAMERA::POINT_CAM_AT_ENTITY", "i32,h,v3,b->", f.cam, ped, right, ahead, up, true)
    end
    if not f.shown then
        invoke("CAMERA::SET_CAM_ACTIVE", "i32,b->", f.cam, true)
        invoke("CAMERA::RENDER_SCRIPT_CAMS", "b,b,i32,b,b,i32->", true, false, 0, true, false, 0)
        f.shown = true
        if front and s.entity and vise.native.handle_valid(s.entity) then
            f.hidden = s.entity
            invoke("ENTITY::SET_ENTITY_VISIBLE", "h,b->", f.hidden, false)
        end
        if not front then vise.events.emit("fruitbridge.around", {s="1"}) end
        vise.log("FruitBridge: " .. (if front then "front camera opened" else "looking around with the back camera"))
    end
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
    endFilm()
    if not s then return end
    if s.showing then vise.events.emit("fruitbridge.screen.close", {}) end
    if s.attached then vise.events.emit("fruitbridge.handset", {s=""}) end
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
    s.showing, s.picture, s.cursor, s.large, s.pairing = false, nil, nil, false, nil
    vise.events.emit("fruitbridge.screen.close", {})
end

local function drawMenu(s, w)
    local brightness = s.brightness
    local paper, ink, muted = tone(paper, brightness), tone(ink, brightness), tone(muted, brightness)
    local left, width = w * .08, w * .84
    Draw.rect(0, 0, w, 1080, paper)
    Draw.rect(left, 82, 44, 4, tone({196,96,76,1}, brightness))
    Draw.text("FruitBridge", left, 112, {size=48, face="bold", color=ink, max_width=width})
    if s.picking then
        Draw.text("Microphone", left, 190, {size=33, face="bold", color=ink, max_width=width})
        local first = math.max(1, math.min(s.picking - 3, #mics - 6))
        for i = first, math.min(first + 6, #mics) do
            local y, on = 250 + (i - first) * 92, i == s.picking
            Draw.round_rect(left, y, width, 82, 16, tone(if on then {178,204,170,1} else {228,226,213,1}, brightness))
            Draw.text(mics[i], left + 24, y + 12, {size=24, face=if on then "bold" else nil, color=ink, max_width=width - 48})
            if i == mics.picked then Draw.text("In use", left + 24, y + 46, {size=19, color=muted, max_width=width - 48}) end
        end
        Draw.text("Enter   Use it     Tab   Back", left, 962, {size=22, color=muted, max_width=width})
        return
    end
    for i, option in options do
        local y = 200 + (i - 1) * 108
        local on = i == selected
        local note = if option.microphones then mics[mics.picked] or "Not connected: pick another" else option.note
        Draw.round_rect(left, y, width, 98, 16, tone(if on then {178,204,170,1} else {228,226,213,1}, brightness))
        if on then Draw.rect(left + 12, y + 18, 5, 62, ink) end
        Draw.text(option.name, left + 30, y + 13, {size=33, face=if on then "bold" else nil, color=ink, max_width=width - 50})
        Draw.text(note, left + 30, y + 59, {size=22, color=muted, max_width=(width - 50) * (if option.microphones then .7 else 1)})
    end
    -- The game draws only so many letters in a frame: a long name of a microphone is cut.
    Draw.text("Vibe coded by ftaj", left, 962, {size=21, color=muted, max_width=width})
    Draw.text(VERSION, left, 994, {size=19, color=muted, max_width=width})
    Draw.text("Controls", left, 545, {size=29, face="bold", color=ink, max_width=width})
    for i, line in hints do
        if i > 2 and hasCards() then break end -- Both are too much for one frame.
        -- A line that does not fit is left out whole, and the microphone's sign always has its place.
        if Draw.count() + #string.gsub(line, " ", "") > (if live.mic > 0 then 325 else 355) then break end
        Draw.text(line, left, 550 + i * 46, {size=23, color=ink, max_width=width})
    end
end

local function drawPairing(s, w)
    local p, brightness = s.pairing, s.brightness
    local paper, ink, muted = tone(paper, brightness), tone(ink, brightness), tone(muted, brightness)
    local left, width = w * .08, w * .84
    Draw.rect(0, 0, w, 1080, paper)
    Draw.text("Pair over Wi-Fi", left, 105, {size=40, face="bold", color=ink, max_width=width})
    for i, line in {"Only the first time. On your phone, open", "Developer options, Wireless debugging,", "Pair device with pairing code.", "Then type its six digits here:"} do
        Draw.text(line, left, 160 + i * 38, {size=24, color=ink, max_width=width})
    end
    local size = width / 6
    for i = 1, 6 do
        local on = i == #p.digits + 1
        Draw.round_rect(left + (i - 1) * size + 4, 390, size - 8, 100, 12, tone(if on then {178,204,170,1} else {228,226,213,1}, brightness))
        local digit = if on then tostring(p.next) else string.sub(p.digits, i, i)
        if digit ~= "" then Draw.text(digit, left + (i - .5) * size - 12, 414, {size=44, face="bold", color=if on then muted else ink}) end
    end
    if p.step then Draw.text(pairSteps[p.step] or "", left, 540, {size=26, face="bold", color=ink, max_width=width}) end
    Draw.text("Phone and PC must be on the same network.", left, 620, {size=22, color=muted, max_width=width})
    Draw.text("Backspace   Delete     " .. keys.menu .. "   Back", left, 960, {size=22, color=muted, max_width=width})
end

local function drawCursor(s, x, y, width, height, scale)
    local c = s.cursor
    if not c then return end
    -- It lives in the upright picture, in which a landscape one lies on its side.
    local across, down = c.x / 576, c.y / 1024
    -- A 3D phone that turns shows it like that. On the game's own screen it stands.
    if s.picture.width > s.picture.height then
        if s.turn == 1 then across, down = down, 1 - across elseif s.turn == 3 then across, down = 1 - down, across end
    end
    local cx, cy = x + across * width, y + down * height
    local r = (if c.down then 15 else 11) * scale
    local pressed = {255,205,60,1}
    Draw.round_rect(cx - r - 3, cy - r - 3, r * 2 + 6, r * 2 + 6, r + 3, {0,0,0,.8})
    Draw.round_rect(cx - r, cy - r, r * 2, r * 2, r, if c.down then (if s.large or film or s.beside then pressed else tone(pressed, 100)) else {200,200,200,.85})
end
local function screenSize()
    local bw, bh = buffer.create(8), buffer.create(8)
    local ok = pcall(vise.native.call, "GRAPHICS::GET_ACTUAL_SCREEN_RESOLUTION", "buf,buf->", bw, bh)
    local w, h = buffer.readi32(bw, 0), buffer.readi32(bh, 0)
    if not ok or w <= 0 or h <= 0 then w, h = 1920, 1080 end
    Draw.set_screen(w, h)
    return w * 1080 / h
end
-- Android on the game's own screen, above everything else: large in the middle,
-- or beside the picture that a camera films.
local function drawLarge(s)
    local w = screenSize()
    local wide = if s.picture.key then s.picture.width > s.picture.height else s.turn == 1 or s.turn == 3
    if film then film.shift = filmShift(w, 1080, wide) end
    local height = 1000
    local width = height * s.picture.width / s.picture.height
    local x, y = (w - width) / 2, 30
    if wide then
        width = if s.large then math.min(w * .9, 1080 * .92 * 1024 / 576) else w * .36
        height = width * 576 / 1024
        x, y = if s.large then (w - width) / 2 else w - width - 13, (1080 - height) / 2
    end
    if film then
        x, y, width, height = filmPlace(w, 1080)
        if wide then height = width * 576 / 1024; y = (1080 - height) / 2 end
    end
    local hint, hx, hy = keys.large .. " / hold L3+R3   Close", x + width + 24, y + height - 24
    if wide then hx, hy = x, y + height + 12 end
    if wide and not s.large then hint = keys.rotate .. "   Rotate" end
    if film then hint, hx, hy = "Leave the camera app to close", x, y + height + 18 end
    if not s.picture.key then
        -- The mod draws all of it: what a script draws can be missing for a frame, and would blink.
        local place = string.format("%.1f,%.1f,%.1f,%.1f,%.1f,%.1f,%.1f,%s", x, y, width, height, w, hx, hy, hint)
        if place ~= s.place then vise.events.emit("fruitbridge.place", {s=place}) end
        s.place = place
        return
    end
    Draw.round_rect(x - 8, y - 8, width + 16, height + 16, 14, {10,13,10,1})
    Draw.image(s.picture, x, y, width, height)
    drawCursor(s, x, y, width, height, .8)
    Draw.text(hint, hx, hy, {size=20, color={255,255,255,1}})
end
-- Always visible while the PC's microphone is open, also with the phone away.
local micTexts = {"MIC ON", "MIC ON - NO SOUND", "NO MICROPHONE"}
local function drawMicrophone()
    local w = screenSize()
    local text = micTexts[live.mic]
    local width = 60 + #text * 12
    Draw.round_rect(w / 2 - width / 2, 14, width, 38, 19, {10,13,10,.85})
    if live.mic < 3 then Draw.round_rect(w / 2 - width / 2 + 16, 27, 12, 12, 6, {225,60,50,1}) end
    Draw.text(text, w / 2 - width / 2 + 38, 23, {size=20, face="bold", color={255,255,255,1}})
end

-- Every key by its Windows number, as short as on a keyboard.
local caps = {
    [1]="MOUSE 1", [2]="MOUSE 2", [3]="BREAK", [4]="MOUSE 3", [5]="MOUSE 4", [6]="MOUSE 5", [8]="BKSP", [9]="TAB", [12]="CLEAR",
    [13]="ENTER", [16]="SHIFT", [17]="CTRL", [18]="ALT", [19]="PAUSE", [20]="CAPS", [27]="ESC", [32]="SPACE", [33]="PGUP",
    [34]="PGDN", [35]="END", [36]="HOME", [41]="SELECT", [42]="PRINT", [43]="EXEC", [44]="PRTSC", [45]="INS", [46]="DEL", [47]="HELP",
    [91]="L WIN", [92]="R WIN", [93]="MENU", [95]="SLEEP", [106]="NUM *", [107]="NUM +", [108]="NUM ,", [109]="NUM -",
    [110]="NUM .", [111]="NUM /", [144]="NUM LOCK", [145]="SCROLL", [160]="L SHIFT", [161]="R SHIFT", [162]="L CTRL", [163]="R CTRL",
    [164]="L ALT", [165]="R ALT", [166]="BACK", [167]="FORWARD", [168]="REFRESH", [169]="STOP", [170]="SEARCH", [171]="FAVORITES",
    [172]="WEB", [173]="MUTE", [174]="VOL -", [175]="VOL +", [176]="NEXT", [177]="PREV", [178]="STOP", [179]="PLAY", [180]="MAIL",
    [181]="MEDIA", [182]="APP 1", [183]="APP 2", [186]=";", [187]="=", [188]=",", [189]="-", [190]=".", [191]="/", [192]="`",
    [219]="[", [220]="\\", [221]="]", [222]="'", [223]="OEM 8", [226]="<",
}
for i = 0, 9 do caps[48 + i] = tostring(i); caps[96 + i] = "NUM " .. i end
for i = 65, 90 do caps[i] = string.char(i) end
for i = 1, 24 do caps[111 + i] = "F" .. i end
-- What the player touched last. The game's own answer to this is always the same.
local onPad = false
local keyed = 0 -- For how long what looks like a controller is still the keyboard: some ports turn that into one.
local function updateHands(dt)
    local input = vise.input
    keyed -= dt
    if input.pad_connected and not input.pad_connected() then onPad = false; return end
    -- Not the right stick: that may be the mouse.
    local pad = math.abs(input.pad_axis("LX")) > .4 or math.abs(input.pad_axis("LY")) > .4
    for _, button in {"A", "B", "X", "Y", "LB", "RB", "LS", "RS", "DPAD_UP", "DPAD_DOWN", "DPAD_LEFT", "DPAD_RIGHT"} do
        pad = pad or input.pad_is_down(button)
    end
    if (pad or onPad) and keyboardDown() then
        onPad, keyed = false, .5
    elseif pad and keyed <= 0 then
        onPad = true
    end
end
local arrows = {[37]="left", [38]="up", [39]="right", [40]="down"}
-- The controller's buttons, one bit each, as PengVIn counts them. The game has a picture of each.
local padIcons = {"menu", "view", "a", "b", "x", "y", "dpad_up", "dpad_down", "dpad_left", "dpad_right", "lb", "rb", "l3", "r3"}
local padOrder = {11, 12, 13, 14, 2, 1, 7, 8, 9, 10, 3, 4, 5, 6} -- What is held goes first: LB + X.
-- Some of them as keys: A, B, X, Y, RB, LB, LT, RT, the D-pad, Menu, View and the sticks.
local padKeys = {[195]="a", [196]="b", [197]="x", [198]="y", [199]="rb", [200]="lb", [201]="lt", [202]="rt", [203]="dpad_up",
    [204]="dpad_down", [205]="dpad_left", [206]="dpad_right", [207]="menu", [208]="view", [209]="l3", [210]="r3",
    [211]="ls_up", [212]="ls_down", [213]="ls_right", [214]="ls_left", [215]="rs_up", [216]="rs_down", [217]="rs_right", [218]="rs_left"}
-- What to draw for a hotkey: a list of keys that are pressed together, or nil if it has none.
-- With both a key and a button, the one of what is in the player's hands.
local function chord(name)
    local b = bound[name]
    if not b then
        local text = named(name)
        return if text then {{cap=string.upper(text)}} else nil
    end
    local key, pad = nil, nil
    if b.key > 0 then
        key = {}
        for bit, text in {"CTRL", "SHIFT", "ALT"} do
            if bit32.btest(b.held, bit32.lshift(1, bit - 1)) then table.insert(key, {cap=text}) end
        end
        table.insert(key, if arrows[b.key] then {arrow=arrows[b.key]} elseif padKeys[b.key] then {button="btn_" .. padKeys[b.key]}
            else {cap=caps[b.key] or string.format("KEY %d", b.key)})
    end
    if b.buttons > 0 then
        pad = {}
        for _, i in padOrder do
            if bit32.btest(b.buttons, bit32.lshift(1, i - 1)) then table.insert(pad, {button="btn_" .. padIcons[i]}) end
        end
        if #pad == 0 then pad = nil end
    end
    if key and pad then return if onPad then pad else key end
    return key or pad
end
-- A stroke of dots. The game turns a leaning rectangle the other way on some builds.
local function stroke(x1, y1, x2, y2, size, color)
    local steps = math.max(1, math.ceil(math.sqrt((x2 - x1) ^ 2 + (y2 - y1) ^ 2) / (size * .4)))
    for i = 0, steps do
        Draw.shape("circle", x1 + (x2 - x1) * i / steps - size / 2, y1 + (y2 - y1) * i / steps - size / 2, size, size, color)
    end
end
-- A handset in a box of 24: lifted to answer, lying down to decline.
local handsets = {
    answer = {{6,5}, {6.5,10}, {10,15}, {14.5,18}, {19,18.5}},
    decline = {{3.5,15}, {6.5,11}, {12,9.5}, {17.5,11}, {20.5,15}},
}
local function drawHandset(name, x, y, color)
    local points = handsets[name]
    for i, p in points do
        local size = 8
        if i == 1 or i == #points then Draw.shape("circle", x + p[1] - size / 2, y + p[2] - size / 2, size, size, color) end
        local q = points[i + 1]
        if q then stroke(x + p[1], y + p[2], x + q[1], y + q[2], 4.4, color) end
    end
end
-- PlayStation's buttons: the game's own pictures are Xbox's. As words where the button has one.
local sonyWords = {btn_lb="L1", btn_rb="R1", btn_lt="L2", btn_rt="R2", btn_l3="L3", btn_r3="R3", btn_menu="OPTIONS", btn_view="CREATE"}
local sonySigns = {
    btn_a = {{-5.5,-5.5, 5.5,5.5}, {5.5,-5.5, -5.5,5.5}},
    btn_x = {{-5.5,-5.5, 5.5,-5.5}, {5.5,-5.5, 5.5,5.5}, {5.5,5.5, -5.5,5.5}, {-5.5,5.5, -5.5,-5.5}},
    btn_y = {{0,-7.5, 7,4.5}, {7,4.5, -7,4.5}, {-7,4.5, 0,-7.5}},
    btn_b = {},
}
local function drawSony(name, x, y)
    local disc, white = {88,84,94,1}, {255,255,255,1}
    Draw.shape("circle", x, y, 32, 32, disc)
    if name == "btn_b" then
        Draw.shape("circle", x + 8, y + 8, 16, 16, white)
        Draw.shape("circle", x + 10.6, y + 10.6, 10.8, 10.8, disc)
    end
    for _, l in sonySigns[name] do stroke(x + 16 + l[1], y + 16 + l[2], x + 16 + l[3], y + 16 + l[4], 2.6, white) end
end
local tips = {up={0,-1}, down={0,1}, left={-1,0}, right={1,0}}
-- Keys as they look, and what they do. Returns how wide that is. Without `y` it only measures.
local function drawAction(action, x, y)
    local start, white = x, {255,255,255,1}
    for i, part in action.keys do
        if i > 1 then
            if y then Draw.text("+", x, y + 5, {size=19, face="heavy", color={178,174,184,1}}) end
            x += Draw.measure("+", 19, "heavy") + 6
        end
        local sony = keys.controller == "2" and part.button
        if sony and sonySigns[sony] then
            if y then drawSony(sony, x, y) end
            x += 38
        elseif part.button and not (sony and sonyWords[sony]) then
            local w, h = Draw.button_size(part.button, 32)
            if y then Draw.icon(part.button, x, y + (32 - h) / 2, w, h) end
            x += w + 6
        else
            local cap = part.cap or sonyWords[part.button]
            local width = if part.arrow then 34 else math.max(34, Draw.measure(cap, 19, "heavy") + 22)
            if y then
                Draw.round_rect(x, y, width, 32, 7, {88,84,94,1})
                if part.arrow then
                    local cx, cy, dx, dy = x + 17, y + 16, tips[part.arrow][1], tips[part.arrow][2]
                    local tx, ty = cx + dx * 8, cy + dy * 8
                    stroke(cx - dx * 8, cy - dy * 8, tx, ty, 3, white)
                    for side = -1, 1, 2 do stroke(tx, ty, tx - dx * 6 + dy * side * 6, ty - dy * 6 + dx * side * 6, 3, white) end
                else
                    Draw.text(cap, x + width / 2, y + 6, {size=19, face="heavy", color=white, align="center"})
                end
            end
            x += width + 6
        end
    end
    x += 3
    if action.handset then
        if y then drawHandset(action.handset, x, y + 4, if action.handset == "answer" then {76,230,120,1} else {255,92,98,1}) end
        x += 31
    end
    if y then Draw.text(action.what, x, y + 4, {size=23, face="condensed", color=white}) end
    return x + Draw.measure(action.what, 23, "condensed") - start
end
-- Two lines at most. The second one is cut where the card ends.
local function twoLines(text, size, width)
    if write(text, size, "plain") <= width then return text, nil end
    local first, at = "", 1
    while true do
        local space = string.find(text, " ", at, true)
        local try = string.sub(text, 1, (space or #text + 1) - 1)
        if not space or write(try, size, "plain") > width then break end
        first, at = try, space + 1
    end
    if first == "" then return text, nil end -- One long word.
    return first, string.sub(text, at)
end
local function drawCard(c, x, y, newest)
    local width, inside = 470, 470 - 24 - 24
    local actions, rows = {}, 0
    if newest then
        local answerKeys, declineKeys = chord("answer"), c.call and chord("decline")
        if answerKeys then table.insert(actions, {keys=answerKeys, handset=c.call and "answer", what=if c.call then "ANSWER" else "OPEN"}) end
        if declineKeys then table.insert(actions, {keys=declineKeys, handset="decline", what="DECLINE"}) end
        rows = #actions
        -- Side by side when both fit.
        if rows == 2 then
            actions[2].x = drawAction(actions[1], 0) + 24
            if actions[2].x + drawAction(actions[2], 0) <= inside then rows = 1 else actions[2].x = nil end
        end
    end
    -- All scripts share the sprites of a frame. The keys matter more than the text.
    local first, second = nil, nil
    if c.body ~= "" and Draw.count() + #c.title + math.min(#c.body, 90) < 285 then first, second = twoLines(c.body, 23, inside) end
    local height = 62 + (if first then 30 else 0) + (if second then 30 else 0) + (if rows > 0 then 12 + rows * 40 else 0)
    Draw.set_alpha(math.min(1, c.age / .18, c.left / .3))
    x += 40 * (1 - math.min(1, c.age / .18))
    Draw.round_rect(x - 1.5, y - 1.5, width + 3, height + 3, 17, {74,68,82,.9})
    Draw.round_rect(x, y, width, height, 16, {27,23,30,1})
    if icon then Draw.image({key=icon, name="fruitbridge_windows_icon"}, x + width - 54, y + 14, 40, 40) end
    local left = x + 24
    write(c.title, 32, "condensed", left, y + 13, {255,255,255,1}, inside - 44)
    local at = y + 53
    for _, line in {first or "", second or ""} do
        if line ~= "" then write(line, 23, "plain", left, at, {178,174,184,1}, inside); at += 30 end
    end
    at += 9
    for i, action in actions do
        drawAction(action, left + (action.x or 0), at + (if i == 2 and rows == 2 then 40 else 0))
    end
    Draw.set_alpha(1)
    return height
end
local function updateCards(dt)
    for i = #cards, 1, -1 do
        cards[i].age += dt
        cards[i].left -= dt
        if cards[i].left <= 0 then table.remove(cards, i) end
    end
    if session and session.showing then cards = {} end
end
local function drawCards()
    local x, y = screenSize() - 470 - 44, 210
    local call = ring and ring.shown
    if call then y += drawCard(call, x, y, true) + 14 end
    for i, c in cards do
        if (i == 2 or call) and session then break end
        if i == 2 and call then break end
        y += drawCard(c, x, y, i == 1 and not call) + 14
    end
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
            drawMenu(s, w)
        elseif s.state == "live" and p and not p.key then
            Draw.rect(0, 0, w, 1080, {0,0,0,1})
            for i, color in markColors do Draw.rect(w * (i - 1) / #markColors, 530, w / #markColors, 20, color) end
        elseif s.state == "live" and p then
            -- The large window's picture is not prepared for the phone: far too bright there.
            local dim = if s.large or film or s.beside then {70,70,70,1} else nil
            if p.width > p.height then
                Draw.rect(0, 0, w, 1080, {0,0,0,1})
                local height = w * p.height / p.width
                Draw.image(p, 0, (1080 - height) / 2, w, height, dim)
            else
                Draw.image(p, 0, 0, w, 1080, dim)
            end
            if not dim then drawCursor(s, 0, 0, w, 1080, 1) end
        elseif s.pairing then
            drawPairing(s, w)
        else
            local text = if s.state == "old" then oldVise else messages[provider][s.state] or messages[provider].waiting
            local left, width = w * .08, w * .84
            local paper, ink, muted = tone(paper, s.brightness), tone(ink, s.brightness), tone(muted, s.brightness)
            Draw.rect(0, 0, w, 1080, paper)
            Draw.text("FruitBridge", left, 105, {size=32, face="bold", color=ink, max_width=width})
            Draw.text(text[1], left, 340, {size=37, face="bold", color=ink, max_width=width})
            Draw.text(text[2], left, 419, {size=23, color=muted, max_width=width})
            Draw.text(text[3], left, 455, {size=23, color=muted, max_width=width})
            Draw.text(hints[1], left, 960, {size=22, color=muted, max_width=width})
        end
    end)
    invoke(set, "i32->", default)
    if ok and (s.large or film or s.beside) and s.showing and s.state == "live" and s.picture then ok = pcall(drawLarge, s) end
    if ok and live.mic > 0 then pcall(drawMicrophone) end
    if ok and hasCards() then pcall(drawCards) end
    Draw.end_frame()
    return ok
end

vise.on_tick(function(dt)
    if not vise.native.available() or not vise.gameui.available() then return end
    local flags = invoke("0x720E1FEEB8C2F549", "->i32")
    local resting = flags == nil or flags > 0
    if resting ~= paused then
        paused = resting
        vise.events.emit("fruitbridge.paused", {s=if resting then "1" else "0"})
    end
    -- What was pressed since the last frame. Nothing waits for a later one.
    local pushed = told
    if told then told = {} end
    local function hit(name)
        if pushed then return pushed[name] == true end
        return vise.input.just_pressed(keys[name])
    end
    if resting then
        if session then close("pause menu") end
        return
    end
    updateCar(dt)
    if not tile then
        retry -= dt
        if retry > 0 then return end
        retry = 2
        icon = icon or vise.gameui.picture_load("lib/fruitbridge-icon.png", "fruitbridge_windows_icon")
        if icon then tile = phone.app_add("fruitbridge", "FruitBridge", icon) end
        if tile then
            vise.events.emit("fruitbridge.tile", {s=string.format("%d", tile)})
            vise.log("FruitBridge: phone tile registered")
        end
        return
    end
    loadLetters()
    for text, left in mirrored do
        mirrored[text] = if left > dt then left - dt else nil
    end
    live.age += dt
    if live.age > 2 then live.lens, live.mic = 0, 0 end
    updateRing(dt)
    updateCards(dt)
    updateHands(dt)
    updateAside()
    updateRaise(dt)
    if provider and keys.all and not (session and session.large) then
        local pad = shoulder.read(dt)
        if hit("answer") or pad == "answer" then answer(if ring and ring.phone then "accept" else "open") end
        if hit("decline") or pad == "decline" then answer("decline") end
    end
    if provider == "virtual" and hit("microphone") then vise.events.emit("fruitbridge.microphone", {}) end
    if (live.mic > 0 or hasCards()) and not session then
        Draw.begin_frame(dt)
        if live.mic > 0 then pcall(drawMicrophone) end
        if hasCards() then
            local ok, why = pcall(drawCards)
            if not ok then cards = {}; vise.log("FruitBridge: card failed: " .. tostring(why)) end
        end
        Draw.end_frame()
    end
    -- In the large window they are typed into Android. PengVIn's VISE sees them all the same.
    if provider and not (session and (session.large or session.pairing)) then
        for _, name in mediaKeys do
            if hit(name) then vise.events.emit("fruitbridge.media", {key=name}) end
        end
    end
    local opened = phone.app_poll(tile)
    if opened and opened > 0 and not session then
        session = {elapsed=0, frames=0, state="waiting", brightness=75, stats=newStats(), showing=false, held={}}
        if provider then show(session) end
        vise.events.emit("fruitbridge.microphones", {})
        vise.log("FruitBridge: opened")
    end
    local s = session
    if not s then return end
    if not phone.is_open() then close("phone closed"); return end
    local back = (vise.input.is_key_down(0x08) and not s.pairing) or vise.input.is_key_down(0x1B) or vise.input.pad_is_down("B")
    if s.leaving then s.leaving = back or vise.input.pad_is_down("LS") or vise.input.pad_is_down("RS") end
    if back and not s.large and not s.leaving then close(); return end
    local pressed = readButtons(s) -- Before the phone's actions are turned off for this frame.
    if s.large then
        sendPad(s, dt)
        pressed = {}
    end
    if s.large or s.leaving then
        for _, action in padActions do
            Draw.native_call("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b->", 0, action, false)
        end
    end
    for _, action in homeActions do
        Draw.native_call("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b->", 0, action, false)
    end
    if s.cursor or s.pairing then -- The digits must not choose a weapon.
        for _, action in mouseActions do
            Draw.native_call("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b->", 0, action, false)
        end
    end
    if s.state == "live" then s.pairing = nil end
    if s.attached and s.pairing then
        updatePairing(s.pairing, pressed)
        if (pushed and hit("menu")) or ((not pushed or keys.buttons == "script") and pressed.menu) then
            s.pairing = nil
            s.leaving = true
        end
    elseif s.attached and s.showing and provider == "physical" and s.state == "waiting" and pressed.accept then
        s.pairing = newPairing()
    elseif s.attached and s.showing then
        if (pushed and hit("menu") and not s.large) or ((not pushed or keys.buttons == "script") and pressed.menu) then
            menu(s)
        elseif not s.large and hit("touch") then
            vise.events.emit("fruitbridge.touch.toggle", {})
        elseif not s.large and hit("rotate") then
            vise.events.emit("fruitbridge.turn", {})
        elseif hit("large") then
            vise.events.emit("fruitbridge.large.toggle", {})
        end
    elseif s.attached and s.picking then
        s.picking = math.min(s.picking, #mics)
        if pressed.up then s.picking = math.max(s.picking - 1, 1)
        elseif pressed.down then s.picking = math.min(s.picking + 1, #mics)
        elseif pressed.accept then
            vise.events.emit("fruitbridge.microphone.pick", {s=tostring(s.picking)})
            s.picking = nil
        elseif pressed.leave then s.picking = nil end
    elseif s.attached then
        if pressed.up then selected = math.max(selected - 1, 1)
        elseif pressed.down then selected = math.min(selected + 1, #options)
        elseif pressed.accept and options[selected].provider then
            provider = options[selected].provider
            show(s)
        elseif pressed.accept and options[selected].microphones then
            s.picking = math.max(mics.picked, 1)
            vise.events.emit("fruitbridge.microphones", {}) -- One may have come or gone.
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
    updateFilm(s, if s.showing and s.state == "live" and s.attached then live.lens else 0, dt)
    if not draw(s, dt) then close("draw failed"); return end
    s.frames += 1
    if s.frames == 3 then
        if invoke("0x8322B5196D98C143", "h,i32,i32->i32", s.entity, 0, s.target) == nil then close("attach unavailable"); return end
        s.attached = true
        -- The mod turns this very phone when Android is in landscape.
        if type(s.entity) == "string" then
            local function hex(handle) return (string.gsub(handle, ".", function(c) return string.format("%02x", string.byte(c)) end)) end
            local ped = invoke("PLAYER::PLAYER_PED_ID", "->h")
            if type(ped) == "string" then vise.events.emit("fruitbridge.body", {s=hex(ped)}) end -- Whose hand it is.
            vise.events.emit("fruitbridge.handset", {s=hex(s.entity)})
        end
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
