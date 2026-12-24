// SPDX-License-Identifier: GPL-3.0-or-later
// FruitBridge for Windows. Copyright (c) 2026 ftaj.
// Hands Android's picture to stock VISE. It installs no graphics hooks: VISE
// uploads each picture and fruitbridge.luau draws it on the in-game phone.
#include <windows.h>
#include <algorithm>
#include <array>
#include <atomic>
#include <cmath>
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
#include "touch.hpp"

namespace {
constexpr DWORD kMagic = 0x56504846, kHeader = 64;
constexpr uint32_t kWidth = 576, kHeight = 1024, kBytes = kWidth * kHeight * 4;
// A replaced picture is freed at once. Rotating means that the one freed was
// last drawn several uploads earlier.
constexpr unsigned kRing = 8;

const vise_host_api_v1* host;
vise_handle_t tick_handle, open_handle, close_handle, touch_handle, media_handle, large_handle, pad_handle, text_handle, mic_handle, around_handle;
static_assert(touch::kWidth == 576 && touch::kHeight == 1024); // The picture's size.
vise_gameui_api_v1 ui;
HANDLE quit;
HANDLE notes = INVALID_HANDLE_VALUE; // Android's notifications arrive here.
std::atomic<bool> filming{}; // An app uses the front camera: Android is drawn on the game's own screen.
std::atomic<bool> around{}; // The back one goes around the character: the same.
std::thread receiver_thread, reader_thread;
std::filesystem::path folder;

std::atomic<bool> visible{}, wanted{};
std::atomic<bool> emulated{}; // Virtual Android was chosen, not the USB phone.
std::atomic<bool> switching{}; // The other receiver may still be sending its pictures.
std::atomic<bool> let_go{}; // The receiver that wrote the shared memory has ended.
HANDLE shown_event; // Set while the phone shows Android. Virtual Android rests without it.
std::atomic<unsigned> brightness{75}; // Percent, from FruitBridge.ini.
enum class State { waiting, live, missing, old };
std::atomic<State> state{State::waiting};
State told = State::missing;
unsigned told_brightness{};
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

// Where Virtual Android lives. FruitBridge.ini may name other folders.
std::filesystem::path android(const wchar_t* key, const wchar_t* usual) {
    wchar_t text[MAX_PATH]{};
    GetPrivateProfileStringW(L"Virtual", key, usual, text, MAX_PATH, (folder / L"FruitBridge.ini").c_str());
    std::wstring path = (folder / text).wstring();
    while (path.ends_with(L'\\') || path.ends_with(L'/')) path.pop_back(); // Would escape the closing quote.
    return path;
}

// ---- The receiver program: one child. The USB one is owned through a job object.
// The virtual one gets no job: it stays a few seconds to power Android off and
// watches the game itself, so it also ends after a crash.
struct Receiver {
    HANDLE process{}, job{}, stop{};
    bool emulator{};
    void close() {
        if (stop) SetEvent(stop);
        if (process) WaitForSingleObject(process, emulator ? 500 : 2500);
        if (job) CloseHandle(job); // Ends whatever is left of our own child.
        if (process) CloseHandle(process);
        if (stop) CloseHandle(stop);
        process = job = stop = nullptr;
    }
    bool start(bool with_emulator) {
        emulator = with_emulator;
        const auto exe = folder / L"fruitbridge.exe";
        const auto pid = std::to_wstring(GetCurrentProcessId());
        stop = CreateEventW(nullptr, TRUE, FALSE, ((emulator ? L"Local\\FruitBridge_StopVirtual_" : L"Local\\FruitBridge_Stop_") + pid).c_str());
        if (stop) ResetEvent(stop); // An earlier one may still be on its way out.
        if (!emulator) job = CreateJobObjectW(nullptr, nullptr);
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits{};
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if (!stop || (!emulator && (!job || !SetInformationJobObject(job, JobObjectExtendedLimitInformation, &limits, sizeof limits))))
            return false;
        SECURITY_ATTRIBUTES inherit{sizeof inherit, nullptr, TRUE};
        HANDLE out = CreateFileW((folder / (emulator ? L"virtual.log" : L"receiver.log")).c_str(), GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE,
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
        if (emulator) command += L" --virtual \"" + android(L"Sdk", L"android\\sdk").wstring() + L"\" \"" + android(L"Home", L"android\\home").wstring() + L"\"";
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
        ok = (emulator || AssignProcessToJobObject(job, process)) && ResumeThread(pi.hThread) != DWORD(-1);
        if (!ok) TerminateProcess(process, 1);
        CloseHandle(pi.hThread);
        return ok;
    }
};

void supervise() {
    Receiver child;
    ULONGLONG retry{};
    while (WaitForSingleObject(quit, 150) == WAIT_TIMEOUT) {
        const bool emulator = emulated;
        if (child.process) {
            const bool alive = WaitForSingleObject(child.process, 0) == WAIT_TIMEOUT;
            if (alive && child.emulator == emulator) { switching = false; continue; }
            child.close();
            let_go = true;
            WaitForSingleObject(quit, 100); // Until the reader has noticed.
            switching = filming = false;
            touch::look(false);
            retry = alive ? 0 : GetTickCount64() + (emulator ? 10000 : 3000);
        }
        switching = false;
        if (!wanted || GetTickCount64() < retry) continue;
        bool installed = true;
        std::vector<std::filesystem::path> files{L"fruitbridge.exe"};
        if (emulator) files.push_back(android(L"Sdk", L"android\\sdk") / L"emulator/emulator.exe");
        else files.insert(files.end(), {L"ffmpeg.exe", L"tools/scrcpy/adb.exe", L"tools/scrcpy/scrcpy-server"});
        for (const auto& file : files) {
            std::error_code error;
            installed &= std::filesystem::is_regular_file(folder / file, error);
        }
        if (!installed || !child.start(emulator)) {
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
// The game reads the phone's screen as linear light, so plain sRGB values come
// out washed out. Undo the sRGB curve, with a little ordered noise because eight
// linear bits are coarse in the shadows.
struct Tone {
    // The finished byte for every one of the 16 steps of the noise.
    std::array<std::array<uint8_t, 256>, 16> levels{};
    unsigned percent{};
    bool plain{};
    // The large window is drawn on the game's own screen, which takes sRGB as it is.
    bool set(unsigned value, bool as_is) {
        if (percent == value && plain == as_is) return false;
        percent = value;
        plain = as_is;
        for (unsigned i = 0; i < 256; ++i) {
            const double v = i / 255.0 * value / 100.0;
            const double linear = v <= 0.04045 ? v / 12.92 : std::pow((v + 0.055) / 1.055, 2.4);
            const auto level = unsigned((as_is ? i / 255.0 : linear) * 254.99 * 256);
            for (unsigned n = 0; n < 16; ++n) levels[n][i] = uint8_t((level + n * 16 + 8) >> 8);
        }
        return true;
    }
    void convert(const uint8_t* from, uint8_t* to) const {
        static constexpr uint8_t noise[4][4]{{0, 8, 2, 10}, {12, 4, 14, 6}, {3, 11, 1, 9}, {15, 7, 13, 5}};
        static_assert(kWidth % 4 == 0);
        for (uint32_t y = 0; y < kHeight; ++y)
            for (uint32_t x = 0; x < kWidth; x += 4, from += 16, to += 16) {
                // Plain areas repeat, and the noise repeats every four pixels.
                if (x && !std::memcmp(from, from - 16, 16)) {
                    std::memcpy(to, to - 16, 16);
                    continue;
                }
                for (uint32_t i = 0; i < 16; i += 4) {
                    const auto& level = levels[noise[y & 3][i / 4]];
                    const unsigned r = from[i], g = from[i + 1], b = from[i + 2];
                    // The same mild desaturation as the Linux version.
                    const unsigned gray = ((54 * r + 183 * g + 19 * b + 128) >> 8) * 18 + 128;
                    to[i] = level[(238 * r + gray) >> 8];
                    to[i + 1] = level[(238 * g + gray) >> 8];
                    to[i + 2] = level[(238 * b + gray) >> 8];
                    to[i + 3] = 255;
                }
            }
    }
};

struct Mapping {
    HANDLE file{}, mutex{}, ready{};
    const uint8_t* view{};
    // Holding on to a dead receiver's memory would stop the next one starting.
    void close() {
        if (view) UnmapViewOfFile(view);
        if (ready) CloseHandle(ready);
        if (mutex) CloseHandle(mutex);
        if (file) CloseHandle(file);
        *this = {};
    }
    bool open() {
        file = OpenFileMappingW(FILE_MAP_READ, FALSE, L"Local\\FruitBridge_FB_v3");
        if (file) mutex = OpenMutexW(SYNCHRONIZE | MUTEX_MODIFY_STATE, FALSE, L"Local\\FruitBridge_FB_Mutex");
        if (mutex) view = static_cast<const uint8_t*>(MapViewOfFile(file, FILE_MAP_READ, 0, 0, kHeader + kBytes));
        if (!view) close();
        else ready = OpenEventW(SYNCHRONIZE, FALSE, L"Local\\FruitBridge_FB_Ready");
        return view;
    }
};

void read() {
    Mapping shared;
    std::vector<uint8_t> raw(kBytes), work(kBytes);
    DWORD last{};
    ULONGLONG seen{};
    ULONGLONG checked{};
    Tone tone;
    for (;;) {
        // The receiver signals every new picture. Without its event, poll.
        const HANDLE wake[]{quit, shared.ready};
        if (WaitForMultipleObjects(shared.ready ? 2 : 1, wake, FALSE, visible && !shared.ready ? 8 : 50) == WAIT_OBJECT_0) break;
        if (let_go.exchange(false)) { shared.close(); last = 0; }
        if (!visible || switching) { shared.close(); last = 0; continue; }
        if (GetTickCount64() - checked > 1000) { // Edits to the file show within a second.
            checked = GetTickCount64();
            const auto ini = (folder / L"FruitBridge.ini").wstring();
            brightness = std::clamp(GetPrivateProfileIntW(L"Display", L"Brightness", 75, ini.c_str()), 20u, 100u);
        }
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
        if (const bool other = tone.set(brightness, touch::large || filming || around); changed || (other && last)) {
            if (changed) { last = head[3]; seen = now; }
            tone.convert(raw.data(), work.data());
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
bool old_vise{}; // It cannot take pictures at all.
bool bridge() {
    if (ui.picture_rgba) return true;
    const auto get = reinterpret_cast<int(VISE_CALL*)(void*, uint32_t)>(
        GetProcAddress(GetModuleHandleW(L"vise_core.dll"), "vise_core_get_gameui_api"));
    vise_gameui_api_v1 api{};
    const bool answered = get && get(&api, sizeof api);
    old_vise = !get || (answered && api.size < offsetof(vise_gameui_api_v1, picture_rgba) + sizeof api.picture_rgba);
    if (!answered || old_vise || !api.available) return false;
    ui = api;
    return ui.picture_rgba;
}

// Texts travel in hexadecimal between here and the script: nothing to escape.
void hear() {
    static ULONGLONG checked;
    if (notes == INVALID_HANDLE_VALUE || GetTickCount64() - checked < 50) return;
    checked = GetTickCount64();
    char text[1024];
    DWORD size{};
    while (ReadFile(notes, text, sizeof text, &size, nullptr) && size) {
        if (!wanted || !emulated) continue;
        // Which camera and whether the microphone is in use, again and again while one is.
        if (text[0] == 1 && size == 3 && text[1] >= '0' && text[1] <= '2' && text[2] >= '0' && text[2] <= '3') {
            filming = text[1] == '2'; // The back one shares the game as it is.
            touch::look(visible && text[1] != '0');
            emit("fruitbridge.live", std::format("{{\"lens\":{},\"mic\":{}}}", text[1], text[2]));
            continue;
        }
        if (!GetPrivateProfileIntW(L"Virtual", L"Notifications", 1, (folder / L"FruitBridge.ini").c_str())) continue;
        std::string json = "{\"s\":\"";
        for (DWORD i = 0; i < size; ++i) json += std::format("{:02x}", uint8_t(text[i]));
        emit("fruitbridge.note", json + "\"}");
    }
}

void VISE_CALL tick(void*, double) {
    hear();
    if (const int x = touch::look_x.exchange(0), y = touch::look_y.exchange(0); x || y)
        emit("fruitbridge.look", std::format("{{\"x\":{},\"y\":{}}}", x, y));
    if (static bool once; !once) {
        once = true;
        log(VISE_LOG_INFO, std::format("FruitBridge: mouse readers filtered: {}", touch::filter()));
    }
    if (touch::on && (!visible || state != State::live || !touch::focused())) touch::set(false);
    static uint64_t shown;
    const uint64_t cursor = !touch::on ? 0 : 1ull << 40 | uint64_t(touch::held) << 32 | uint64_t(touch::y) << 16 | uint64_t(touch::x);
    if (cursor != shown) {
        shown = cursor;
        emit("fruitbridge.cursor", std::format("{{\"on\":{},\"x\":{},\"y\":{},\"down\":{}}}",
            cursor != 0, int(touch::x), int(touch::y), bool(touch::held)));
    }
    static bool told_large;
    if (const bool large = touch::large; large != told_large) {
        told_large = large;
        emit("fruitbridge.large", large ? "{\"on\":true}" : "{\"on\":false}");
        log(VISE_LOG_INFO, large ? "FruitBridge: large window open" : "FruitBridge: large window closed");
    }
    if (!visible || (!bridge() && !old_vise)) return;
    if (const State now = old_vise ? State::old : state.load(); tell || now != told || brightness != told_brightness) {
        told = now;
        told_brightness = brightness;
        tell = false;
        emit("fruitbridge.status", std::format("{{\"state\":\"{}\",\"brightness\":{}}}",
            now == State::old ? "old" : now == State::live ? "live" : now == State::missing ? "missing" : "waiting", told_brightness));
    }
    if (old_vise) return;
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

void VISE_CALL opened(void*, vise_str_view_t, vise_str_view_t json) {
    const bool emulator = json.data && std::string_view(json.data, json.len).find("\"virtual\"") != std::string_view::npos;
    if (emulated != emulator) {
        switching = true;
        emulated = emulator;
        state = State::waiting;
    }
    { std::lock_guard lock(frame_lock); fresh = false; }
    if (state == State::live) state = State::waiting;
    tell = true;
    wanted = true;
    visible = true;
    SetEvent(shown_event);
}
void VISE_CALL closed(void*, vise_str_view_t, vise_str_view_t) {
    visible = false;
    touch::look(false);
    ResetEvent(shown_event);
    touch::set(false);
}

void VISE_CALL listened(void*, vise_str_view_t, vise_str_view_t) {
    if (wanted && emulated) touch::push(touch::Microphone, 0);
}

void VISE_CALL touched(void*, vise_str_view_t, vise_str_view_t) {
    touch::set(!touch::on && visible && state == State::live && touch::focused());
}

void VISE_CALL enlarged(void*, vise_str_view_t, vise_str_view_t) {
    touch::set_large(!touch::large && visible && emulated && state == State::live && touch::focused());
}

// Seven numbers in one text, only when something changed.
void VISE_CALL turned(void*, vise_str_view_t, vise_str_view_t json) {
    around = json.data && std::string_view(json.data, json.len).find("\"1\"") != std::string_view::npos;
}

void VISE_CALL padded(void*, vise_str_view_t, vise_str_view_t json) {
    if (!json.data) return;
    const std::string text(json.data, json.len);
    const auto at = text.find(":\"");
    std::array<int, 7> now{};
    if (at != std::string::npos && sscanf_s(text.c_str() + at + 2, "%d,%d,%d,%d,%d,%d,%d",
            &now[0], &now[1], &now[2], &now[3], &now[4], &now[5], &now[6]) == 7) touch::pad(now);
}

// From the game's own phone to Virtual Android: what it is, and the text.
void VISE_CALL texted(void*, vise_str_view_t, vise_str_view_t json) {
    if (!wanted || !emulated || !json.data) return;
    const std::string_view all(json.data, json.len);
    const auto at = all.find(":\"");
    if (at == all.npos || at + 2 >= all.size()) return;
    const int what = all[at + 2] - '0';
    const auto digit = [](char c) { return c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10 : -1; };
    std::string text;
    for (auto i = at + 3; i + 1 < all.size() && text.size() < 900; i += 2) {
        const int high = digit(all[i]), low = digit(all[i + 1]);
        if (high < 0 || low < 0) break;
        text += char(high << 4 | low);
    }
    if (what >= 1 && what <= 3) touch::push_text(text, what);
}

// Volume and playback, also while the phone is stowed. The payload names the key.
void VISE_CALL media(void*, vise_str_view_t, vise_str_view_t json) {
    static constexpr std::pair<std::string_view, touch::Kind> keys[]{{"\"volume_up\"", touch::VolumeUp},
        {"\"volume_down\"", touch::VolumeDown}, {"\"previous\"", touch::Previous},
        {"\"play_pause\"", touch::PlayPause}, {"\"next\"", touch::Next}};
    if (!wanted || !json.data) return;
    for (const auto& [name, kind] : keys)
        if (std::string_view(json.data, json.len).find(name) != std::string_view::npos) return touch::push(kind);
}

void stop() {
    touch::stop();
    if (quit) SetEvent(quit);
    if (reader_thread.joinable()) reader_thread.join();
    if (receiver_thread.joinable()) receiver_thread.join();
    if (quit) CloseHandle(quit);
    if (shown_event) CloseHandle(shown_event);
    if (notes != INVALID_HANDLE_VALUE) CloseHandle(std::exchange(notes, INVALID_HANDLE_VALUE));
    quit = shown_event = nullptr;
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
    constexpr vise_str_view_t open{"fruitbridge.screen.open", 23}, close{"fruitbridge.screen.close", 24},
        toggle{"fruitbridge.touch.toggle", 24}, keys{"fruitbridge.media", 17},
        window{"fruitbridge.large.toggle", 24}, controller{"fruitbridge.pad", 15},
        text{"fruitbridge.text", 16}, microphone{"fruitbridge.microphone", 22}, circle{"fruitbridge.around", 18};
    auto status = host->register_tick(host->ctx, tick, nullptr, &tick_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, open, opened, nullptr, &open_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, close, closed, nullptr, &close_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, toggle, touched, nullptr, &touch_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, keys, media, nullptr, &media_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, window, enlarged, nullptr, &large_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, controller, padded, nullptr, &pad_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, text, texted, nullptr, &text_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, microphone, listened, nullptr, &mic_handle);
    if (status == VISE_OK) status = host->subscribe_event(host->ctx, circle, turned, nullptr, &around_handle);
    quit = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    notes = CreateMailslotW(std::format(L"\\\\.\\mailslot\\FruitBridge_Notes_{}", GetCurrentProcessId()).c_str(), 1024, 0, nullptr);
    shown_event = CreateEventW(nullptr, TRUE, FALSE, std::format(L"Local\\FruitBridge_Visible_{}", GetCurrentProcessId()).c_str());
    if (status == VISE_OK && (!quit || !shown_event)) status = VISE_ERR_INTERNAL;
    if (status == VISE_OK) {
        try {
            touch::start();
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
    host->unsubscribe_event(host->ctx, touch_handle);
    host->unsubscribe_event(host->ctx, media_handle);
    host->unsubscribe_event(host->ctx, large_handle);
    host->unsubscribe_event(host->ctx, pad_handle);
    host->unsubscribe_event(host->ctx, text_handle);
    host->unsubscribe_event(host->ctx, mic_handle);
    host->unsubscribe_event(host->ctx, around_handle);
    stop();
    if (!touch::unfilter()) { // Another plugin wrapped the same reader: never leave it a dangling pointer.
        HMODULE self{};
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
            reinterpret_cast<const wchar_t*>(&tick), &self);
    }
    host = nullptr;
}
