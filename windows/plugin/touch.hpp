// SPDX-License-Identifier: GPL-3.0-or-later
// FruitBridge for Windows. Copyright (c) 2026 ftaj.
// While the Android cursor is on, the mouse belongs to Android. Nothing here
// depends on a build of the game or of its runner.
#pragma once
#include <windows.h>
#include <algorithm>
#include <atomic>
#include <condition_variable>
#include <cstdint>
#include <cstring>
#include <deque>
#include <mutex>
#include <thread>

namespace touch {
constexpr int kWidth = 576, kHeight = 1024;
enum Kind : uint32_t { Down = 1, Move, Up, Back, Home, Cancel, VolumeUp, VolumeDown, Previous, PlayPause, Next };
struct Packet { uint32_t kind; int32_t x, y; uint32_t unused; };

inline std::atomic<bool> on{}, held{};
inline std::atomic<int> x{kWidth / 2}, y{kHeight / 2};
inline HANDLE quit{}, changed{};
inline std::mutex lock;
inline std::condition_variable wake;
inline std::deque<Packet> queue;
inline bool stopping{};
inline std::thread sender, listener;

inline void push(Kind kind) {
    {
        std::lock_guard guard(lock);
        const Packet packet{kind, x, y, 0};
        if (kind == Move && !queue.empty() && queue.back().kind == Move) queue.back() = packet;
        else if (queue.size() < 128) queue.push_back(packet);
        else { queue.clear(); queue.push_back({Cancel}); }
    }
    wake.notify_one();
}

inline void set(bool value) {
    if (on.exchange(value) == value) return;
    if (held.exchange(false)) push(Cancel);
    if (changed) SetEvent(changed);
}

// Returns true when Android takes the event and the game must not see it.
inline bool handle(UINT message, int dx, int dy) {
    switch (message) {
    case WM_MOUSEMOVE:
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
    }
    return CallNextHookEx(nullptr, code, message, data);
}

// The hook exists only while the cursor is on.
inline void listen() {
    HHOOK installed{};
    const HANDLE events[]{quit, changed};
    for (;;) {
        const DWORD result = MsgWaitForMultipleObjects(2, events, FALSE, INFINITE, QS_ALLINPUT);
        if (result == WAIT_OBJECT_0) break;
        MSG message;
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) {}
        if (on && !installed) {
            installed = SetWindowsHookExW(WH_MOUSE_LL, hook, GetModuleHandleW(nullptr), 0);
            if (!installed) on = false;
        } else if (!on && installed) {
            UnhookWindowsHookEx(installed);
            installed = nullptr;
        }
    }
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
                pipe = CreateFileW(L"\\\\.\\pipe\\FruitBridge_Input_v1", GENERIC_WRITE, 0, nullptr, OPEN_EXISTING, 0, nullptr);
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

inline void clear(RAWINPUT& input) {
    if (input.header.dwType != RIM_TYPEMOUSE) return;
    const USHORT released = input.data.mouse.usButtonFlags & (RI_MOUSE_LEFT_BUTTON_UP | RI_MOUSE_RIGHT_BUTTON_UP | RI_MOUSE_MIDDLE_BUTTON_UP);
    const USHORT flags = input.data.mouse.usFlags;
    std::memset(&input.data.mouse, 0, sizeof input.data.mouse);
    input.data.mouse.usFlags = flags & ~MOUSE_MOVE_ABSOLUTE;
    input.data.mouse.usButtonFlags = released; // A release never does harm, a lost one does.
}
inline UINT WINAPI game_data(HRAWINPUT input, UINT command, void* data, UINT* size, UINT header) {
    const UINT result = raw_data(input, command, data, size, header);
    if (on && command == RID_INPUT && data && result != UINT(-1) && result >= sizeof(RAWINPUTHEADER) + sizeof(RAWMOUSE))
        clear(*static_cast<RAWINPUT*>(data));
    return result;
}
inline UINT WINAPI game_buffer(RAWINPUT* data, UINT* size, UINT header) {
    const UINT count = raw_buffer(data, size, header);
    if (on && data && count != UINT(-1)) {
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
