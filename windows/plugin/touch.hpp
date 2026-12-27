// SPDX-License-Identifier: GPL-3.0-or-later
// FruitBridge for Windows. Copyright (c) 2026 ftaj.
// While the Android cursor is on, the mouse belongs to Android, and in the large
// window the keyboard too. The player's hotkeys are Android's only while they do
// something. Nothing here depends on a build of the game or of its runner.
#pragma once
#include <windows.h>
#include <algorithm>
#include <array>
#include <atomic>
#include <condition_variable>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <mutex>
#include <string_view>
#include <thread>
#include <utility>

#ifndef FRUITBRIDGE_PIPE
#define FRUITBRIDGE_PIPE L"\\\\.\\pipe\\FruitBridge_Input_v1"
#endif

namespace touch {
constexpr int kWidth = 576, kHeight = 1024;
enum Kind : uint32_t { Down = 1, Move, Up, Back, Home, Cancel, VolumeUp, VolumeDown, Previous, PlayPause, Next, KeyDown, KeyUp, PadField, PadOff, TextPart, TextEnd, Microphone, Turn, Open, Accept, Decline };
struct Packet { uint32_t kind; int32_t x, y; uint32_t unused; };

inline std::atomic<bool> on{}, held{}, large{}, had_cursor{};
inline std::array<std::atomic<bool>, 128> keys{}; // Down in Android, by Linux input code.
inline std::array<bool, 256> kept{}; // Presses the game never saw. Only the hook's thread uses it.
inline std::array<std::atomic<bool>, 512> hidden{}; // The same by scan code, for the game's raw input.
inline std::atomic<int> keeping{};
inline std::atomic<int> x{kWidth / 2}, y{kHeight / 2};
inline HANDLE quit{}, changed{};
inline std::atomic<int> turned{}; // Android's quarter turns. The cursor moves as the player sees it.

// The player's hotkeys, as in the Linux version (pengvin/src/hotkeys.rs).
enum Hotkey { LargeKey, MicrophoneKey, MenuKey, TouchKey, RotateKey, VolumeDownKey, VolumeUpKey, PreviousKey, PlayPauseKey, NextKey, AnswerKey, DeclineKey, kHotkeys };
inline std::array<std::atomic<uint8_t>, kHotkeys> bound{}; // Windows' numbers of their keys. 0: none.
inline std::atomic<unsigned> pressed{}; // One bit for each that was pressed and not told yet.
inline unsigned (*takes)() = [] { return 0u; }; // Those that do something now. The other keys are the game's.
inline std::atomic<bool> hotkeys{}, renew{};
inline int hotkey(DWORD vk) {
    if (!vk) return -1;
    for (int i = 0; i < kHotkeys; ++i)
        if (bound[i] == vk) return takes() >> i & 1 ? i : -1;
    return -1;
}
// The player chooses a new key in VISE's menu: the next one that is pressed is only for that.
inline std::atomic<bool> capturing{};
inline std::atomic<DWORD> captured{};
inline std::array<std::atomic<bool>, 256> stale{}; // Down since before.
inline void capture(bool value) {
    if (value) {
        captured = 0;
        for (int i = 0; i < int(stale.size()); ++i) stale[i] = GetAsyncKeyState(i) < 0;
    }
    if (capturing.exchange(value) != value && changed) SetEvent(changed);
}
// Whether the hook for the keyboard is needed for them.
inline void listen_keys(bool value) {
    if (hotkeys.exchange(value) != value && changed) SetEvent(changed);
}
// An app uses a camera: the mouse turns it, because with the phone out the game
// does not look around by itself. While the cursor is on, only with the right button.
inline std::atomic<bool> looking{};
inline std::atomic<int> look_x{}, look_y{};
inline int turning = -1; // How far, while that button is down. Only the hook's thread uses it.
constexpr int kClick = 12; // A press that moved less did not want to turn the camera.
inline void look(bool value) {
    if (looking.exchange(value) != value && changed) SetEvent(changed);
}
inline std::mutex lock;
inline std::condition_variable wake;
inline std::deque<Packet> queue;
inline bool stopping{};
inline std::thread sender, listener;

inline void push(Kind kind, int code = -1, int value = 0) {
    {
        std::lock_guard guard(lock);
        const Packet packet{kind, code < 0 ? x.load() : code, code < 0 ? y.load() : value, 0};
        if (kind == Move && !queue.empty() && queue.back().kind == Move) queue.back() = packet;
        else if (queue.size() < 128) queue.push_back(packet);
        else { queue.clear(); queue.push_back({Cancel}); }
    }
    wake.notify_one();
}

// A text for Android, eight bytes at a time. `what`: 1 a message, 2 a call, 3 hang up, 4 the code of a phone to pair.
inline void push_text(std::string_view text, int what) {
    {
        std::lock_guard guard(lock);
        if (queue.size() + text.size() / 8 + 2 > 128) return;
        for (; !text.empty(); text.remove_prefix((std::min)(text.size(), size_t{8}))) {
            Packet packet{TextPart};
            std::memcpy(&packet.x, text.data(), (std::min)(text.size(), size_t{8}));
            queue.push_back(packet);
        }
        queue.push_back({TextEnd, what});
    }
    wake.notify_one();
}

// The controller as the script reads it: buttons, two sticks, two triggers.
inline std::array<int, 7> pad_sent{};
inline std::mutex pad_lock;
inline void pad(const std::array<int, 7>& now) {
    std::lock_guard guard(pad_lock);
    if (!large) return;
    for (int i = 0; i < int(now.size()); ++i)
        if (std::exchange(pad_sent[i], now[i]) != now[i]) push(PadField, i, now[i]);
}

inline void end_large() {
    if (!large.exchange(false)) return;
    {
        std::lock_guard guard(pad_lock);
        pad_sent = {};
        push(PadOff, 0);
    }
    for (int code = 1; code < int(keys.size()); ++code)
        if (keys[code].exchange(false)) push(KeyUp, code);
}

inline void set(bool value) {
    if (!value) end_large();
    if (on.exchange(value) == value) return;
    if (held.exchange(false)) push(Cancel);
    if (changed) SetEvent(changed);
}

// The large window has the cursor always on, and gives back what was before.
inline void set_large(bool value) {
    if (value == large) return;
    if (value) {
        had_cursor = on.load();
        set(true);
        large = true;
    } else if (had_cursor) end_large();
    else set(false);
    if (changed) SetEvent(changed);
}

// From a PC scan code to a Linux input code. Both follow the same old keyboard.
inline int input_code(DWORD scan, bool extended) {
    if (!extended) return scan >= 1 && scan <= 88 && scan != 84 && scan != 85 ? int(scan) : 0;
    switch (scan) {
    case 0x1C: return 96;  case 0x1D: return 97;  case 0x35: return 98;  case 0x38: return 100;
    case 0x47: return 102; case 0x48: return 103; case 0x49: return 104; case 0x4B: return 105;
    case 0x4D: return 106; case 0x4F: return 107; case 0x50: return 108; case 0x51: return 109;
    case 0x52: return 110; case 0x53: return 111;
    case 0x36: return 54; // Right Shift, as Windows reports it.
    }
    return 0;
}

inline int place(DWORD scan, bool extended) {
    scan &= 0xFF;
    return int(scan) | (extended && scan != 0x36 ? 256 : 0); // Right Shift is told in two ways.
}

// Returns true when Android takes the key and nobody else may see it.
inline bool press(DWORD vk, DWORD scan, bool extended, bool down, bool alt) {
    if (vk >= kept.size()) return false;
    const int code = input_code(scan, extended);
    if (!down) {
        stale[vk] = false;
        if (!std::exchange(kept[vk], false)) return false; // Pressed before the window was open.
        hidden[place(scan, extended)] = false;
        if (keys[code].exchange(false)) push(KeyUp, code);
        if (--keeping == 0 && !large && changed) SetEvent(changed);
        return true;
    }
    if (kept[vk]) return true; // Repeats itself. Android does that on its own.
    // Alt+Tab, the Windows key and the PC's own volume keys go on working.
    if (alt) return false;
    if (capturing && vk != VK_LWIN && vk != VK_RWIN && vk != VK_MENU && vk != VK_LMENU && vk != VK_RMENU) {
        if (stale[vk]) return false; // The one that chose the row in the menu.
        kept[vk] = hidden[place(scan, extended)] = true;
        ++keeping;
        captured = vk;
        return true;
    }
    if (const int key = hotkey(vk); key >= 0) {
        kept[vk] = hidden[place(scan, extended)] = true;
        ++keeping;
        // Leaving the large window works also when the game's scripts stand still.
        if (large && key == LargeKey) set_large(false);
        else pressed |= 1u << key;
        return true;
    }
    if (!large || vk == VK_LWIN || vk == VK_RWIN || vk == VK_MENU || vk == VK_LMENU || vk == VK_RMENU ||
        (vk >= VK_BROWSER_BACK && vk <= VK_LAUNCH_APP2)) return false;
    if (!code) return false;
    kept[vk] = hidden[place(scan, extended)] = true;
    ++keeping;
    if (!keys[code].exchange(true)) push(KeyDown, code);
    return true;
}

// Returns true when Android takes the event and the game must not see it.
inline bool handle(UINT message, int dx, int dy) {
    if (looking && message == WM_RBUTTONDOWN) {
        turning = 0;
        return true;
    }
    if (turning >= 0 && message == WM_MOUSEMOVE) {
        turning += std::abs(dx) + std::abs(dy);
        look_x += dx;
        look_y += dy;
        return true;
    }
    if (turning >= 0 && message == WM_RBUTTONUP) {
        if (std::exchange(turning, -1) < kClick) push(Back);
        return true;
    }
    switch (message) {
    case WM_MOUSEMOVE:
        if (turned == 1) dx = std::exchange(dy, dx) * -1;
        else if (turned == 3) dy = std::exchange(dx, dy) * -1;
        x = std::clamp(x + dx, 0, kWidth - 1);
        y = std::clamp(y + dy, 0, kHeight - 1);
        if (held) push(Move);
        return true;
    case WM_LBUTTONDOWN: held = true; push(Down); return true;
    case WM_LBUTTONUP:
        if (!held.exchange(false)) return false; // Pressed before the cursor was on.
        push(Up);
        return true;
    case WM_RBUTTONDOWN: push(Back); return true;
    case WM_MBUTTONDOWN: push(Home); return true;
    case WM_MOUSEWHEEL: return true;
    }
    return false;
}

inline bool focused() {
    DWORD pid{};
    GetWindowThreadProcessId(GetForegroundWindow(), &pid);
    return pid == GetCurrentProcessId();
}

inline LRESULT CALLBACK hook(int code, WPARAM message, LPARAM data) {
    if (code == HC_ACTION && on) {
        const auto& mouse = *reinterpret_cast<const MSLLHOOKSTRUCT*>(data);
        POINT at{};
        if (!focused()) set(false);
        else if (!(mouse.flags & LLMHF_INJECTED) && GetCursorPos(&at) &&
                 handle(UINT(message), mouse.pt.x - at.x, mouse.pt.y - at.y)) return 1;
    } else if (code == HC_ACTION && looking && message == WM_MOUSEMOVE) {
        // Nothing is taken from anybody.
        turning = -1;
        const auto& at = reinterpret_cast<const MSLLHOOKSTRUCT*>(data)->pt;
        POINT was{};
        if (focused() && GetCursorPos(&was)) { look_x += at.x - was.x; look_y += at.y - was.y; }
    }
    return CallNextHookEx(nullptr, code, message, data);
}

inline LRESULT CALLBACK key_hook(int code, WPARAM message, LPARAM data) {
    if (code == HC_ACTION) {
        const auto& key = *reinterpret_cast<const KBDLLHOOKSTRUCT*>(data);
        const bool ours = focused();
        if (large && !ours) set(false);
        if ((ours || key.flags & LLKHF_UP) && press(key.vkCode, key.scanCode, key.flags & LLKHF_EXTENDED, !(key.flags & LLKHF_UP), key.flags & LLKHF_ALTDOWN)) return 1;
    }
    return CallNextHookEx(nullptr, code, message, data);
}

// The mouse hook exists only while the cursor is on or a camera looks around, the other one only while
// the large window is open, a hotkey does something, or a key of them is still down.
inline void listen() {
    HHOOK installed{}, keyboard{};
    const HANDLE events[]{quit, changed};
    for (;;) {
        const DWORD result = MsgWaitForMultipleObjects(2, events, FALSE, INFINITE, QS_ALLINPUT);
        if (result == WAIT_OBJECT_0) break;
        MSG message;
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) {}
        if ((on || looking) && !installed) {
            installed = SetWindowsHookExW(WH_MOUSE_LL, hook, GetModuleHandleW(nullptr), 0);
            if (!installed) on = looking = false;
        } else if (!on && !looking && installed) {
            UnhookWindowsHookEx(installed);
            installed = nullptr;
        }
        // Windows quietly removes a hook that once answered too late.
        if (renew.exchange(false) && keyboard && !large && keeping == 0) {
            UnhookWindowsHookEx(keyboard);
            keyboard = nullptr;
        }
        if ((large || hotkeys || capturing) && !keyboard) {
            keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, key_hook, GetModuleHandleW(nullptr), 0);
            if (!keyboard) set_large(false);
        } else if (!large && !hotkeys && !capturing && keyboard && keeping == 0) {
            UnhookWindowsHookEx(keyboard);
            keyboard = nullptr;
        }
    }
    if (keyboard) UnhookWindowsHookEx(keyboard);
    if (installed) UnhookWindowsHookEx(installed);
}

