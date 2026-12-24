// SPDX-License-Identifier: GPL-3.0-or-later
// Feeds gestures straight in. The real mouse is not read or moved.
#define FRUITBRIDGE_PIPE L"\\\\.\\pipe\\FruitBridge_Input_test" // Never the one of an open game.
#include "../plugin/touch.hpp"
#include <cstdio>
#include <vector>
static int failed;
static void check(bool ok, const char* what) { printf("%s %s\n", ok ? "ok  " : "FAIL", what); failed += !ok; }
static int fake_key;
static UINT WINAPI fake_data(HRAWINPUT, UINT, void* data, UINT*, UINT) {
    auto& r = *static_cast<RAWINPUT*>(data);
    r = {};
    r.header.dwType = RIM_TYPEMOUSE; r.header.dwSize = sizeof r;
    if (fake_key) {
        r.header.dwType = RIM_TYPEKEYBOARD;
        r.data.keyboard.MakeCode = 17; r.data.keyboard.VKey = 'W'; r.data.keyboard.Flags = fake_key == 2 ? RI_KEY_BREAK : 0;
        return sizeof r;
    }
    r.data.mouse.lLastX = 40; r.data.mouse.usButtonFlags = RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_UP;
    return sizeof r;
}
int main() {
    if (GetTickCount64() == 0) { UINT n{}; GetRawInputData(nullptr, 0, nullptr, &n, 0); } // Gives this program the import.
    HANDLE pipe = CreateNamedPipeW(FRUITBRIDGE_PIPE, PIPE_ACCESS_INBOUND, PIPE_WAIT, 1, 0, 65536, 0, nullptr);
    std::vector<touch::Packet> got;
    std::thread reader([&] {
        ConnectNamedPipe(pipe, nullptr);
        touch::Packet p; DWORD n;
        while (ReadFile(pipe, &p, sizeof p, &n, nullptr) && n == sizeof p) got.push_back(p);
    });
    touch::sender = std::thread(touch::send); // No mouse hook in this test.
    using namespace touch;
    static unsigned doing = 0;
    takes = [] { return large ? 1u << LargeKey | 1u << MicrophoneKey : doing; };
    bound[LargeKey] = VK_F12; bound[MicrophoneKey] = VK_F5; bound[NextKey] = '7'; bound[MenuKey] = VK_TAB;
    check(!handle(WM_LBUTTONUP, 0, 0), "a release from before stays with the game");
    on = true;
    handle(WM_MOUSEMOVE, -5000, 12);
    check(x == 0 && y == 524, "the cursor stays on the screen");
    handle(WM_MOUSEMOVE, 100, 0);
    handle(WM_LBUTTONDOWN, 0, 0);
    Sleep(50);
    handle(WM_MOUSEMOVE, 10, 20);
    Sleep(50);
    handle(WM_LBUTTONUP, 0, 0);
    handle(WM_RBUTTONDOWN, 0, 0);
    handle(WM_MBUTTONDOWN, 0, 0);
    handle(WM_LBUTTONDOWN, 0, 0);
    // While an app uses a camera, the right button turns it. Only a click goes back.
    looking = true;
    const int place = x;
    check(handle(WM_RBUTTONDOWN, 0, 0) && handle(WM_MOUSEMOVE, 30, -7) && handle(WM_RBUTTONUP, 0, 0), "turning the camera stays away from the game");
    check(look_x.exchange(0) == 30 && look_y.exchange(0) == -7 && x == place, "the cursor waits while the camera turns");
    looking = false;
    raw_data = fake_data;
    RAWINPUT r; UINT size = sizeof r;
    game_data(nullptr, RID_INPUT, &r, &size, sizeof r.header);
    check(r.data.mouse.lLastX == 0 && r.data.mouse.usButtonFlags == RI_MOUSE_RIGHT_BUTTON_UP, "the game sees no movement or click");
    set(false);
    Sleep(50);
    const auto first = got;
    game_data(nullptr, RID_INPUT, &r, &size, sizeof r.header);
    check(r.data.mouse.lLastX == 40, "the game gets its mouse back");
    // The large window, straight into the filter: the real keyboard is not read.
    Sleep(50);
    got.clear();
    check(!press('T', 20, false, true, false), "keys stay with the game outside the large window");
    check(!press('7', 8, false, true, false) && !press('7', 8, false, false, false), "a hotkey that does nothing is the game's");
    doing = 1u << NextKey;
    check(press('7', 8, false, true, false) && press('7', 8, false, true, false) && pressed.exchange(0) == 1u << NextKey, "a hotkey counts once, however long it is held");
    fake_key = 1; game_data(nullptr, RID_INPUT, &r, &size, sizeof r.header); fake_key = 0;
    check(r.data.keyboard.VKey == 'W', "the game keeps its other keys meanwhile");
    doing = 0;
    check(press('7', 8, false, false, false) && keeping == 0 && !pressed, "its release is not the game's either");
    turned = 1; x = 100; y = 100; handle(WM_MOUSEMOVE, 10, 3);
    check(x == 97 && y == 110, "the cursor follows a turned Android");
    turned = 3; handle(WM_MOUSEMOVE, 10, 3);
    check(x == 100 && y == 100, "both ways");
    turned = 0;
    set_large(true);
    check(press(VK_F5, 63, false, true, false) && press(VK_F5, 63, false, false, false) && pressed.exchange(0) == 1u << MicrophoneKey, "the microphone's key works in the large window");
    check(on && large, "the large window brings the cursor");
    check(!press('T', 20, false, false, false), "a key pressed before is released in the game");
    check(press('W', 17, false, true, false) && press('W', 17, false, true, false) && press(VK_UP, 0x48, true, true, false), "Android takes the keys");
    check(!press(VK_TAB, 15, false, true, true) && !press(VK_LWIN, 0x5B, true, true, false) && !press(VK_VOLUME_UP, 0x30, true, true, false), "Alt+Tab, Windows and the PC's volume still work");
    const auto raw_key = [&](int kind) { fake_key = kind; game_data(nullptr, RID_INPUT, &r, &size, sizeof r.header); fake_key = 0; return r.data.keyboard.VKey; };
    check(raw_key(1) == 0xFF && raw_key(2) == 'W', "the game sees releases, not presses");
    check(press('W', 17, false, false, false), "a release goes to Android");
    check(press(VK_F12, 88, false, true, false) && !large && !on, "F12 closes it and the cursor goes too");
    check(press(VK_F12, 88, false, true, false) && press(VK_UP, 0x48, true, true, false) && press(VK_UP, 0x48, true, false, false) && press(VK_F12, 88, false, false, false),
        "held keys stay hidden until they are up");
    check(keeping == 0 && !press('W', 17, false, true, false) && raw_key(1) == 'W', "then the game has its keyboard back");
    on = true; set_large(true); set_large(false);
    check(on, "a cursor that was on before stays");
    set_large(true); set(false);
    check(!large && !on, "leaving the game closes everything");
    capturing = true; stale[VK_RETURN] = true;
    check(!press(VK_RETURN, 28, false, true, false) && !captured && !press(VK_RETURN, 28, false, false, false), "the key that chose the row is not taken");
    check(press('G', 34, false, true, false) && captured == DWORD('G') && press('G', 34, false, false, false), "the next one is, and nobody else sees it");
    capturing = false;
    check(!press('G', 34, false, true, false), "afterwards it is the game's");
    Sleep(50);
    const Packet expected[]{{KeyDown, 17}, {KeyDown, 103}, {KeyUp, 17}, {KeyUp, 103}};
    std::erase_if(got, [](const Packet& packet) { return packet.kind == PadOff; }); // One per closed window.
    bool typed = got.size() == 4;
    for (size_t i = 0; typed && i < 4; ++i) typed = got[i].kind == expected[i].kind && got[i].x == expected[i].x;
    check(typed, "Android gets each key once and none stays down");
    got = first;
    void** slot = import_slot("GetRawInputData");
    void* before = slot ? *slot : nullptr;
    check(filter() == 1 && *slot == reinterpret_cast<void*>(&game_data) && unfilter() && *slot == before, "the filter goes in and out cleanly");
    stop();
    reader.join();
    const uint32_t kinds[]{Down, Move, Up, Back, Home, Down, Cancel};
    bool same = got.size() == 7;
    for (size_t i = 0; same && i < 7; ++i) same = got[i].kind == kinds[i];
    check(same && got[0].x == 100 && got[1].x == 110 && got[1].y == 544, "tap, drag, Back, Home and an interrupted press arrive in order");
    return failed;
}
