// SPDX-License-Identifier: GPL-3.0-or-later
#include <windows.h>
#include <cmath>
#include <cstdio>
#include <map>
#include <string>
#include <vise.h>
#include <vise/game_ui.hpp>
extern "C" {
__declspec(dllimport) extern unsigned uploads, bad_uploads, last_pixel, last_width;
__declspec(dllimport) extern DWORD upload_thread;
__declspec(dllimport) int VISE_CALL vise_core_get_gameui_api(void*, uint32_t);
}
static vise_tick_fn tick;
static std::map<std::string, vise_event_fn> events;
static std::string states, note, keys, list, loud;
static uint8_t (*detour)(float*, uintptr_t, uint8_t);
static uint8_t game[0x04FAA200]; // As far as the two functions of the game.
static uintptr_t find_phone(const void*) { return 0x1234; }
static unsigned frames;
static int failed;
static void check(bool ok, const char* what) { printf("%s %s\n", ok ? "ok  " : "FAIL", what); failed += !ok; }
static void send(const char* name, const char* json = "{}") { events.at(name)(nullptr, {name, strlen(name)}, {json, strlen(json)}); }
static void run(DWORD ms) { for (auto end = GetTickCount64() + ms; GetTickCount64() < end; Sleep(16)) tick(nullptr, 0.016); }
int main() {
    LoadLibraryW(L"vise-menu.asi");
    vise_gameui_api_v1 probe; vise_core_get_gameui_api(&probe, sizeof probe); // Keeps the stand-in loaded.
    DeleteFileW(L"FruitBridge\\ran-once"); DeleteFileW(L"FruitBridge\\receiver.log");
    vise_host_api_v1 h{};
    h.size = sizeof h; h.abi_major = VISE_ABI_MAJOR; h.abi_minor = VISE_ABI_MINOR;
    h.log = [](void*, vise_log_level_t, vise_str_view_t m) { printf("log  %.*s\n", int(m.len), m.data); };
    h.register_tick = [](void*, vise_tick_fn f, void*, vise_handle_t* o) { tick = f; *o = {1, 1}; return VISE_OK; };
    h.unregister_tick = [](void*, vise_handle_t) { return VISE_OK; };
    h.subscribe_event = [](void*, vise_str_view_t n, vise_event_fn f, void*, vise_handle_t* o) { events[{n.data, n.len}] = f; *o = {2, 1}; return VISE_OK; };
    h.unsubscribe_event = [](void*, vise_handle_t) { return VISE_OK; };
    h.emit_event = [](void*, vise_str_view_t n, vise_str_view_t j, uint32_t) {
        const std::string name(n.data, n.len), json(j.data, j.len);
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
        if (d->target_rva != 0x04FAA1E0 || d->expected_len != 19) return VISE_ERR_INVALID_ARG;
        detour = reinterpret_cast<decltype(detour)>(d->detour);
        *d->original = reinterpret_cast<void*>(+[](float* out, uintptr_t, uint8_t) -> uint8_t { for (int i = 0; i < 16; ++i) out[i] = float(i % 5 == 0); return 1; });
        *o = {3, 1};
        return VISE_OK;
    };
    h.unregister_hook = [](void*, vise_handle_t) { detour = nullptr; return VISE_OK; };
    // The lookup begins as in the game, and goes on to a stand-in.
    DWORD before_code{};
    static const uint8_t start[]{0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38};
    static const uint8_t rest[]{0x48, 0x83, 0xC4, 0x38, 0x5B, 0x5F, 0x5E, 0x41, 0x5C, 0x41, 0x5E, 0x41, 0x5F, 0x48, 0xB8};
    uint8_t* at = game + 0x004372D0;
    memcpy(at, start, sizeof start); at += sizeof start;
    memcpy(at, rest, sizeof rest); at += sizeof rest;
    const auto to = reinterpret_cast<uintptr_t>(&find_phone);
    memcpy(at, &to, 8); at[8] = 0xFF; at[9] = 0xE0;
    VirtualProtect(game + 0x004372D0, 64, PAGE_EXECUTE_READWRITE, &before_code);
    HMODULE m = LoadLibraryW(L"FruitBridge.asi");
    if (!m) { printf("load failed %lu\n", GetLastError()); return 1; }
    const auto init = reinterpret_cast<vise_plugin_entry_fn>(GetProcAddress(m, "vise_plugin_init"));
    const auto shutdown = reinterpret_cast<vise_plugin_shutdown_fn>(GetProcAddress(m, "vise_plugin_shutdown"));
    vise_plugin_info_v1 info{};
    check(init(&h, &info) == VISE_OK, "loads");
    run(600);
    check(uploads == 0 && GetFileAttributesW(L"FruitBridge\\receiver.log") == INVALID_FILE_ATTRIBUTES, "does nothing until the app opens");
    check(keys == R"({"s":"buttons=script\nlarge=F12\nmicrophone=F5\nmenu=Tab / D-pad up\ntouch=8\nrotate=9\nvolume_down=3\nvolume_up=4\nprevious=5\nplay_pause=6\nnext=7"})", "tells the usual keys");
    auto* menu = GetModuleHandleW(L"vise-menu.asi");
    using Label = const char* (*)(int);
    using Choose = void (*)(int, int);
    const auto label = reinterpret_cast<Label>(GetProcAddress(menu, "label"));
    const auto choose = reinterpret_cast<Choose>(GetProcAddress(menu, "choose"));
    check(!strcmp(label(0), "Brightness 75") && !strcmp(label(1), "Turn the 3D phone for landscape apps 1") && !strcmp(label(5), "Large window:   F12"), "has a page in VISE's menu");
    choose(0, 80); choose(2, 0);
    WritePrivateProfileStringW(L"Keys", L"Next", L"num4", L".\\FruitBridge\\FruitBridge.ini");
    WritePrivateProfileStringW(L"Keys", L"Previous", L"Ctrl+x", L".\\FruitBridge\\FruitBridge.ini");
    send("fruitbridge.microphones");
    run(600);
    check(keys.ends_with(R"(\nprevious=\nplay_pause=6\nnext=num4"})"), "other keys work without a restart, and wrong ones are none");
    check(!strcmp(label(0), "Brightness 80") && !strcmp(label(2), "Android's notifications 0") && GetPrivateProfileIntW(L"Display", L"Brightness", 0, L".\\FruitBridge\\FruitBridge.ini") == 80, "a setting from VISE's menu is kept");
    choose(5, 0);
    check(!strcmp(label(5), "Large window:   press a key..."), "asks for a key");
    const auto close_menu = reinterpret_cast<void (*)()>(GetProcAddress(menu, "close_menu"));
    close_menu();
    run(1200);
    check(!strcmp(label(5), "Large window:   F12") && !strcmp(label(14), "Next:   num4"), "and stops when the menu is closed");
    choose(15, 0);
    run(300);
    check(keys.ends_with(R"(\nnext=7"})"), "the usual keys come back");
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
    run(900);
    float m16[16]{};
    check(detour && detour(m16, 0x1234, 0) && std::abs(m16[2] - 1) < .001f && std::abs(m16[8] + 1) < .001f && std::abs(m16[5] - 1) < .001f, "the 3D phone turns to the left");
    detour(m16, 0x1235, 0);
    check(m16[0] == 1 && m16[2] == 0, "nothing else does");
    check(last_width == 576 && states.ends_with(R"("turn":1,"beside":false})"), "then the picture lies on its side and needs no window");
    send("fruitbridge.handset", R"({"s":""})");
    run(400);
    check(last_width == 1024 && states.ends_with(R"("beside":true})"), "without the phone the window is back");
    send("fruitbridge.screen.close");
    check(WaitForSingleObject(visible, 0) == WAIT_TIMEOUT, "the visible event is off while stowed");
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
    run(600);
    check(loud == R"({"on":true}{"on":false})", "says while Android is heard");
    const auto live = CreateFileW((L"\\\\.\\mailslot\\FruitBridge_Notes_" + std::to_wstring(GetCurrentProcessId())).c_str(),
        GENERIC_WRITE, FILE_SHARE_READ, nullptr, OPEN_EXISTING, 0, nullptr);
    WriteFile(live, "\x01" "21", 3, &wrote, nullptr);
    CloseHandle(live);
    states.clear();
    run(200);
    check(states == R"({"lens":2,"mic":1})", states.c_str());
    send("fruitbridge.screen.open", R"({"provider":"physical"})");
    run(2500);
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