inline void send() {
    HANDLE pipe = INVALID_HANDLE_VALUE;
    for (;;) {
        Packet packet;
        {
            std::unique_lock guard(lock);
            wake.wait(guard, [] { return stopping || !queue.empty(); });
            if (queue.empty()) break; // Stopping, and everything has been sent.
            packet = queue.front();
            queue.pop_front();
        }
        DWORD written{};
        for (int attempt = 0; attempt < 2; ++attempt) {
            if (pipe == INVALID_HANDLE_VALUE)
                pipe = CreateFileW(FRUITBRIDGE_PIPE, GENERIC_WRITE, 0, nullptr, OPEN_EXISTING, 0, nullptr);
            if (pipe == INVALID_HANDLE_VALUE) break;
            if (WriteFile(pipe, &packet, sizeof packet, &written, nullptr) && written == sizeof packet) break;
            CloseHandle(pipe); // The receiver restarted: try the new one once.
            pipe = INVALID_HANDLE_VALUE;
        }
    }
    if (pipe != INVALID_HANDLE_VALUE) CloseHandle(pipe);
}

// ---- The game's own view of the mouse. Runners read raw input, which the hook
// above does not hold back. These wrap whatever the import table points to.
using RawData = decltype(&GetRawInputData);
using RawBuffer = decltype(&GetRawInputBuffer);
inline RawData raw_data{};
inline RawBuffer raw_buffer{};
inline void **data_slot{}, **buffer_slot{};

