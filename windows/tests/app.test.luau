local T = require("vise_test")
T.test("waits, shows Android, exits cleanly", function()
    T.fake("GRAPHICS::_IS_TEXTURE_IN_DICT", "b", true)
    T.fake("MISC::_GET_PAUSE_STATE_FLAGS", "i32", 0)
    T.fake("PLAYER::PLAYER_PED_ID", "h", 5)
    T.fake("MOBILE::_GET_MOBILE_PHONE_MODEL_FOR_PED", "u32", 77)
    T.fake("ENTITY::_GET_ENTITY_ATTACHED_TO_PED_RIGHT_HAND", "h", 9)
    T.fake("ENTITY::GET_ENTITY_MODEL", "u32", 77)
    T.fake("HUD::_GET_ENTITY_RENDER_TARGET_ID", "i32", 3)
    T.fake("GRAPHICS::_ALLOCATE_RENDER_TARGET", "i32", 12)
    T.fake("GRAPHICS::_UPDATE_RENDER_TARGET_ON_ENTITY", "i32", 1)
    T.wait(3000)
    vise.events.emit("test.launch")
    T.wait(1000)
    T.logged("FruitBridge: on the handset")
    T.equal(#T.events("fruitbridge.handset") > 0, true)
    T.equal(#T.events("fruitbridge.body") > 0, true) -- Whose hand holds it.
    T.equal(#T.events("fruitbridge.screen.open"), 0) -- The menu comes first.
    T.press("4")
    T.press("DOWN")
    T.wait(100)
    T.equal(#T.events("fruitbridge.media"), 0)
    T.press("UP")
    T.wait(100)
    T.press("ENTER")
    T.wait(100)
    T.equal(#T.events("fruitbridge.screen.open"), 1)
    T.pad_press("DPAD_UP")
    T.wait(100)
    T.equal(#T.events("fruitbridge.screen.close"), 1)
    T.press("ENTER")
    T.wait(100)
    T.equal(#T.events("fruitbridge.screen.open"), 2)
    -- A pad that only the game reads. Holding the button counts once. All its buttons are down here,
    -- and while a phone is waited for, A would begin the pairing over Wi-Fi.
    vise.events.emit("fruitbridge.status", {state="missing"})
    T.wait(100)
    T.fake("PAD::IS_CONTROL_PRESSED", "b", true)
    T.wait(300)
    T.equal(#T.events("fruitbridge.screen.close"), 2)
    T.equal(#T.events("fruitbridge.screen.open"), 2)
    T.logged("FruitBridge: menu from game 1")
    T.fake("PAD::IS_CONTROL_PRESSED", "b", false)
    T.wait(100)
    T.press("ENTER")
    T.wait(100)
    T.equal(#T.events("fruitbridge.screen.open"), 3)
    T.press("TAB")
    T.wait(100)
    T.press("DOWN")
    T.wait(100)
    T.press("ENTER")
    T.wait(100)
    local opened = T.events("fruitbridge.screen.open")
    T.equal(opened[1].payload.provider, "physical")
    T.equal(opened[#opened].payload.provider, "virtual")
    vise.events.emit("fruitbridge.status", {state="missing"})
    T.wait(300)
    vise.events.emit("fruitbridge.status", {state="live"})
    T.wait(200)
    for n = 1, 120 do
        T.fake("MISC::GET_FRAME_COUNT", "i32", 1000 + n)
        vise.events.emit("fruitbridge.frame", {key="0x0000000000001234", name="fruitbridge_android_" .. n % 4, w=576, h=1024})
        T.wait(50)
    end
    local last = T.calls("GRAPHICS::_DRAW_SCRIPT_SPRITE_WITH_UV", "u64,u32,f32,f32,f32,f32")
    local d = last[#last]
    T.near(d[3], 0.5, 0.001)
    T.near(d[6], 1, 0.001)
    T.near(d[5], 1, 0.001)
    T.press("8")
    T.wait(200)
    T.equal(#T.events("fruitbridge.touch.toggle"), 1)
    vise.events.emit("fruitbridge.cursor", {on=true, x=288, y=512, down=true})
    T.fake("MISC::GET_FRAME_COUNT", "i32", 5000)
    T.wait(60)
    local all = T.calls("GRAPHICS::_DRAW_SCRIPT_SPRITE_WITH_UV", "u64,u32,f32,f32,f32,f32")
    local dot = all[#all]
    T.near(dot[3], 0.5, 0.03)
    T.near(dot[4], 0.5, 0.03)
    T.press("F12")
    T.wait(100)
    T.equal(#T.events("fruitbridge.large.toggle"), 1)
    vise.events.emit("fruitbridge.cursor", {on=false})
    vise.events.emit("fruitbridge.large", {on=true})
    for n = 1, 4 do
        T.fake("MISC::GET_FRAME_COUNT", "i32", 5000 + n)
        T.wait(50)
    end
    local big = T.calls("GRAPHICS::_DRAW_SCRIPT_SPRITE_WITH_UV", "u64,u32,f32,f32,f32,f32")
    local seen = false
    for _, b in big do -- In the middle, 1000 of 1080 units high and 562.5 of 1920 wide.
        if math.abs(b[6] - 1000/1080) < .001 and math.abs(b[5] - 562.5/1920) < .001 and math.abs(b[3] - .5) < .001 then seen = true end
    end
    T.equal(seen, true)
    -- The controller plays in Android: B does not close the app, up opens no menu.
    local closes = #T.events("fruitbridge.screen.close")
    T.pad_hold("B")
    T.pad_hold("DPAD_UP")
    T.pad_axis("LY", 1)
    T.pad_axis("RT", 1)
    T.wait(300)
    local pads = T.events("fruitbridge.pad")
    T.equal(pads[#pads].payload.s, "2050,0,-32767,0,0,0,255")
    local count = #pads
    T.wait(200)
    T.equal(#T.events("fruitbridge.pad"), count) -- Nothing new, nothing sent.
    vise.events.emit("fruitbridge.large", {on=false})
    T.wait(200)
    T.equal(#T.events("fruitbridge.screen.close"), closes) -- Still held from before.
    T.pad_release("B")
    T.pad_release("DPAD_UP")
    T.pad_axis("LY", 0)
    T.pad_axis("RT", 0)
    T.wait(100)
    vise.events.emit("fruitbridge.large", {on=true})
    T.pad_hold("LS")
    T.pad_hold("RS")
    local toggles = #T.events("fruitbridge.large.toggle")
    T.wait(3500)
    T.equal(#T.events("fruitbridge.large.toggle"), toggles)
    T.wait(800)
    T.equal(#T.events("fruitbridge.large.toggle"), toggles + 1)
    vise.events.emit("fruitbridge.large", {on=false})
    T.pad_release("LS")
    T.pad_release("RS")
    T.wait(100)
    -- An app films: the game's camera turns and comes back, also when nobody repeats it.
    T.fake("ENTITY::GET_ENTITY_COORDS", "v3", 10, 20, 30)
    T.fake("ENTITY::GET_ENTITY_BONE_INDEX_BY_NAME", "i32", 4)
    T.fake("ENTITY::GET_WORLD_POSITION_OF_ENTITY_BONE", "v3", 10, 20, 30.7)
    T.fake("ENTITY::GET_ENTITY_FORWARD_VECTOR", "v3", 0, 1, 0)
    T.fake("CAMERA::CREATE_CAMERA_WITH_PARAMS", "i32", 8)
    vise.events.emit("fruitbridge.live", {lens=2, mic=0})
    T.wait(200)
    T.logged("FruitBridge: front camera opened")
    vise.events.emit("fruitbridge.live", {lens=1, mic=1})
    T.wait(200)
    T.equal(T.log_count("FruitBridge: camera closed"), 1) -- The back camera shares the game as it is.
    T.equal(#T.calls("CAMERA::DESTROY_CAM", "i32,b"), 1)
    vise.events.emit("fruitbridge.live", {lens=2, mic=1})
    T.wait(200)
    T.wait(2200)
    T.equal(T.log_count("FruitBridge: camera closed"), 2)
    T.equal(#T.calls("CAMERA::DESTROY_CAM", "i32,b"), 2)
    T.press("F5")
    T.wait(100)
    T.equal(#T.events("fruitbridge.microphone"), 1)
    vise.events.emit("test.phone_closed")
    T.wait(200)
    T.logged("FruitBridge: closed (phone closed)")
    T.equal(#T.events("fruitbridge.screen.close"), 4)
    T.equal(#T.calls("GRAPHICS::_DEALLOCATE_RENDER_TARGET", "i32"), 1)
    T.press("6") -- Stowed: playback keys still work.
    T.wait(100)
    T.equal(#T.events("fruitbridge.media"), 1)
    -- What the game's phone gets reaches Android, and is not announced twice.
    vise.events.emit("vise.phone.sms_received", {name="Manny", body="Hi"})
    vise.events.emit("vise.phone.call_started", {name="Manny", direction="out"})
    T.wait(100)
    local texts = T.events("fruitbridge.text")
    T.equal(#texts, 1)
    T.equal(texts[1].payload.s, "14d616e6e790a4869")
    vise.events.emit("fruitbridge.note", {s="4d616e6e790a4869"})
    T.wait(100)
    local function drawn() -- Only the last calls are kept: the last one tells whether there was another.
        local all = T.calls("GRAPHICS::_DRAW_SCRIPT_SPRITE_WITH_UV", "u64,u32,f32,f32,f32,f32")
        return table.concat(all[#all], " ")
    end
    local function frames(from)
        for n = from, from + 3 do T.fake("MISC::GET_FRAME_COUNT", "i32", n); T.wait(50) end
    end
    local nothing = drawn()
    frames(7000)
    T.equal(drawn(), nothing)
    vise.events.emit("fruitbridge.note", {s="416e610a486f6c61"}) -- Ana: Hola. A card of our own.
    frames(7100)
    T.equal(drawn() ~= nothing, true)
    T.equal(#T.events("test.notice"), 0)
    -- Another alphabet: the game's own notice, here a stand-in. 100 times n with a tilde.
    vise.events.emit("fruitbridge.note", {s="e38182e381840a" .. string.rep("c3b1", 100)})
    T.wait(100)
    T.equal(#T.events("test.notice"), 1)
    T.equal(T.events("test.notice")[1].payload.t, "\227\129\130\227\129\132|" .. string.rep("\195\177", 58) .. "...")
    vise.events.emit("test.launch") -- Goes straight back to Android.
    T.wait(1000)
    T.equal(#T.events("fruitbridge.screen.open"), 5)
    -- Landscape: small on the phone, and in a window beside it. The cursor follows.
    vise.events.emit("fruitbridge.status", {state="live", brightness=75, turn=1, beside=true})
    vise.events.emit("fruitbridge.cursor", {on=true, x=144, y=256, down=false})
    for n = 1, 4 do
        T.fake("MISC::GET_FRAME_COUNT", "i32", 9000 + n)
        vise.events.emit("fruitbridge.frame", {key="0x0000000000001234", name="fruitbridge_wide_" .. n, w=1024, h=576})
        T.wait(50)
    end
    local small, window, finger = false, false, false
    local function near(a, b) return math.abs(a - b) < .002 end
    for _, b in T.calls("GRAPHICS::_DRAW_SCRIPT_SPRITE_WITH_UV", "u64,u32,f32,f32,f32,f32") do
        if near(b[5], 1) and near(b[3], .5) and near(b[4], .5) and near(b[6], (1080 * 690 / 1206) * 576 / 1024 / 1080) then small = true end
        if near(b[5], .36) and near(b[6], 1920 * .36 * 576 / 1024 / 1080) then window = true end
        if b[5] < .03 and math.abs(b[3] - (1920 - 1920 * .36 - 13 + 1920 * .36 * .25) / 1920) < .01 and math.abs(b[4] - .5 - .25 * 1920 * .36 * 576 / 1024 / 1080) < .01 then finger = true end
    end
    T.equal(small, true)
    T.equal(window, true)
    T.equal(finger, true)
    vise.events.emit("fruitbridge.cursor", {on=false})
    local turns = #T.events("fruitbridge.turn")
    T.press("9")
    T.wait(100)
    T.equal(#T.events("fruitbridge.turn"), turns + 1)
    -- Where the player chooses the keys, the mod tells what was pressed, and the usual ones do nothing.
    local before = #T.events("fruitbridge.media")
    vise.events.emit("fruitbridge.keys", {s="next=N\nmenu=M"})
    T.wait(100)
    T.press("7")
    T.wait(100)
    T.equal(#T.events("fruitbridge.media"), before)
    vise.events.emit("fruitbridge.key", {s="next"})
    T.wait(200)
    T.equal(#T.events("fruitbridge.media"), before + 1)
    -- Tab is not the menu's any more, but on Windows the controller still opens it.
    local closed = #T.events("fruitbridge.screen.close")
    T.press("TAB")
    T.pad_press("DPAD_UP")
    T.wait(100)
    T.equal(#T.events("fruitbridge.screen.close"), closed)
    vise.events.emit("fruitbridge.keys", {s="buttons=script\nmenu=M"})
    T.press("TAB")
    T.wait(100)
    T.equal(#T.events("fruitbridge.screen.close"), closed)
    T.hold("UP")
    T.pad_press("DPAD_UP")
    T.wait(100)
    T.release("UP")
    T.equal(#T.events("fruitbridge.screen.close"), closed) -- An arrow that a port shows as a controller.
    T.wait(100)
    T.pad_press("DPAD_UP")
    T.wait(100)
    T.equal(#T.events("fruitbridge.screen.close"), closed + 1)
    -- The list of microphones.
    vise.events.emit("fruitbridge.microphones.list", {s="System default\nHeadset", picked=1})
    T.press("DOWN")
    T.wait(100)
    T.press("DOWN")
    T.wait(100)
    T.press("ENTER")
    T.wait(100)
    T.press("DOWN")
    T.wait(100)
    T.press("ENTER")
    T.wait(100)
    local picks = T.events("fruitbridge.microphone.pick")
    T.equal(#picks, 1)
    T.equal(picks[1].payload.s, "2")
    -- The USB phone has the large window too.
    T.press("UP")
    T.wait(100)
    T.press("UP")
    T.wait(100)
    T.press("ENTER")
    T.wait(100)
    local larges = #T.events("fruitbridge.large.toggle")
    vise.events.emit("fruitbridge.key", {s="large"})
    T.wait(100)
    T.equal(#T.events("fruitbridge.large.toggle"), larges + 1)
    -- On a 3D phone that turns, the picture lies on its side and fills it, without a window.
    vise.events.emit("fruitbridge.status", {state="live", brightness=75, turn=1, beside=false})
    vise.events.emit("fruitbridge.large", {on=false})
    vise.events.emit("fruitbridge.cursor", {on=true, x=144, y=256, down=false})
    for n = 1, 4 do
        T.fake("MISC::GET_FRAME_COUNT", "i32", 12000 + n)
        vise.events.emit("fruitbridge.frame", {key="0x0000000000001234", name="fruitbridge_android_" .. n, w=576, h=1024})
        T.wait(50)
    end
    local full, side, point = false, false, false
    local drawn = T.calls("GRAPHICS::_DRAW_SCRIPT_SPRITE_WITH_UV", "u64,u32,f32,f32,f32,f32")
    for i, b in drawn do
        if i > #drawn - 25 then -- Only the last ones are kept.
            if near(b[5], 1) and near(b[6], 1) then full = true end
            if near(b[5], .36) then side = true end
            if b[5] < .06 and math.abs(b[3] - .25) < .02 and math.abs(b[4] - .25) < .02 then point = true end
        end
    end
    T.equal(full, true)
    T.equal(side, false)
    T.equal(point, true)
    -- A USB phone turns by hand too.
    local by_hand = #T.events("fruitbridge.turn")
    vise.events.emit("fruitbridge.key", {s="rotate"})
    T.wait(100)
    T.equal(#T.events("fruitbridge.turn"), by_hand + 1)
    -- Pairing over Wi-Fi: Enter while a phone is waited for, then its six digits.
    vise.events.emit("fruitbridge.cursor", {on=false})
    vise.events.emit("fruitbridge.status", {state="waiting"})
    T.wait(100)
    T.press("ENTER")
    T.wait(100)
    -- 1 is the D-pad's up too on some ports, and stays down a little longer there.
    T.hold("1")
    T.pad_hold("DPAD_UP")
    T.wait(60)
    T.release("1")
    T.wait(60)
    T.pad_release("DPAD_UP")
    T.wait(60)
    for digit = 2, 5 do T.press(tostring(digit)); T.wait(60) end
    T.equal(#T.events("fruitbridge.pair"), 0)
    T.press("6")
    T.wait(100)
    T.equal(#T.events("fruitbridge.pair"), 1)
    T.equal(T.events("fruitbridge.pair")[1].payload.s, "123456")
    vise.events.emit("fruitbridge.paired", {s="3"}) -- Not accepted: once more.
    T.wait(100)
    for digit = 1, 6 do T.press("7"); T.wait(60) end
    T.equal(T.events("fruitbridge.pair")[2].payload.s, "777777")
    -- The keys for notifications and calls, with the phone stowed.
    vise.events.emit("test.phone_closed")
    vise.events.emit("fruitbridge.keys", {s="buttons=script\nanswer=PageUp\nanswer#=33:0:0\ndecline=PageDown\ndecline#=34:0:0\ncontroller=2"})
    T.wait(200)
    local answers = 0
    local function said(what)
        T.wait(100)
        local all = T.events("fruitbridge.answer")
        answers += 1
        T.equal(#all, answers)
        T.equal(all[answers].payload.s, what)
    end
    vise.events.emit("fruitbridge.ring", {s="70416e610a4869"}) -- With both keys, and PlayStation's buttons.
    frames(20000)
    T.equal(T.log_count("FruitBridge: card failed"), 0)
    vise.events.emit("fruitbridge.key", {s="answer"})
    said("accept")
    vise.events.emit("fruitbridge.key", {s="decline"})
    said("decline")
    -- A controller's L1 with the D-pad, which the game does not get then.
    local function kept() -- Whether the script keeps the weapon wheel from the game.
        local n = 0
        for _, call in T.calls("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b") do if call[2] == vise.joaat("INPUT_OPEN_WHEEL_MENU") then n += 1 end end
        return n > 0
    end
    local function both(button)
        T.pad_hold("LB"); T.wait(60)
        T.pad_hold(button); T.wait(200)
        T.pad_release(button); T.pad_release("LB"); T.wait(60)
    end
    vise.events.emit("fruitbridge.ring", {s="70416e610a4869"})
    T.pad_press("DPAD_RIGHT") -- Not without L1.
    T.wait(100)
    T.equal(#T.events("fruitbridge.answer"), answers)
    both("DPAD_RIGHT")
    said("accept") -- Once, however long it is held.
    T.equal(kept(), true)
    both("DPAD_LEFT")
    said("decline")
    -- The cards show the buttons of what is in the player's hands. A port that turns the keyboard
    -- into a controller is still a keyboard.
    local function pad()
        vise.events.emit("test.hands", {})
        T.wait(60)
        local all = T.events("test.hands_are")
        return all[#all].payload.pad
    end
    T.wait(600)
    T.pad_press("A"); T.wait(100)
    T.equal(pad(), true)
    T.press("W"); T.wait(100)
    T.equal(pad(), false)
    T.hold("CTRL"); T.pad_hold("B"); T.wait(100) -- As LarpCity does, and a little longer.
    T.release("CTRL"); T.wait(100); T.pad_release("B"); T.wait(100)
    T.equal(pad(), false)
    T.hold("W"); T.pad_axis("LY", 1); T.wait(1000); T.release("W"); T.wait(60); T.pad_axis("LY", 0); T.wait(100)
    T.pad_axis("RX", 1); T.wait(800); T.pad_axis("RX", 0) -- The mouse.
    T.equal(pad(), false)
    T.pad_axis("LX", -1); T.wait(600); T.pad_axis("LX", 0)
    T.equal(pad(), true)
    -- L1 on its own is held back only for a moment, and Tab as L1 not at all.
    local function forget() -- Only the last 64 calls are kept.
        for _ = 1, 64 do vise.native.call("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b->", 0, 1, false) end
    end
    local function blocked()
        local n = 0
        for _, call in T.calls("PAD::DISABLE_CONTROL_ACTION", "i32,u32,b") do if call[2] == vise.joaat("INPUT_CHARACTER_WHEEL") then n += 1 end end
        return n
    end
    vise.events.emit("fruitbridge.ring", {s="70416e610a4869"})
    forget()
    T.hold("TAB"); T.pad_hold("LB"); T.wait(200)
    T.equal(blocked(), 0)
    T.pad_release("LB"); T.release("TAB"); T.wait(100)
    T.pad_hold("LB"); T.wait(200)
    T.equal(blocked() > 0, true)
    T.wait(400); forget(); T.wait(200)
    T.equal(blocked(), 0)
    T.pad_release("LB"); T.wait(60)
    vise.events.emit("fruitbridge.ring", {s="61416e610a4869"}) -- A call of an app is only opened.
    T.wait(100)
    both("DPAD_LEFT")
    T.equal(#T.events("fruitbridge.answer"), answers)
    vise.events.emit("fruitbridge.ring", {s=""})
    T.wait(100)
    both("DPAD_RIGHT") -- Nothing to answer: the game's.
    T.equal(#T.events("fruitbridge.answer"), answers)
    -- Opening a notification takes the phone out. From the camera of an idle player a step comes first.
    local function pushes(action)
        local n = 0
        for _, call in T.calls("PAD::SET_CONTROL_VALUE_NEXT_FRAME", "i32,u32,f32") do if call[2] == action then n += 1 end end
        return n
    end
    T.fake("CAMERA::IS_CINEMATIC_IDLE_CAM_RENDERING", "b", true)
    vise.events.emit("fruitbridge.note", {s="416e610a486f6c61"})
    both("DPAD_RIGHT")
    said("open")
    T.wait(500)
    T.equal(pushes(0x4D8FB4C1) > 0, true)
    T.equal(pushes(0x4CF871D0), 0)
    T.fake("CAMERA::IS_CINEMATIC_IDLE_CAM_RENDERING", "b", false)
    T.wait(1200)
    T.equal(pushes(0x4CF871D0) > 0, true)
    local shows = #T.events("fruitbridge.screen.open")
    vise.events.emit("test.phone_out")
    T.wait(600)
    T.equal(#T.events("fruitbridge.screen.open"), shows + 1)
end)
