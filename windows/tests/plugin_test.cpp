// SPDX-License-Identifier: GPL-3.0-or-later
#include <windows.h>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <initializer_list>
#include <map>
#include <string>
#include <vise.h>
#include <vise/game_ui.hpp>
#include "../plugin/touch.hpp"
extern "C" {
__declspec(dllimport) extern unsigned uploads, bad_uploads, last_pixel, last_width;
__declspec(dllimport) extern DWORD upload_thread;
__declspec(dllimport) int VISE_CALL vise_core_get_gameui_api(void*, uint32_t);
}
static vise_tick_fn tick;
static std::map<std::string, vise_event_fn> events;
static std::string states, note, keys, list, loud, logged;
static uint8_t (*detour)(float*, uintptr_t, uint8_t);
static void (*pose)(uintptr_t, uintptr_t, uintptr_t);
static uint8_t game[0x04FAA700]; // As far as the functions of the game.
// The phone, and a body whose class gives a skeleton that is not as known.
static uint64_t skeleton[0x40], methods[0x20], *body[1]{methods};
static unsigned looked, sought, posings;
static uintptr_t find_entity(const void* handle) { return *static_cast<const uint8_t*>(handle) == 1 ? 0x1234 : uintptr_t(body); }
static uintptr_t skeleton_of(uintptr_t) { ++looked; return uintptr_t(skeleton); }
static uint8_t find_bone(uintptr_t, uint32_t, int32_t*) { ++sought; return 0; }
// Puts a function in the game: it begins as there, and goes on to a stand-in.
static void put(uint32_t at, std::initializer_list<uint8_t> start, std::initializer_list<uint8_t> undo, const void* to) {
    uint8_t* code = game + at;
    for (const auto& part : {start, undo}) { std::copy(part.begin(), part.end(), code); code += part.size(); }
    code[0] = 0x48; code[1] = 0xB8; memcpy(code + 2, &to, 8); code[10] = 0xFF; code[11] = 0xE0;
    DWORD before{};
    VirtualProtect(game + at, 64, PAGE_EXECUTE_READWRITE, &before);
}
static unsigned frames, breaks;
static int failed;
static void check(bool ok, const char* what) { printf("%s %s\n", ok ? "ok  " : "FAIL", what); failed += !ok; }
static void send(const char* name, const char* json = "{}") { events.at(name)(nullptr, {name, strlen(name)}, {json, strlen(json)}); }
static void run(DWORD ms) { for (auto end = GetTickCount64() + ms; GetTickCount64() < end; Sleep(16)) tick(nullptr, 0.016); }
// The keyboard as the game reads it. Real keys are not read: every reading is this one.
static USHORT reading;
static UINT WINAPI fake_data(HRAWINPUT, UINT, void* data, UINT*, UINT) {
    auto& r = *static_cast<RAWINPUT*>(data);
    r = {};
    r.header.dwType = RIM_TYPEKEYBOARD; r.header.dwSize = sizeof r;
    r.data.keyboard.VKey = reading;
    return sizeof r;
}
// Whether a key is Android's now: then the game does not see it.
static bool taken(int vk) {
    run(100);
    RAWINPUT r; UINT size = sizeof r;
    reading = USHORT(vk);
    GetRawInputData(nullptr, RID_INPUT, &r, &size, sizeof r.header);
    return r.data.keyboard.VKey == 0xFF;
}
static void tell(const char* text, DWORD size) { // As the receiver does.
    const auto slot = CreateFileW((L"\\\\.\\mailslot\\FruitBridge_Notes_" + std::to_wstring(GetCurrentProcessId())).c_str(),
        GENERIC_WRITE, FILE_SHARE_READ, nullptr, OPEN_EXISTING, 0, nullptr);
    DWORD wrote{};
    WriteFile(slot, text, size, &wrote, nullptr);
    CloseHandle(slot);
    run(200);
}
int main() {
    if (void** slot = touch::import_slot("GetRawInputData")) touch::swap(slot, reinterpret_cast<void*>(&fake_data));
    LoadLibraryW(L"vise-menu.asi");
    vise_gameui_api_v1 probe; vise_core_get_gameui_api(&probe, sizeof probe); // Keeps the stand-in loaded.
    DeleteFileW(L"FruitBridge\\ran-once"); DeleteFileW(L"FruitBridge\\receiver.log");
    vise_host_api_v1 h{};
    h.size = sizeof h; h.abi_major = VISE_ABI_MAJOR; h.abi_minor = VISE_ABI_MINOR;
    h.log = [](void*, vise_log_level_t, vise_str_view_t m) { printf("log  %.*s\n", int(m.len), m.data); logged.append(m.data, m.len) += '\n'; };
    h.register_tick = [](void*, vise_tick_fn f, void*, vise_handle_t* o) { tick = f; *o = {1, 1}; return VISE_OK; };
    h.unregister_tick = [](void*, vise_handle_t) { return VISE_OK; };
    h.subscribe_event = [](void*, vise_str_view_t n, vise_event_fn f, void*, vise_handle_t* o) { events[{n.data, n.len}] = f; *o = {2, 1}; return VISE_OK; };
    h.unsubscribe_event = [](void*, vise_handle_t) { return VISE_OK; };
    h.emit_event = [](void*, vise_str_view_t n, vise_str_view_t j, uint32_t) {
        const std::string name(n.data, n.len), json(j.data, j.len);
        if (breaks && name == "fruitbridge.live") { --breaks; throw 1; }
        if (name == "fruitbridge.frame") { if (!frames++) printf("frame %s\n", json.c_str()); }
        else if (name == "fruitbridge.note") note += json;
        else if (name == "fruitbridge.keys") keys = json;
        else if (name == "fruitbridge.microphones.list") list = json;
        else if (name == "fruitbridge.loud") loud += json;
        else states += json;
        return VISE_OK;
    };
    DeleteFileW(L"FruitBridge\\microphone"); DeleteFileW(L"FruitBridge\\FruitBridge.ini");
    h.target_image = [](void*, vise_target_image_info_v1* o) { o->base_address = uint64_t(game); o->image_size = sizeof game; o->coff_timestamp = 0x6AF783D4; return VISE_OK; };
    h.register_hook = [](void*, const vise_hook_desc_v1* d, vise_handle_t* o) {
        if (d->expected_len != 19) return VISE_ERR_INVALID_ARG;
        if (d->target_rva == 0x04DA5740) {
            pose = reinterpret_cast<decltype(pose)>(d->detour);
            *d->original = reinterpret_cast<void*>(+[](uintptr_t, uintptr_t, uintptr_t) { ++posings; });
            *o = {4, 1};
            return VISE_OK;
        }
        if (d->target_rva != 0x04FAA640) return VISE_ERR_INVALID_ARG;
        detour = reinterpret_cast<decltype(detour)>(d->detour);
        *d->original = reinterpret_cast<void*>(+[](float* out, uintptr_t, uint8_t) -> uint8_t { for (int i = 0; i < 16; ++i) out[i] = float(i % 5 == 0); return 1; });
        *o = {3, 1};
        return VISE_OK;
    };
    h.unregister_hook = [](void*, vise_handle_t which) { if (which.id == 3) detour = nullptr; else pose = nullptr; return VISE_OK; };
    put(0x004372D0, {0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38},
        {0x48, 0x83, 0xC4, 0x38, 0x5B, 0x5F, 0x5E, 0x41, 0x5C, 0x41, 0x5E, 0x41, 0x5F}, reinterpret_cast<void*>(&find_entity));
    put(0x000746E0, {0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38},
        {0x48, 0x83, 0xC4, 0x38, 0x5B, 0x5D, 0x5F, 0x5E, 0x41, 0x5C, 0x41, 0x5D, 0x41, 0x5E, 0x41, 0x5F}, reinterpret_cast<void*>(&find_bone));
    put(0x04DA4E20, {0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xD8, 0, 0, 0}, {}, nullptr); // Never called here.
    put(0x00001000, {}, {}, reinterpret_cast<void*>(&skeleton_of));
    game[0x048AB436] = 0xE8;
    methods[0xA8 / 8] = uint64_t(game + 0x1000);
    HMODULE m = LoadLibraryW(L"FruitBridge.asi");
    if (!m) { printf("load failed %lu\n", GetLastError()); return 1; }
    const auto init = reinterpret_cast<vise_plugin_entry_fn>(GetProcAddress(m, "vise_plugin_init"));
    const auto shutdown = reinterpret_cast<vise_plugin_shutdown_fn>(GetProcAddress(m, "vise_plugin_shutdown"));
    vise_plugin_info_v1 info{};
    check(init(&h, &info) == VISE_OK, "loads");
    run(600);
    check(uploads == 0 && GetFileAttributesW(L"FruitBridge\\receiver.log") == INVALID_FILE_ATTRIBUTES, "does nothing until the app opens");
    if (const auto sony = keys.find("controller=2"); sony != keys.npos) keys[sony + 11] = '0'; // This PC may have a PlayStation one.
    check(keys == R"({"s":"buttons=script\nlarge=F12\nlarge#=123:0:0\nmicrophone=F5\nmicrophone#=116:0:0\nmenu=Tab / D-pad up\nmenu#=9:0:0\ntouch=8\ntouch#=56:0:0\nrotate=9\nrotate#=57:0:0)"
        R"(\nvolume_down=3\nvolume_down#=51:0:0\nvolume_up=4\nvolume_up#=52:0:0\nprevious=5\nprevious#=53:0:0\nplay_pause=6\nplay_pause#=54:0:0\nnext=7\nnext#=55:0:0)"
        R"(\nanswer=PageUp\nanswer#=33:0:1536\ndecline=PageDown\ndecline#=34:0:1280\ncontroller=0"})", "tells the usual keys");
    auto* menu = GetModuleHandleW(L"vise-menu.asi");
    using Label = const char* (*)(int);
    using Choose = void (*)(int, int);
    const auto label = reinterpret_cast<Label>(GetProcAddress(menu, "label"));
    const auto choose = reinterpret_cast<Choose>(GetProcAddress(menu, "choose"));
    check(!strcmp(label(0), "Brightness 75") && !strcmp(label(1), "Turn the 3D phone for landscape apps 1") && !strcmp(label(2), "Hold the turned phone with the fingers 1") && !strcmp(label(6), "Large window:   F12"), "has a page in VISE's menu");
    choose(0, 80); choose(3, 0);
    WritePrivateProfileStringW(L"Keys", L"Next", L"num4", L".\\FruitBridge\\FruitBridge.ini");
    WritePrivateProfileStringW(L"Keys", L"Previous", L"Ctrl+x", L".\\FruitBridge\\FruitBridge.ini");
    send("fruitbridge.microphones");
    run(600);
    check(keys.find(R"(\nprevious=\nprevious#=0:0:0\nplay_pause=6\nplay_pause#=54:0:0\nnext=num4\nnext#=100:0:0\n)") != keys.npos, "other keys work without a restart, and wrong ones are none");
    check(!strcmp(label(0), "Brightness 80") && !strcmp(label(3), "Android's notifications 0") && GetPrivateProfileIntW(L"Display", L"Brightness", 0, L".\\FruitBridge\\FruitBridge.ini") == 80, "a setting from VISE's menu is kept");
    choose(6, 0);
    check(!strcmp(label(6), "Large window:   press a key..."), "asks for a key");
    const auto close_menu = reinterpret_cast<void (*)()>(GetProcAddress(menu, "close_menu"));
    close_menu();
    run(1200);
    check(!strcmp(label(6), "Large window:   F12") && !strcmp(label(15), "Next:   num4") && !strcmp(label(17), "Decline Android call:   PageDown"), "and stops when the menu is closed");
    choose(18, 0);
    run(300);
    check(keys.find(R"(\nnext=7\n)") != keys.npos, "the usual keys come back");
    DeleteFileW(L"FruitBridge\\FruitBridge.ini");
    run(400); // Until it has noticed.
    check(list == R"({"s":"System default\nOne \"A\"\nTwo","picked":1})", list.c_str());
    send("fruitbridge.microphone.pick", R"({"s":"3"})");
    send("fruitbridge.microphone.pick", R"({"s":"9"})"); // There is none.
    run(100);
    char kept[9]{}; DWORD size{};
    const auto choice = CreateFileW(L"FruitBridge\\microphone", GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING, 0, nullptr);
    ReadFile(choice, kept, 8, &size, nullptr); CloseHandle(choice);
    check(!strcmp(kept, "in.b") && list.ends_with(R"("picked":3})"), "the picked microphone is kept");
    states.clear();
    HANDLE pipe = CreateNamedPipeW(L"\\\\.\\pipe\\FruitBridge_Input_v1", PIPE_ACCESS_INBOUND, PIPE_NOWAIT, 1, 0, 4096, 0, nullptr);
    send("fruitbridge.media", R"({"key":"next"})"); // Nothing is chosen yet: ignored.
    send("fruitbridge.screen.open");
    run(1500);
    check(uploads > 20 && frames == uploads, "pictures arrive");
    check(upload_thread == GetCurrentThreadId(), "uploads on the script thread");
    check((last_pixel & 0xFF) > 110 && (last_pixel & 0xFF) < 135 && (last_pixel >> 16 & 0xFF) < 5, "red stays red, in linear light at 75 %");
    run(7500); // The receiver has died, and comes back.
    check((last_pixel >> 16 & 0xFF) > 110 && (last_pixel & 0xFF) < 5, "recovers after the receiver dies");
    check(states == R"({"state":"waiting","brightness":75,"turn":0,"beside":false}{"state":"live","brightness":75,"turn":0,"beside":false}{"state":"waiting","brightness":75,"turn":0,"beside":false}{"state":"live","brightness":75,"turn":0,"beside":false})", states.c_str());
    send("fruitbridge.screen.close");
    run(100);
    const auto before = uploads;
    run(1000);
    check(uploads == before, "stowing the phone stops uploads");
    ConnectNamedPipe(pipe, nullptr);
    send("fruitbridge.media", R"({"key":"play_pause"})");
    run(200);
    unsigned packet[4]{}; DWORD got{}, more{};
    ReadFile(pipe, packet, sizeof packet, &got, nullptr);
    PeekNamedPipe(pipe, nullptr, 0, nullptr, &more, nullptr);
    check(got == 16 && packet[0] == 10 && more == 0, "playback keys work with the phone stowed");
    CloseHandle(pipe);
    send("fruitbridge.screen.open");
    run(1000);
    check(uploads > before + 15, "reopening resumes");
    // Virtual Android: another program, chosen by the menu.
    CreateDirectoryW(L"FruitBridge\\android", nullptr); CreateDirectoryW(L"FruitBridge\\android\\sdk", nullptr);
    CreateDirectoryW(L"FruitBridge\\android\\sdk\\emulator", nullptr);
    DeleteFileW(L"FruitBridge\\android\\sdk\\emulator\\emulator.exe"); DeleteFileW(L"FruitBridge\\powered-off");
    const auto visible = OpenEventW(SYNCHRONIZE, FALSE, (L"Local\\FruitBridge_Visible_" + std::to_wstring(GetCurrentProcessId())).c_str());
    check(WaitForSingleObject(visible, 0) == WAIT_OBJECT_0, "the visible event is set while Android shows");
    states.clear();
    send("fruitbridge.screen.open", R"({"provider":"virtual"})");
    run(1000);
    check(states.ends_with(R"({"state":"missing","brightness":75,"turn":0,"beside":false})"), "says when Virtual Android is not installed");
    CloseHandle(CreateFileW(L"FruitBridge\\android\\sdk\\emulator\\emulator.exe", GENERIC_WRITE, 0, nullptr, CREATE_NEW, 0, nullptr));
    run(6500);
    check(last_width == 1024 && last_pixel == 0xFFFFFFFF, "Virtual Android shows, and stands up in landscape");
    check(states.ends_with(R"("turn":1,"beside":true})"), "it has a window of its own then");
    send("fruitbridge.handset", R"({"s":"0102030405060708090a0b0c0d0e0f10"})");
    float m16[16]{};
    run(100);
    detour(m16, 0x1234, 0);
    check(m16[2] < -.05f && m16[2] > -.95f && looked == 0, "the 3D phone turns smoothly");
    run(800);
    check(detour && detour(m16, 0x1234, 0) && std::abs(m16[2] + 1) < .001f && std::abs(m16[8] - 1) < .001f && std::abs(m16[5] - 1) < .001f, "the 3D phone turns to the left");
    detour(m16, 0x1235, 0);
    check(m16[0] == 1 && m16[2] == 0, "nothing else does");
    check(last_width == 576 && states.ends_with(R"("turn":1,"beside":false})"), "then the picture lies on its side and needs no window");
    // Its hand: an arm that is not as known stays, and that is said once.
    send("fruitbridge.body", R"({"s":"0202030405060708090a0b0c0d0e0f10"})");
    run(300);
    const auto said = logged.find("arm is not known");
    check(looked > 5 && sought == 1 && said != logged.npos && logged.find("arm is not known", said + 1) == logged.npos, "an arm that is not known is looked at once, and told once");
    if (pose) pose(uintptr_t(skeleton), 0, 0);
    check(posings == 1 && detour(m16, 0x1234, 0) && std::abs(m16[2] + 1) < .001f, "and the phone turns all the same");
    choose(2, 0);
    run(400); // Until it has noticed.
    const auto then = looked;
    run(200);
    check(looked == then && !strcmp(label(2), "Hold the turned phone with the fingers 0"), "the hand can be left to the game");
    choose(2, 1);
    send("fruitbridge.handset", R"({"s":""})");
    run(400);
    check(last_width == 1024 && states.ends_with(R"("beside":true})"), "without the phone the window is back");
    send("fruitbridge.screen.close");
    check(WaitForSingleObject(visible, 0) == WAIT_TIMEOUT, "the visible event is off while stowed");
    // The keys for notifications and calls are Android's only while there is one.
    send("fruitbridge.paused", R"({"s":"0"})");
    check(!taken(VK_PRIOR) && !taken(VK_NEXT) && taken('3'), "without a notification its keys are the game's");
    // A notification from Android, and a text to it.
    const auto slot = CreateFileW((L"\\\\.\\mailslot\\FruitBridge_Notes_" + std::to_wstring(GetCurrentProcessId())).c_str(),
        GENERIC_WRITE, FILE_SHARE_READ, nullptr, OPEN_EXISTING, 0, nullptr);
    DWORD wrote{};
    WriteFile(slot, "\x02", 1, &wrote, nullptr);
    WriteFile(slot, "A\nB\"", 4, &wrote, nullptr);
    CloseHandle(slot);
    note.clear();
    run(400);
    check(note == R"({"s":"410a4222"})", note.c_str());
    check(taken(VK_PRIOR) && !taken(VK_NEXT), "a notification can be opened, not declined");
    run(600);
    check(loud == R"({"on":true}{"on":false})", "says while Android is heard");
    const auto live = CreateFileW((L"\\\\.\\mailslot\\FruitBridge_Notes_" + std::to_wstring(GetCurrentProcessId())).c_str(),
        GENERIC_WRITE, FILE_SHARE_READ, nullptr, OPEN_EXISTING, 0, nullptr);
    WriteFile(live, "\x01" "21", 3, &wrote, nullptr);
    CloseHandle(live);
    states.clear();
    run(200);
    check(states == R"({"lens":2,"mic":1})", states.c_str());
    pipe = CreateNamedPipeW(L"\\\\.\\pipe\\FruitBridge_Input_v1", PIPE_ACCESS_INBOUND, PIPE_NOWAIT, 1, 0, 4096, 0, nullptr);
    const auto next = [&] { // The next packet: its kind and first number.
        run(100);
        memset(packet, 0, sizeof packet);
        ReadFile(pipe, packet, sizeof packet, &got, nullptr);
        return std::pair(packet[0], packet[1]);
    };
    send("fruitbridge.answer", R"({"s":"open"})");
    check(next() == std::pair(20u, 0u) && !taken(VK_PRIOR), "the notification is opened, once");
    states.clear();
    tell("\x04" "pAna\nHi", 8);
    check(states == R"({"s":"70416e610a4869"})" && taken(VK_PRIOR) && taken(VK_NEXT), "a call of the phone can be answered and declined");
    send("fruitbridge.answer", R"({"s":"accept"})");
    const bool accepted = next() == std::pair(21u, 0u);
    send("fruitbridge.answer", R"({"s":"decline"})");
    check(accepted && next() == std::pair(22u, 0u), "both reach Android");
    tell("\x04" "aAna\nHi", 8);
    check(taken(VK_PRIOR) && !taken(VK_NEXT), "a call of an app can only be opened");
    states.clear();
    tell("\x04", 1);
    check(states == R"({"s":""})" && !taken(VK_PRIOR), "a call ends");
    tell("\x04" "pAna\nHi", 8);
    run(5000);
    check(!taken(VK_PRIOR) && !taken(VK_NEXT), "one that is not repeated ends too");
    choose(3, 0);
    run(400);
    states.clear(); note.clear();
    tell("\x04" "pAna\nHi", 8); tell("A\nB", 3); tell("\x03" "2", 2);
    check(states == R"({"s":"2"})" && note.empty() && !taken(VK_PRIOR), "without notifications only the pairing is told");
    choose(3, 1);
    send("fruitbridge.pair", R"({"s":"123456"})");
    check(next().first == 0, "Virtual Android is not paired");
    send("fruitbridge.screen.open", R"({"provider":"physical"})");
    run(2500);
    send("fruitbridge.pair", R"({"s":"12345"})"); send("fruitbridge.pair", R"({"s":"12a456"})");
    check(next().first == 0, "a wrong code is not sent");
    send("fruitbridge.pair", R"({"s":"123456"})");
    check(next().first == 16 && !memcmp(packet + 1, "123456\0\0", 8) && next() == std::pair(17u, 4u), "a code for pairing is");
    send("fruitbridge.screen.close");
    note.clear();
    tell("A\nB", 3);
    check(note == R"({"s":"410a42"})" && taken(VK_PRIOR), "notifications of the player's own phone too");
    send("fruitbridge.screen.open", R"({"provider":"physical"})");
    run(300);
    send("fruitbridge.answer", R"({"s":"open"})"); // The one from before is gone.
    note.clear();
    tell("A\nB", 3);
    const bool shown = !note.empty();
    send("fruitbridge.screen.close");
    check(shown && !taken(VK_PRIOR), "one that comes with the phone out leaves the key to the game");
    tell("A\nB", 3);
    const bool opens = taken(VK_PRIOR);
    run(8000);
    check(opens && !taken(VK_PRIOR), "a notification can be opened for 8 seconds");
    logged.clear();
    breaks = 2;
    tell("\x01" "21", 3); tell("\x01" "21", 3);
    states.clear();
    tell("\x01" "21", 3);
    const auto fault = logged.find("a fault of its own");
    check(!breaks && states == R"({"lens":2,"mic":1})" && fault != logged.npos && logged.find("a fault of its own", fault + 1) == logged.npos,
        "a fault is told once, and it goes on");
    CloseHandle(pipe);
    send("fruitbridge.screen.open", R"({"provider":"physical"})");
    run(1000);
    check(last_width == 576 && (last_pixel >> 16 & 0xFF) > 110 && (last_pixel >> 8 & 0xFF) < 25, "the USB phone comes back");
    check(GetFileAttributesW(L"FruitBridge\\powered-off") != INVALID_FILE_ATTRIBUTES, "Virtual Android was left to power off");
    CloseHandle(visible);
    check(bad_uploads == 0, "every picture is well formed");
    const auto began = GetTickCount64();
    shutdown(&h);
    printf("shutdown %llu ms\n", GetTickCount64() - began);
    check(!OpenFileMappingW(FILE_MAP_READ, FALSE, L"Local\\FruitBridge_FB_v3"), "nothing is left running");
    FreeLibrary(m);
    return failed;
}