inline bool busy() { return on || large || keeping > 0 || hotkeys || capturing; }
inline void clear(RAWINPUT& input) {
    // The game can read a press before the hook has seen it.
    if (const auto& key = input.data.keyboard; input.header.dwType == RIM_TYPEKEYBOARD && !(key.Flags & RI_KEY_BREAK) &&
        (large || (capturing && key.VKey < stale.size() && !stale[key.VKey]) || hidden[place(key.MakeCode, key.Flags & RI_KEY_E0)] || hotkey(key.VKey) >= 0)) {
        input.data.keyboard.MakeCode = 0;
        input.data.keyboard.VKey = 0xFF; // Windows' own "no key".
        input.data.keyboard.Message = WM_NULL;
    }
    if (input.header.dwType != RIM_TYPEMOUSE || !on) return;
    const USHORT released = input.data.mouse.usButtonFlags & (RI_MOUSE_LEFT_BUTTON_UP | RI_MOUSE_RIGHT_BUTTON_UP | RI_MOUSE_MIDDLE_BUTTON_UP);
    const USHORT flags = input.data.mouse.usFlags;
    std::memset(&input.data.mouse, 0, sizeof input.data.mouse);
    input.data.mouse.usFlags = flags & ~MOUSE_MOVE_ABSOLUTE;
    input.data.mouse.usButtonFlags = released; // A release never does harm, a lost one does.
}
inline UINT WINAPI game_data(HRAWINPUT input, UINT command, void* data, UINT* size, UINT header) {
    const UINT result = raw_data(input, command, data, size, header);
    if (busy() && command == RID_INPUT && data && result != UINT(-1) && result >= sizeof(RAWINPUTHEADER) + sizeof(RAWKEYBOARD))
        clear(*static_cast<RAWINPUT*>(data));
    return result;
}
inline UINT WINAPI game_buffer(RAWINPUT* data, UINT* size, UINT header) {
    const UINT count = raw_buffer(data, size, header);
    if (busy() && data && count != UINT(-1)) {
        auto* item = data;
        for (UINT i = 0; i < count; ++i) {
            const auto next = reinterpret_cast<uintptr_t>(item) + item->header.dwSize;
            clear(*item);
            item = reinterpret_cast<RAWINPUT*>((next + 7) & ~uintptr_t(7));
        }
    }
    return count;
}

