// SPDX-License-Identifier: GPL-3.0-or-later
#include <windows.h>
#include <cstdio>
#include <map>
#include <string>
#include <vise.h>
#include <vise/game_ui.hpp>
extern "C" {
__declspec(dllimport) extern unsigned uploads, bad_uploads, last_pixel;
__declspec(dllimport) extern DWORD upload_thread;
__declspec(dllimport) int VISE_CALL vise_core_get_gameui_api(void*, uint32_t);
}
static vise_tick_fn tick;
static std::map<std::string, vise_event_fn> events;
static std::string states, note;
static unsigned frames;
static int failed;
static void check(bool ok, const char* what) { printf("%s %s\n", ok ? "ok  " : "FAIL", what); failed += !ok; }
static void send(const char* name, const char* json = "{}") { events.at(name)(nullptr, {name, strlen(name)}, {json, strlen(json)}); }
static void run(DWORD ms) { for (auto end = GetTickCount64() + ms; GetTickCount64() < end; Sleep(16)) tick(nullptr, 0.016); }
int main() {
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
        else states += json;
        return VISE_OK;
    };
    HMODULE m = LoadLibraryW(L"FruitBridge.asi");
    if (!m) { printf("load failed %lu\n", GetLastError()); return 1; }
    const auto init = reinterpret_cast<vise_plugin_entry_fn>(GetProcAddress(m, "vise_plugin_init"));
    const auto shutdown = reinterpret_cast<vise_plugin_shutdown_fn>(GetProcAddress(m, "vise_plugin_shutdown"));
    vise_plugin_info_v1 info{};
    check(init(&h, &info) == VISE_OK, "loads");
    run(600);
    check(uploads == 0 && GetFileAttributesW(L"FruitBridge\\receiver.log") == INVALID_FILE_ATTRIBUTES, "does nothing until the app opens");
    HANDLE pipe = CreateNamedPipeW(L"\\\\.\\pipe\\FruitBridge_Input_v1", PIPE_ACCESS_INBOUND, PIPE_NOWAIT, 1, 0, 4096, 0, nullptr);
    send("fruitbridge.media", R"({"key":"next"})"); // Nothing is chosen yet: ignored.
    send("fruitbridge.screen.open");
    run(1500);
    check(uploads > 20 && frames == uploads, "pictures arrive");
    check(upload_thread == GetCurrentThreadId(), "uploads on the script thread");
    check((last_pixel & 0xFF) > 110 && (last_pixel & 0xFF) < 135 && (last_pixel >> 16 & 0xFF) < 5, "red stays red, in linear light at 75 %");
    run(7500); // The receiver has died, and comes back.
    check((last_pixel >> 16 & 0xFF) > 110 && (last_pixel & 0xFF) < 5, "recovers after the receiver dies");
    check(states == R"({"state":"waiting","brightness":75}{"state":"live","brightness":75}{"state":"waiting","brightness":75}{"state":"live","brightness":75})", states.c_str());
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
    check(states.ends_with(R"({"state":"missing","brightness":75})"), "says when Virtual Android is not installed");
    CloseHandle(CreateFileW(L"FruitBridge\\android\\sdk\\emulator\\emulator.exe", GENERIC_WRITE, 0, nullptr, CREATE_NEW, 0, nullptr));
    run(6500);
    check((last_pixel >> 8 & 0xFF) > 110 && (last_pixel & 0xFF) < 25, "Virtual Android shows");
    send("fruitbridge.screen.close");
    check(WaitForSingleObject(visible, 0) == WAIT_TIMEOUT, "the visible event is off while stowed");
    // A notification from Android, and a text to it.
    const auto slot = CreateFileW((L"\\\\.\\mailslot\\FruitBridge_Notes_" + std::to_wstring(GetCurrentProcessId())).c_str(),
        GENERIC_WRITE, FILE_SHARE_READ, nullptr, OPEN_EXISTING, 0, nullptr);
    DWORD wrote{};
    WriteFile(slot, "A\nB\"", 4, &wrote, nullptr);
    CloseHandle(slot);
    note.clear();
    run(400);
    check(note == R"({"s":"410a4222"})", note.c_str());
    const auto live = CreateFileW((L"\\\\.\\mailslot\\FruitBridge_Notes_" + std::to_wstring(GetCurrentProcessId())).c_str(),
        GENERIC_WRITE, FILE_SHARE_READ, nullptr, OPEN_EXISTING, 0, nullptr);
    WriteFile(live, "\x01" "21", 3, &wrote, nullptr);
    CloseHandle(live);
    states.clear();
    run(200);
    check(states == R"({"lens":2,"mic":1})", states.c_str());
    send("fruitbridge.screen.open", R"({"provider":"physical"})");
    run(2500);
    check((last_pixel >> 16 & 0xFF) > 110 && (last_pixel >> 8 & 0xFF) < 25, "the USB phone comes back");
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
