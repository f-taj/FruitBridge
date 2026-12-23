// SPDX-License-Identifier: GPL-3.0-or-later
// FruitBridge for Windows. Copyright (c) 2026 ftaj.
// Hands Android's picture to stock VISE. It installs no graphics hooks: VISE
// uploads each picture and fruitbridge.luau draws it on the in-game phone.
#include <windows.h>
#include <array>
#include <atomic>
#include <cstdint>
#include <cstring>
#include <filesystem>
#include <format>
#include <mutex>
#include <string>
#include <thread>
#include <vector>
#include <vise.h>
#include <vise/game_ui.hpp>

namespace {
constexpr DWORD kMagic = 0x56504846, kHeader = 64;
constexpr uint32_t kWidth = 464, kHeight = 1024, kBytes = kWidth * kHeight * 4;
// A replaced picture is freed at once. Rotating means that the one freed was
// last drawn several uploads earlier.
constexpr unsigned kRing = 4;
constexpr unsigned kBrightness = 75; // The handset's lit screen looks too bright at 100.

const vise_host_api_v1* host;
vise_handle_t tick_handle, open_handle, close_handle;
vise_gameui_api_v1 ui;
HANDLE quit;
std::thread receiver_thread, reader_thread;
std::filesystem::path folder;

std::atomic<bool> visible{}, wanted{};
enum class State { waiting, live, missing };
std::atomic<State> state{State::waiting};
State told = State::missing;
bool tell{};

std::mutex frame_lock; // Guards ready and fresh. Never held while waiting.
std::vector<uint8_t> ready(kBytes);
bool fresh{};
unsigned ring{};

void log(vise_log_level_t level, const std::string& text) {
    host->log(host->ctx, level, {text.data(), text.size()});
}
void emit(const char* name, const std::string& json) {
    host->emit_event(host->ctx, {name, std::strlen(name)}, {json.data(), json.size()}, 0);
}

// ---- The receiver program: one child, owned through a job object.
struct Receiver {
    HANDLE process{}, job{}, stop{};
    void close() {
        if (stop) SetEvent(stop);
        if (process) WaitForSingleObject(process, 2500);
        if (job) CloseHandle(job); // Ends whatever is left of our own child.
        if (process) CloseHandle(process);
        if (stop) CloseHandle(stop);
        process = job = stop = nullptr;
    }
    bool start() {
        const auto exe = folder / L"fruitbridge.exe";
        const auto pid = std::to_wstring(GetCurrentProcessId());
        stop = CreateEventW(nullptr, TRUE, FALSE, (L"Local\\FruitBridge_Stop_" + pid).c_str());
        job = CreateJobObjectW(nullptr, nullptr);
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits{};
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if (!stop || !job || !SetInformationJobObject(job, JobObjectExtendedLimitInformation, &limits, sizeof limits))
            return false;
        SECURITY_ATTRIBUTES inherit{sizeof inherit, nullptr, TRUE};
        HANDLE out = CreateFileW((folder / L"receiver.log").c_str(), GENERIC_WRITE, FILE_SHARE_READ,
            &inherit, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
        if (out == INVALID_HANDLE_VALUE) return false;
        // Only the log handle is inherited, none of the game's.
        SIZE_T size{};
        InitializeProcThreadAttributeList(nullptr, 1, 0, &size);
        std::vector<std::byte> storage(size);
        STARTUPINFOEXW info{};
        info.StartupInfo.cb = sizeof info;
        info.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        info.StartupInfo.hStdOutput = info.StartupInfo.hStdError = out;
        info.lpAttributeList = reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(storage.data());
        PROCESS_INFORMATION pi{};
        std::wstring command = L"\"" + exe.wstring() + L"\" --managed " + pid;
        bool ok = false;
        if (InitializeProcThreadAttributeList(info.lpAttributeList, 1, 0, &size)) {
            ok = UpdateProcThreadAttribute(info.lpAttributeList, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
                    &out, sizeof out, nullptr, nullptr) &&
                CreateProcessW(exe.c_str(), command.data(), nullptr, nullptr, TRUE,
                    CREATE_NO_WINDOW | CREATE_SUSPENDED | EXTENDED_STARTUPINFO_PRESENT,
                    nullptr, folder.c_str(), &info.StartupInfo, &pi);
            DeleteProcThreadAttributeList(info.lpAttributeList);
        }
        CloseHandle(out);
        if (!ok) return false;
        process = pi.hProcess;
        ok = AssignProcessToJobObject(job, process) && ResumeThread(pi.hThread) != DWORD(-1);
        if (!ok) TerminateProcess(process, 1);
        CloseHandle(pi.hThread);
        return ok;
    }
};

void supervise() {
    Receiver child;
    ULONGLONG retry{};
    while (WaitForSingleObject(quit, 150) == WAIT_TIMEOUT) {
        if (child.process) {
            if (WaitForSingleObject(child.process, 0) == WAIT_TIMEOUT) continue;
            child.close();
            retry = GetTickCount64() + 3000;
        }
        if (!wanted || GetTickCount64() < retry) continue;
        bool installed = true;
        for (auto file : {L"fruitbridge.exe", L"ffmpeg.exe", L"tools/scrcpy/adb.exe", L"tools/scrcpy/scrcpy-server"}) {
            std::error_code error;
            installed &= std::filesystem::is_regular_file(folder / file, error);
        }
        if (!installed || !child.start()) {
            child.close();
            state = State::missing;
            retry = GetTickCount64() + 5000;
        } else {
            state = State::waiting;
        }
    }
    child.close();
}

// ---- Shared memory reader. Conversion stays off the game's threads.
void convert(const uint8_t* bgra, uint8_t* rgba) {
    constexpr unsigned color = (238 * kBrightness + 50) / 100, luma = (18 * kBrightness + 50) / 100;
    for (size_t i = 0; i < kBytes; i += 4) {
        const unsigned b = bgra[i], g = bgra[i + 1], r = bgra[i + 2];
        const unsigned gray = ((54 * r + 183 * g + 19 * b + 128) >> 8) * luma + 128;
        rgba[i] = uint8_t((color * r + gray) >> 8);
        rgba[i + 1] = uint8_t((color * g + gray) >> 8);
        rgba[i + 2] = uint8_t((color * b + gray) >> 8);
        rgba[i + 3] = 255;
    }
}

struct Mapping {
    HANDLE file{}, mutex{};
    const uint8_t* view{};
    // Holding on to a dead receiver's memory would stop the next one starting.
    void close() {
        if (view) UnmapViewOfFile(view);
        if (mutex) CloseHandle(mutex);
        if (file) CloseHandle(file);
        *this = {};
    }
    bool open() {
        file = OpenFileMappingW(FILE_MAP_READ, FALSE, L"Local\\FruitBridge_FB_v2");
        if (file) mutex = OpenMutexW(SYNCHRONIZE | MUTEX_MODIFY_STATE, FALSE, L"Local\\FruitBridge_FB_Mutex");
        if (mutex) view = static_cast<const uint8_t*>(MapViewOfFile(file, FILE_MAP_READ, 0, 0, kHeader + kBytes));
        if (!view) close();
        return view;
    }
};

void read() {
    Mapping shared;
    std::vector<uint8_t> raw(kBytes), work(kBytes);
    DWORD last{};
    ULONGLONG seen{};
    while (WaitForSingleObject(quit, visible ? 8 : 50) == WAIT_TIMEOUT) {
        if (!visible) { shared.close(); last = 0; continue; }
        if (!shared.view) {
            if (!shared.open()) { WaitForSingleObject(quit, 200); continue; }
            seen = GetTickCount64();
        }
        const DWORD held = WaitForSingleObject(shared.mutex, 5);
        if (held != WAIT_OBJECT_0 && held != WAIT_ABANDONED) continue;
        DWORD head[4];
        std::memcpy(head, shared.view, sizeof head);
        const bool valid = head[0] == kMagic && head[1] == kWidth && head[2] == kHeight;
        const bool changed = valid && head[3] != last;
        if (changed) std::memcpy(raw.data(), shared.view + kHeader, kBytes);
        ReleaseMutex(shared.mutex);
        const auto now = GetTickCount64();
        if (changed) {
            last = head[3];
            seen = now;
            convert(raw.data(), work.data());
            {
                std::lock_guard lock(frame_lock);
                ready.swap(work);
                fresh = true;
            }
            state = State::live;
        } else if (now - seen > 2000) { // A live receiver repeats a still picture twice a second.
            if (state == State::live) state = State::waiting;
            shared.close();
            last = 0;
        }
    }
    shared.close();
}

// ---- Script thread.
bool bridge() {
    if (ui.picture_rgba) return true;
    const auto get = reinterpret_cast<int(VISE_CALL*)(void*, uint32_t)>(
        GetProcAddress(GetModuleHandleW(L"vise_core.dll"), "vise_core_get_gameui_api"));
    vise_gameui_api_v1 api{};
    if (!get || !get(&api, sizeof api) || !api.available ||
        api.size < offsetof(vise_gameui_api_v1, picture_rgba) + sizeof api.picture_rgba) return false;
    ui = api;
    return ui.picture_rgba;
}

void VISE_CALL tick(void*, double) {
    if (!visible || !bridge()) return;
    if (const State now = state; tell || now != told) {
        told = now;
        tell = false;
        emit("fruitbridge.status", std::format("{{\"state\":\"{}\"}}",
            now == State::live ? "live" : now == State::missing ? "missing" : "waiting"));
    }
    std::unique_lock lock(frame_lock, std::try_to_lock);
    if (!lock || !fresh) return;
    fresh = false;
    const auto name = std::format("fruitbridge_android_{}", ring % kRing);
    uint64_t key{};
    const auto status = ui.picture_rgba(ui.ctx, name.c_str(), kWidth, kHeight, ready.data(), ready.size(), &key);
    lock.unlock();
    if (status != VISE_OK) {
        static unsigned refused;
        if (refused++ < 5) log(VISE_LOG_WARN, std::format("FruitBridge: picture refused ({})", vise_status_name(status)));
        return;
    }
    ++ring;
    emit("fruitbridge.frame", std::format("{{\"key\":\"0x{:016X}\",\"name\":\"{}\",\"w\":{},\"h\":{}}}", key, name, kWidth, kHeight));
}

void VISE_CALL opened(void*, vise_str_view_t, vise_str_view_t) {
    { std::lock_guard lock(frame_lock); fresh = false; }
    if (state == State::live) state = State::waiting;
    tell = true;
    wanted = true;
    visible = true;
}
void VISE_CALL closed(void*, vise_str_view_t, vise_str_view_t) { visible = false; }

void stop() {
    if (quit) SetEvent(quit);
    if (reader_thread.joinable()) reader_thread.join();
    if (receiver_thread.joinable()) receiver_thread.join();
    if (quit) CloseHandle(quit);
    quit = nullptr;
}
}

VISE_PLUGIN_ENTRY(const vise_host_api_v1* api, vise_plugin_info_v1* info) {
    if (!vise_host_compatible(api)) return VISE_ERR_ABI_MISMATCH;
    if (!info) return VISE_ERR_INVALID_ARG;
    if (host) return VISE_ERR_ALREADY_REGISTERED;
    HMODULE self{};
    wchar_t path[32768]{};
    if (!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            reinterpret_cast<const wchar_t*>(&tick), &self) || !GetModuleFileNameW(self, path, 32768))
        return VISE_ERR_INTERNAL;
    folder = std::filesystem::path(path).parent_path() / L"FruitBridge";
    host = api;
    info->size = sizeof *info;
    info->abi_major = VISE_ABI_MAJOR;
    info->abi_minor = VISE_ABI_MINOR;
    info->name = {"FruitBridge", 11};
    info->version = {"0.2.0-windows", 13};
    info->author = {"ftaj", 4};
    constexpr vise_str_view_t open{"fruitbridge.screen.open", 23}, close{"fruitbridge.screen.close", 24};
    auto status = host->register_tick(host->ctx, tick, nullptr, &tick_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, open, opened, nullptr, &open_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, close, closed, nullptr, &close_handle);
    quit = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    if (status == VISE_OK && !quit) status = VISE_ERR_INTERNAL;
    if (status == VISE_OK) {
        try {
            reader_thread = std::thread(read);
            receiver_thread = std::thread(supervise);
        } catch (...) { status = VISE_ERR_INTERNAL; }
    }
    if (status != VISE_OK) { stop(); host = nullptr; }
    return status;
}

VISE_PLUGIN_SHUTDOWN(const vise_host_api_v1*) {
    if (!host) return;
    visible = wanted = false;
    host->unregister_tick(host->ctx, tick_handle);
    host->unsubscribe_event(host->ctx, open_handle);
    host->unsubscribe_event(host->ctx, close_handle);
    stop();
    host = nullptr;
}
