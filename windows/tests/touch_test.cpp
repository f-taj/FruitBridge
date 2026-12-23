// SPDX-License-Identifier: GPL-3.0-or-later
// Feeds gestures straight in. The real mouse is not read or moved.
#include "../plugin/touch.hpp"
#include <cstdio>
#include <vector>
static int failed;
static void check(bool ok, const char* what) { printf("%s %s\n", ok ? "ok  " : "FAIL", what); failed += !ok; }
static UINT WINAPI fake_data(HRAWINPUT, UINT, void* data, UINT*, UINT) {
    auto& r = *static_cast<RAWINPUT*>(data);
    r = {};
    r.header.dwType = RIM_TYPEMOUSE; r.header.dwSize = sizeof r;
    r.data.mouse.lLastX = 40; r.data.mouse.usButtonFlags = RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_RIGHT_BUTTON_UP;
    return sizeof r;
}
int main() {
    if (GetTickCount64() == 0) { UINT n{}; GetRawInputData(nullptr, 0, nullptr, &n, 0); } // Gives this program the import.
    HANDLE pipe = CreateNamedPipeW(L"\\\\.\\pipe\\FruitBridge_Input_v1", PIPE_ACCESS_INBOUND, PIPE_WAIT, 1, 0, 65536, 0, nullptr);
    std::vector<touch::Packet> got;
    std::thread reader([&] {
        ConnectNamedPipe(pipe, nullptr);
        touch::Packet p; DWORD n;
        while (ReadFile(pipe, &p, sizeof p, &n, nullptr) && n == sizeof p) got.push_back(p);
    });
    touch::sender = std::thread(touch::send); // No mouse hook in this test.
    using namespace touch;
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
    raw_data = fake_data;
    RAWINPUT r; UINT size = sizeof r;
    game_data(nullptr, RID_INPUT, &r, &size, sizeof r.header);
    check(r.data.mouse.lLastX == 0 && r.data.mouse.usButtonFlags == RI_MOUSE_RIGHT_BUTTON_UP, "the game sees no movement or click");
    set(false);
    game_data(nullptr, RID_INPUT, &r, &size, sizeof r.header);
    check(r.data.mouse.lLastX == 40, "the game gets its mouse back");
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