inline void** import_slot(const char* name) {
    auto* base = reinterpret_cast<uint8_t*>(GetModuleHandleW(nullptr));
    const auto* nt = reinterpret_cast<IMAGE_NT_HEADERS*>(base + reinterpret_cast<IMAGE_DOS_HEADER*>(base)->e_lfanew);
    const auto& table = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
    if (!table.VirtualAddress) return nullptr;
    for (auto* dll = reinterpret_cast<IMAGE_IMPORT_DESCRIPTOR*>(base + table.VirtualAddress); dll->Name; ++dll) {
        if (_stricmp(reinterpret_cast<char*>(base + dll->Name), "user32.dll") || !dll->OriginalFirstThunk) continue;
        auto* names = reinterpret_cast<IMAGE_THUNK_DATA*>(base + dll->OriginalFirstThunk);
        auto* slots = reinterpret_cast<IMAGE_THUNK_DATA*>(base + dll->FirstThunk);
        for (; names->u1.AddressOfData; ++names, ++slots)
            if (!IMAGE_SNAP_BY_ORDINAL(names->u1.Ordinal) &&
                !std::strcmp(reinterpret_cast<IMAGE_IMPORT_BY_NAME*>(base + names->u1.AddressOfData)->Name, name))
                return reinterpret_cast<void**>(&slots->u1.Function);
    }
    return nullptr;
}
inline void* swap(void** slot, void* value, void* expected = nullptr) {
    DWORD protection{}, ignored{};
    if (!VirtualProtect(slot, sizeof *slot, PAGE_READWRITE, &protection)) return nullptr;
    void* previous = expected ? InterlockedCompareExchangePointer(slot, value, expected) : InterlockedExchangePointer(slot, value);
    VirtualProtect(slot, sizeof *slot, protection, &ignored);
    return previous;
}
// Returns how many of the two readers were found. Call on the script thread.
inline int filter() {
    if ((data_slot = import_slot("GetRawInputData"))) {
        raw_data = reinterpret_cast<RawData>(*data_slot);
        if (!swap(data_slot, reinterpret_cast<void*>(&game_data))) data_slot = nullptr;
    }
    if ((buffer_slot = import_slot("GetRawInputBuffer"))) {
        raw_buffer = reinterpret_cast<RawBuffer>(*buffer_slot);
        if (!swap(buffer_slot, reinterpret_cast<void*>(&game_buffer))) buffer_slot = nullptr;
    }
    return !!data_slot + !!buffer_slot;
}
// False means that someone wrapped us since: this module then has to stay loaded.
inline bool unfilter() {
    bool clean = true;
    if (data_slot) clean &= swap(data_slot, reinterpret_cast<void*>(raw_data), reinterpret_cast<void*>(&game_data)) == &game_data;
    if (buffer_slot) clean &= swap(buffer_slot, reinterpret_cast<void*>(raw_buffer), reinterpret_cast<void*>(&game_buffer)) == &game_buffer;
    data_slot = buffer_slot = nullptr;
    return clean;
}

inline void start() {
    stopping = false;
    quit = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    changed = CreateEventW(nullptr, FALSE, FALSE, nullptr);
    if (!quit || !changed) return;
    sender = std::thread(send);
    listener = std::thread(listen);
}
inline void stop() {
    set(false);
    hotkeys = capturing = false;
    if (quit) SetEvent(quit);
    { std::lock_guard guard(lock); stopping = true; }
    wake.notify_all();
    if (listener.joinable()) listener.join();
    if (sender.joinable()) sender.join();
    if (quit) CloseHandle(quit);
    if (changed) CloseHandle(changed);
    quit = changed = nullptr;
}
}
