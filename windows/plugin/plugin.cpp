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
#include <utility>
#include <vector>
#include <vise.h>
#include <vise/game_ui.hpp>
#include "handset.hpp"
#include "menu.hpp"
#include "touch.hpp"

namespace {
constexpr DWORD kMagic = 0x56504846, kHeader = 64;
constexpr uint32_t kWidth = 576, kHeight = 1024, kBytes = kWidth * kHeight * 4;
// A replaced picture is freed at once. Rotating means that the one freed was
// last drawn several uploads earlier.
constexpr unsigned kRing = 8;

const vise_host_api_v1* host;
vise_handle_t tick_handle;
std::vector<vise_handle_t> event_handles;
static_assert(touch::kWidth == 576 && touch::kHeight == 1024); // The picture's size.
vise_gameui_api_v1 ui;
HANDLE quit;
HANDLE notes = INVALID_HANDLE_VALUE; // Android's notifications arrive here.
std::atomic<bool> filming{}; // An app uses the front camera: Android is drawn on the game's own screen.
std::atomic<bool> around{}; // The back one goes around the character: the same.
std::thread receiver_thread, reader_thread, lister_thread;
std::filesystem::path folder;

std::atomic<bool> visible{}, wanted{};
std::atomic<bool> emulated{}; // Virtual Android was chosen, not the USB phone.
std::atomic<bool> switching{}; // The other receiver may still be sending its pictures.
std::atomic<bool> alive{}; // Android runs: it has shown a picture since it was started. Also while the phone is put away.
std::atomic<bool> paused{true}; // The game's pause menu is open, or the script does not run: all keys are the game's.
// A notification can be opened for a while: its card shows for 7 seconds. The receiver repeats a call while it rings.
constexpr ULONGLONG kOpens = 8000, kRings = 5000;
std::atomic<ULONGLONG> noted{}, rang{}; // When each was last told. 0: never, or it is over.
std::atomic<bool> rang_phone{}; // The call is one of the phone itself: it can be declined from here.
std::atomic<bool> let_go{}; // The receiver that wrote the shared memory has ended.
HANDLE shown_event; // Set while the phone shows Android. Virtual Android rests without it.
std::atomic<unsigned> brightness{75}; // Percent, from FruitBridge.ini.
enum class State { waiting, live, missing, old, failed };
std::atomic<State> state{State::waiting};
State told = State::missing;
unsigned told_brightness{};
bool tell{};

std::mutex frame_lock; // Guards ready and fresh. Never held while waiting.
std::vector<uint8_t> ready(kBytes);
bool fresh{};
bool stands{}; // A landscape picture that was stood up: `ready` is a wide one.
unsigned ring{};

void log(vise_log_level_t level, const std::string& text) {
    host->log(host->ctx, level, {text.data(), text.size()});
}
void emit(const char* name, const std::string& json) {
    host->emit_event(host->ctx, {name, std::strlen(name)}, {json.data(), json.size()}, 0);
}

// A fault of ours must not go on into VISE or end a thread of ours: either can close the game.
// It is told once, and one that comes back all the time ends our part.
constexpr unsigned kFaults = 20;
std::atomic<unsigned> faults{};
template <class What> void guarded(What&& what) {
    if (faults >= kFaults) return;
    try { what(); } catch (...) { ++faults; }
}
template <vise_event_fn call> void VISE_CALL safe(void* user, vise_str_view_t name, vise_str_view_t json) {
    guarded([&] { call(user, name, json); });
}
// A thread of ours starts again after a fault, until the plugin ends.
template <void (*work)()> void lasting() {
    do guarded(work);
    while (WaitForSingleObject(quit, 500) == WAIT_TIMEOUT && faults < kFaults);
}

// Text that is safe in JSON.
std::string plain(std::string_view text) {
    std::string out;
    for (const char c : text) {
        if (uint8_t(c) < 32) continue;
        if (c == '\\' || c == '"') out += '\\';
        out += c;
    }
    return out;
}

// The 3D phone turns with Android, if the player wants it and this build of the game is known.
std::atomic<bool> may_turn{true}, can_turn{}, may_hold{true};
// While Android is drawn on the game's own screen, the phone in the hand stays upright.
bool on_screen() { return touch::large || filming || around; }

// ---- What the player can change in FruitBridge.ini, while the game runs too.
struct Key { const wchar_t* setting; const char* name; const wchar_t* usual; };
constexpr Key kKeys[touch::kHotkeys]{{L"LargeWindow", "large", L"F12"}, {L"Microphone", "microphone", L"F5"}, {L"Menu", "menu", L"Tab"},
    {L"TouchCursor", "touch", L"8"}, {L"Rotate", "rotate", L"9"}, {L"VolumeDown", "volume_down", L"3"}, {L"VolumeUp", "volume_up", L"4"},
    {L"Previous", "previous", L"5"}, {L"PlayPause", "play_pause", L"6"}, {L"Next", "next", L"7"},
    {L"Answer", "answer", L"PageUp"}, {L"Decline", "decline", L"PageDown"}};
struct Named { const wchar_t* name; uint8_t vk; };
constexpr Named kNamed[]{{L"Tab", VK_TAB}, {L"Space", VK_SPACE}, {L"Insert", VK_INSERT}, {L"Delete", VK_DELETE}, {L"Home", VK_HOME},
    {L"End", VK_END}, {L"PageUp", VK_PRIOR}, {L"PageDown", VK_NEXT}, {L"Up", VK_UP}, {L"Down", VK_DOWN}, {L"Left", VK_LEFT}, {L"Right", VK_RIGHT},
    {L"Plus", VK_ADD}, {L"Minus", VK_SUBTRACT}, {L"Multiply", VK_MULTIPLY}, {L"Divide", VK_DIVIDE}};
// 0: none, or not a name of a key.
uint8_t key_number(const std::wstring& text) {
    if (text.size() == 1) {
        const wchar_t c = towupper(text[0]);
        return (c >= L'A' && c <= L'Z') || (c >= L'0' && c <= L'9') ? uint8_t(c) : 0;
    }
    for (const auto& [name, vk] : kNamed)
        if (!_wcsicmp(name, text.c_str())) return vk;
    const bool pad = !_wcsnicmp(text.c_str(), L"Num", 3);
    if (!pad && towupper(text[0]) != L'F') return 0;
    wchar_t* end{};
    const long number = wcstol(text.c_str() + (pad ? 3 : 1), &end, 10);
    if (*end || !iswdigit(end[-1])) return 0;
    if (pad) return number <= 9 ? uint8_t(VK_NUMPAD0 + number) : 0;
    return number >= 1 && number <= 24 ? uint8_t(VK_F1 + number - 1) : 0;
}
// The name that `key_number` reads. Empty: that key cannot be chosen.
std::wstring key_name(DWORD vk) {
    if ((vk >= 'A' && vk <= 'Z') || (vk >= '0' && vk <= '9')) return std::wstring(1, wchar_t(vk));
    if (vk >= VK_F1 && vk <= VK_F24) return std::format(L"F{}", vk - VK_F1 + 1);
    if (vk >= VK_NUMPAD0 && vk <= VK_NUMPAD9) return std::format(L"Num{}", vk - VK_NUMPAD0);
    for (const auto& [name, number] : kNamed)
        if (number == vk) return name;
    return {};
}
std::string narrow(const wchar_t* text) { // Only plain letters get here.
    std::string out;
    for (; *text; ++text) out += char(*text);
    return out;
}
std::mutex settings_lock; // Guards the text.
std::string key_names; // For the script, as JSON.
std::atomic<bool> tell_settings{};
std::atomic<bool> notifications{true}, vulkan{};
std::wstring ini() { return (folder / L"FruitBridge.ini").wstring(); }
void keep(const wchar_t* section, const wchar_t* name, const std::wstring& value) {
    if (!WritePrivateProfileStringW(section, name, value.c_str(), ini().c_str()))
        log(VISE_LOG_WARN, "FruitBridge: FruitBridge.ini could not be changed");
}
std::wstring key_text(int i) {
    wchar_t text[32]{};
    GetPrivateProfileStringW(L"Keys", kKeys[i].setting, kKeys[i].usual, text, 32, ini().c_str());
    return key_number(text) ? text : L"";
}

// Whose buttons to draw: 2 for PlayStation's, else 0. Without a controller it stays as it was.
int controller(int before) {
    UINT count{};
    if (GetRawInputDeviceList(nullptr, &count, sizeof(RAWINPUTDEVICELIST)) || !count) return before;
    std::vector<RAWINPUTDEVICELIST> devices(count);
    count = GetRawInputDeviceList(devices.data(), &count, sizeof(RAWINPUTDEVICELIST));
    if (count == UINT(-1)) return before; // One was connected just now.
    devices.resize(count);
    int maker = before;
    for (const auto& device : devices) {
        RID_DEVICE_INFO info{sizeof info};
        UINT size = sizeof info;
        if (device.dwType != RIM_TYPEHID || GetRawInputDeviceInfoW(device.hDevice, RIDI_DEVICEINFO, &info, &size) == UINT(-1)) continue;
        if (info.hid.usUsagePage != 1 || (info.hid.usUsage != 4 && info.hid.usUsage != 5)) continue; // Joysticks and gamepads.
        if (info.hid.dwVendorId == 0x054C) return 2;
        maker = 0;
    }
    return maker;
}

void read_settings() {
    static ULONGLONG looked;
    static int maker;
    bool other = false;
    if (!looked || GetTickCount64() - looked > 2000) {
        looked = GetTickCount64();
        const int before = std::exchange(maker, controller(maker));
        other = maker != before;
    }
    static std::filesystem::file_time_type seen;
    static bool once;
    const auto path = folder / L"FruitBridge.ini";
    std::error_code error;
    const auto now = std::filesystem::last_write_time(path, error);
    if (std::exchange(once, true) && now == seen && !other) return;
    seen = now;
    const auto file = path.wstring();
    brightness = std::clamp(GetPrivateProfileIntW(L"Display", L"Brightness", 75, file.c_str()), 20u, 100u);
    may_turn = GetPrivateProfileIntW(L"Display", L"TurnPhone", 1, file.c_str()) != 0;
    may_hold = GetPrivateProfileIntW(L"Display", L"HoldPhone", 1, file.c_str()) != 0;
    notifications = GetPrivateProfileIntW(L"Virtual", L"Notifications", 1, file.c_str()) != 0;
    vulkan = GetPrivateProfileIntW(L"Virtual", L"GameVulkan", 0, file.c_str()) == 1;
    std::string names = "buttons=script"; // The controller is the script's to read.
    for (int i = 0; i < touch::kHotkeys; ++i) {
        const auto text = key_text(i);
        touch::bound[i] = key_number(text);
        std::string name = narrow(text.c_str());
        if (i == touch::MenuKey) name += name.empty() ? "D-pad up" : " / D-pad up";
        // As text, and in numbers to draw it: the key, what is held with it, the controller's buttons.
        // The script reads these two: L1 with the D-pad's right or left.
        const int pad = i == touch::AnswerKey ? 1 << 10 | 1 << 9 : i == touch::DeclineKey ? 1 << 10 | 1 << 8 : 0;
        names += std::format("\\n{0}={1}\\n{0}#={2}:0:{3}", kKeys[i].name, name, int(touch::bound[i]), pad);
    }
    names += std::format("\\ncontroller={}", maker);
    std::lock_guard lock(settings_lock);
    key_names = std::format("{{\"s\":\"{}\"}}", names);
    tell_settings = true;
}

bool within(const std::atomic<ULONGLONG>& at, ULONGLONG time) {
    const ULONGLONG then = at;
    return then && GetTickCount64() - then < time;
}
// Those hotkeys that do something now, as `takes` in the Linux version.
unsigned takes() {
    if (paused || !wanted) return 0;
    const auto bit = [](bool yes, touch::Hotkey key) { return yes ? 1u << key : 0u; };
    if (touch::large) return bit(true, touch::LargeKey) | bit(true, touch::MicrophoneKey);
    const bool live = visible && state == State::live, rings = within(rang, kRings);
    return bit(rings || (!visible && within(noted, kOpens)), touch::AnswerKey) | bit(rings && rang_phone, touch::DeclineKey) |
        bit(emulated && alive, touch::MicrophoneKey) | bit(visible, touch::MenuKey) | bit(live, touch::TouchKey) | bit(live, touch::LargeKey) |
        bit(live, touch::RotateKey) | bit(alive, touch::VolumeDownKey) | bit(alive, touch::VolumeUpKey) |
        bit(alive, touch::PreviousKey) | bit(alive, touch::PlayPauseKey) | bit(alive, touch::NextKey);
}

// ---- The PC's microphones. The receiver lists them, and reads which one was picked
// from a file when the player turns the microphone on.
std::mutex list_lock;
std::vector<std::pair<std::string, std::string>> listed; // The name and the text of each. The first one: as Windows has it.
bool list_new{};
std::atomic<bool> listing{};

void list_microphones() {
    SECURITY_ATTRIBUTES inherit{sizeof inherit, nullptr, TRUE};
    HANDLE from{}, to{};
    if (!CreatePipe(&from, &to, &inherit, 1 << 16)) return; // Room for all of it: nobody waits.
    SetHandleInformation(from, HANDLE_FLAG_INHERIT, 0);
    SIZE_T size{};
    InitializeProcThreadAttributeList(nullptr, 1, 0, &size);
    std::vector<std::byte> storage(size);
    STARTUPINFOEXW info{};
    info.StartupInfo.cb = sizeof info;
    info.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    info.StartupInfo.hStdOutput = to;
    info.lpAttributeList = reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(storage.data());
    PROCESS_INFORMATION pi{};
    const auto exe = folder / L"fruitbridge.exe";
    std::wstring command = L"\"" + exe.wstring() + L"\" --microphones";
    bool ok = false;
    if (InitializeProcThreadAttributeList(info.lpAttributeList, 1, 0, &size)) {
        ok = UpdateProcThreadAttribute(info.lpAttributeList, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &to, sizeof to, nullptr, nullptr) &&
            CreateProcessW(exe.c_str(), command.data(), nullptr, nullptr, TRUE, CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT,
                nullptr, folder.c_str(), &info.StartupInfo, &pi);
        DeleteProcThreadAttributeList(info.lpAttributeList);
    }
    CloseHandle(to);
    std::string text;
    if (ok) {
        const HANDLE either[]{pi.hProcess, quit};
        if (WaitForMultipleObjects(2, either, FALSE, 5000) != WAIT_OBJECT_0) TerminateProcess(pi.hProcess, 1);
        char part[4096];
        for (DWORD got{}; ReadFile(from, part, sizeof part, &got, nullptr) && got;) text.append(part, got);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    }
    CloseHandle(from);
    std::vector<std::pair<std::string, std::string>> found{{"", "System default"}};
    for (size_t at = 0; at < text.size() && found.size() < 40;) {
        const auto end = (std::min)(text.find('\n', at), text.size());
        const auto line = text.substr(at, end - at);
        if (const auto tab = line.find('\t'); tab != line.npos && tab) found.emplace_back(line.substr(0, tab), line.substr(tab + 1));
        at = end + 1;
    }
    std::lock_guard lock(list_lock);
    listed = std::move(found);
    list_new = true;
}

// On the script thread. The picked one is 0 when it is not connected.
void tell_microphones() {
    std::unique_lock lock(list_lock, std::try_to_lock);
    if (!lock || !std::exchange(list_new, false)) return;
    char picked[400]{};
    if (HANDLE file = CreateFileW((folder / L"microphone").c_str(), GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING, 0, nullptr); file != INVALID_HANDLE_VALUE) {
        DWORD got{};
        if (!ReadFile(file, picked, sizeof picked - 1, &got, nullptr)) picked[0] = 0;
        CloseHandle(file);
    }
    size_t at = 0;
    std::string texts;
    for (size_t i = 0; i < listed.size(); ++i) {
        if (!at && listed[i].first == picked) at = i + 1;
        texts += (i ? "\\n" : "") + plain(listed[i].second);
    }
    emit("fruitbridge.microphones.list", std::format("{{\"s\":\"{}\",\"picked\":{}}}", texts, at));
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
    ~Receiver() { close(); }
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

std::atomic<bool> try_again{}; // The player opened Android once more.
void supervise() {
    Receiver child;
    ULONGLONG retry{};
    int failures{}; // In a row, without a picture.
    while (WaitForSingleObject(quit, 150) == WAIT_TIMEOUT) {
        read_settings();
        const bool emulator = emulated;
        if (alive || try_again.exchange(false)) {
            if (failures >= 2 && !child.process) retry = 0;
            failures = 0;
        }
        if (child.process) {
            const bool runs = WaitForSingleObject(child.process, 0) == WAIT_TIMEOUT;
            if (runs && child.emulator == emulator) { switching = false; continue; }
            failures = runs || alive ? 0 : failures + 1;
            child.close();
            let_go = true;
            WaitForSingleObject(quit, 100); // Until the reader has noticed.
            switching = filming = alive = false;
            touch::look(false);
            retry = runs ? 0 : GetTickCount64() + (emulator ? 10000 : 3000);
        }
        switching = false;
        if (!wanted || GetTickCount64() < retry) continue;
        // Every try can take minutes and much of the PC: the player decides about a third one.
        if (emulator && failures >= 2) { state = State::failed; continue; }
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

// Stands a landscape picture up: in the phone's picture it lies on its side.
void upright(const std::vector<uint8_t>& from, std::vector<uint8_t>& to, bool right) {
    const auto* in = reinterpret_cast<const uint32_t*>(from.data());
    auto* out = reinterpret_cast<uint32_t*>(to.data());
    for (uint32_t v = 0; v < kWidth; ++v)
        for (uint32_t u = 0; u < kHeight; ++u)
            *out++ = right ? in[(kHeight - 1 - u) * kWidth + v] : in[u * kWidth + kWidth - 1 - v];
}

struct Mapping {
    HANDLE file{}, mutex{}, ready{};
    const uint8_t* view{};
    // Holding on to a dead receiver's memory would stop the next one starting.
    void close() {
        if (view) UnmapViewOfFile(view);
        if (ready) CloseHandle(ready);
        if (mutex) CloseHandle(mutex);
        if (file) CloseHandle(file);
        view = nullptr;
        file = mutex = ready = nullptr;
    }
    ~Mapping() { close(); }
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
    std::vector<uint8_t> raw(kBytes), work(kBytes), stood;
    DWORD last{};
    ULONGLONG seen{};
    DWORD turn{};
    bool stood_up{};
    Tone tone;
    for (;;) {
        // The receiver signals every new picture. Without its event, poll.
        const HANDLE wake[]{quit, shared.ready};
        if (WaitForMultipleObjects(shared.ready ? 2 : 1, wake, FALSE, visible && !shared.ready ? 8 : 50) == WAIT_OBJECT_0) break;
        if (let_go.exchange(false)) { shared.close(); last = 0; }
        if (!visible || switching) { shared.close(); last = 0; continue; }
        if (!shared.view) {
            if (!shared.open()) { WaitForSingleObject(quit, 200); continue; }
            seen = GetTickCount64();
        }
        const DWORD held = WaitForSingleObject(shared.mutex, 5);
        if (held != WAIT_OBJECT_0 && held != WAIT_ABANDONED) continue;
        DWORD head[5];
        std::memcpy(head, shared.view, sizeof head);
        const bool valid = head[0] == kMagic && head[1] == kWidth && head[2] == kHeight;
        const bool changed = valid && head[3] != last;
        if (changed) std::memcpy(raw.data(), shared.view + kHeader, kBytes);
        ReleaseMutex(shared.mutex);
        const auto now = GetTickCount64();
        if (changed) turn = head[4] & 3;
        // A landscape one lies on its side in the picture, as on the 3D phone when it turns. Drawn
        // on the game's own screen it stands: in the large window, or beside a phone that cannot turn.
        const bool wide = (turn & 1) && (on_screen() || !can_turn);
        const bool other = tone.set(brightness, on_screen() || wide) | (std::exchange(stood_up, wide) != wide);
        if (changed || (other && last)) {
            if (changed) { last = head[3]; seen = now; }
            tone.convert(raw.data(), work.data());
            if (wide) {
                stood.resize(kBytes);
                upright(work, stood, turn == 3);
                work.swap(stood);
            }
            {
                std::lock_guard lock(frame_lock);
                ready.swap(work);
                fresh = true;
                stands = wide;
            }
            touch::turned = int(turn);
            alive = true;
            state = State::live;
        } else if (now - seen > 2000) { // A live receiver repeats a still picture twice a second.
            if (state == State::live) { state = State::waiting; alive = false; }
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
ULONGLONG mic_told; // When the microphone was last said to be on.
void hear() {
    static ULONGLONG checked, heard;
    static bool loud;
    if (notes == INVALID_HANDLE_VALUE || GetTickCount64() - checked < 50) return;
    checked = GetTickCount64();
    char text[1024];
    DWORD size{};
    while (ReadFile(notes, text, sizeof text, &size, nullptr) && size) {
        // Android is heard, with either of them: for the car's radio.
        if (text[0] == 2 && size == 1) { heard = checked; continue; }
        if (!wanted) continue;
        // Which camera and whether the microphone is in use, again and again while one is.
        if (text[0] == 1 && size == 3 && text[1] >= '0' && text[1] <= '2' && text[2] >= '0' && text[2] <= '3') {
            filming = text[1] == '2'; // The back one shares the game as it is.
            touch::look(visible && text[1] != '0');
            mic_told = text[2] == '0' ? 0 : checked;
            emit("fruitbridge.live", std::format("{{\"lens\":{},\"mic\":{}}}", text[1], text[2]));
            continue;
        }
        // How far the pairing over Wi-Fi is.
        if (text[0] == 3) {
            if (size == 2 && text[1] >= '0' && text[1] <= '9') emit("fruitbridge.paired", std::format("{{\"s\":\"{}\"}}", text[1]));
            continue;
        }
        if (!notifications) continue;
        // A call: 'p' for one of the phone itself, then who calls. Nothing: it is over.
        const bool call = text[0] == 4;
        if (call) {
            rang_phone = size > 1 && text[1] == 'p';
            rang = size > 1 ? checked : 0;
        } else if (!visible) noted = checked; // With the phone out no card shows.
        std::string json = "{\"s\":\"";
        for (DWORD i = call; i < size; ++i) json += std::format("{:02x}", uint8_t(text[i]));
        emit(call ? "fruitbridge.ring" : "fruitbridge.note", json + "\"}");
    }
    if (const bool now = heard && checked - heard < 600; std::exchange(loud, now) != now)
        emit("fruitbridge.loud", now ? "{\"on\":true}" : "{\"on\":false}");
}

// ---- The page in VISE's own menu. Its functions run on the script thread.
namespace page {
constexpr const char* kPage = "fruitbridge";
constexpr const char* kLabels[touch::kHotkeys]{"Large window", "Microphone on or off", "Mode menu", "Touch cursor", "Turn Android's screen",
    "Volume down", "Volume up", "Previous", "Play or pause", "Next", "Open Android notification / answer call", "Decline Android call"};
constexpr const char* kHelp = "Choose this row, then press the new key. Esc: leave it as it is. Backspace: no key.";
const menu::Api* api;
menu::Row submenu{}, bright{}, turns{}, holds{}, notes_row{}, vulkan_row{}, rows[touch::kHotkeys]{};
int choosing = -1;
ULONGLONG until;

void show() {
    if (!api) return;
    api->set_int(bright, int32_t(brightness.load()));
    api->set_toggle_state(turns, may_turn);
    api->set_toggle_state(holds, may_hold);
    api->set_toggle_state(notes_row, notifications);
    api->set_toggle_state(vulkan_row, vulkan);
    for (int i = 0; i < touch::kHotkeys; ++i) {
        const auto key = narrow(key_text(i).c_str());
        api->set_label(rows[i], std::format("{}:   {}", kLabels[i], i == choosing ? "press a key..." : key.empty() ? "none" : key).c_str());
    }
}
void VISE_CALL choose(void* which) {
    choosing = int(reinterpret_cast<intptr_t>(which));
    until = GetTickCount64() + 10000;
    touch::capture(true);
    show();
}
void finish() {
    choosing = -1;
    touch::capture(false);
    show();
}
void take(DWORD vk) {
    const auto name = vk == VK_BACK ? std::wstring() : key_name(vk);
    if (vk != VK_BACK && name.empty()) { // Enter, Ctrl and the like.
        api->set_label(rows[choosing], std::format("{}:   not that one, press another...", kLabels[choosing]).c_str());
        return;
    }
    // One that is in use changes places with this one.
    if (vk != VK_BACK)
        for (int i = 0; i < touch::kHotkeys; ++i)
            if (i != choosing && key_number(key_text(i)) == vk) keep(L"Keys", kKeys[i].setting, key_text(choosing));
    keep(L"Keys", kKeys[choosing].setting, name);
    finish();
}
void VISE_CALL usual(void*) {
    for (const auto& key : kKeys) keep(L"Keys", key.setting, key.usual);
    finish();
}
void add() {
    api = menu::find();
    if (!api || api->register_submenu(kPage, "FruitBridge", "Android on the in-game phone", &submenu) != VISE_OK) { api = nullptr; return; }
    const auto toggle = [](const char* label, const char* text, bool now, void(VISE_CALL* set)(void*, int32_t), menu::Row* row) {
        api->register_toggle(kPage, label, text, now, set, nullptr, row);
    };
    api->register_int(kPage, "Brightness", "Of Android on the in-game phone, in percent.", int32_t(brightness.load()), 20, 100, 5,
        [](void*, int32_t now) { keep(L"Display", L"Brightness", std::to_wstring(now)); }, nullptr, &bright);
    toggle("Turn the 3D phone for landscape apps", "Off: they open in a window at the side.", may_turn,
        [](void*, int32_t on) { keep(L"Display", L"TurnPhone", on ? L"1" : L"0"); }, &turns);
    toggle("Hold the turned phone with the fingers", "Off: the hand stays as it is for an upright phone.", may_hold,
        [](void*, int32_t on) { keep(L"Display", L"HoldPhone", on ? L"1" : L"0"); }, &holds);
    toggle("Android's notifications", "Shown in the game, with their text, while the phone is put away.", notifications,
        [](void*, int32_t on) { keep(L"Virtual", L"Notifications", on ? L"1" : L"0"); }, &notes_row);
    toggle("Vulkan for Android games (experimental)", "It can freeze Android. Applies when Android starts again.", vulkan,
        [](void*, int32_t on) { keep(L"Virtual", L"GameVulkan", on ? L"1" : L"0"); }, &vulkan_row);
    menu::Row row{};
    api->register_header(kPage, "Keys", &row);
    for (int i = 0; i < touch::kHotkeys; ++i) api->register_action(kPage, kLabels[i], kHelp, choose, reinterpret_cast<void*>(intptr_t(i)), &rows[i]);
    api->register_action(kPage, "Usual keys again", "All of them as they were at first.", usual, nullptr, &row);
    show();
}
void tick(bool changed) {
    static int tries;
    if (!api && tries < 30 && changed) { // Once a second. VISE's menu may be loaded later.
        ++tries;
        add();
    }
    if (choosing >= 0) {
        if (const DWORD vk = touch::captured.exchange(0); vk == VK_ESCAPE || GetTickCount64() > until || !api->is_menu_open()) finish();
        else if (vk) take(vk);
    }
    if (changed && choosing < 0) show();
}
void remove() {
    if (api) api->unregister_submenu(submenu); // With its rows.
    api = nullptr;
}
}

// The 3D phone turns like Android. Where that cannot be, a small window opens.
void turn_phone(double dt) {
    can_turn = may_turn && handset::phone != 0;
    const bool turns = can_turn && visible && state == State::live && !on_screen();
    static bool once, strange, held;
    if (!handset::step(!turns ? 0.0f : touch::turned == 1 ? 1.0f : touch::turned == 3 ? -1.0f : 0.0f, dt, may_hold) && !std::exchange(strange, true))
        log(VISE_LOG_WARN, "FruitBridge: this body's arm is not known, the hand stays as it is");
    if (grip::posed && !std::exchange(held, true)) log(VISE_LOG_INFO, "FruitBridge: the hand holds the phone on its side");
    if (handset::drawn && !std::exchange(once, true)) log(VISE_LOG_INFO, "FruitBridge: 3D phone turned sideways");
}

void VISE_CALL tick(void*, double dt) {
    hear();
    turn_phone(dt);
    tell_microphones();
    // Again and again: the script may start later.
    static ULONGLONG named;
    if (tell_settings.exchange(false) || GetTickCount64() - named > 1000) {
        named = GetTickCount64();
        {
            std::lock_guard lock(settings_lock);
            emit("fruitbridge.keys", key_names);
        }
        page::tick(true);
    } else page::tick(false);
    touch::listen_keys(takes() != 0);
    for (unsigned now = touch::pressed.exchange(0), i = 0; i < touch::kHotkeys; ++i)
        if (now >> i & 1) emit("fruitbridge.key", std::format("{{\"s\":\"{}\"}}", kKeys[i].name));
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
    static int told_turn;
    static bool told_beside;
    const bool beside = (touch::turned & 1) && !can_turn;
    if (const State now = old_vise ? State::old : state.load(); tell || now != told || brightness != told_brightness || touch::turned != told_turn || beside != told_beside) {
        told = now;
        told_beside = beside;
        told_turn = touch::turned;
        told_brightness = brightness;
        tell = false;
        emit("fruitbridge.status", std::format("{{\"state\":\"{}\",\"brightness\":{},\"turn\":{},\"beside\":{}}}",
            now == State::old ? "old" : now == State::live ? "live" : now == State::missing ? "missing" : now == State::failed ? "failed" : "waiting", told_brightness,
            told_turn, beside));
    }
    if (old_vise) return;
    std::unique_lock lock(frame_lock, std::try_to_lock);
    if (!lock || !fresh) return;
    fresh = false;
    const bool wide = stands;
    const uint32_t width = wide ? kHeight : kWidth, height = wide ? kWidth : kHeight;
    const auto name = std::format("fruitbridge_{}_{}", wide ? "wide" : "android", ring % kRing);
    uint64_t key{};
    const auto status = ui.picture_rgba(ui.ctx, name.c_str(), width, height, ready.data(), ready.size(), &key);
    lock.unlock();
    if (status != VISE_OK) {
        static unsigned refused;
        if (refused++ < 5) log(VISE_LOG_WARN, std::format("FruitBridge: picture refused ({})", vise_status_name(status)));
        return;
    }
    ++ring;
    emit("fruitbridge.frame", std::format("{{\"key\":\"0x{:016X}\",\"name\":\"{}\",\"w\":{},\"h\":{}}}", key, name, width, height));
}

void VISE_CALL safe_tick(void* user, double dt) {
    static bool said;
    guarded([&] {
        if (faults && !std::exchange(said, true))
            log(VISE_LOG_ERROR, "FruitBridge: a fault of its own. If it stops working, start the game again");
        tick(user, dt);
    });
    if (faults < kFaults) return;
    // Our part is over: the keys and the mouse are the game's again.
    wanted = visible = false;
    try { touch::look(false); touch::set(false); touch::listen_keys(false); } catch (...) {}
}

void VISE_CALL opened(void*, vise_str_view_t, vise_str_view_t json) {
    const bool emulator = json.data && std::string_view(json.data, json.len).find("\"virtual\"") != std::string_view::npos;
    if (emulated != emulator) {
        switching = true;
        emulated = emulator;
        alive = false;
        noted = rang = 0;
        state = State::waiting;
    }
    { std::lock_guard lock(frame_lock); fresh = false; }
    if (state == State::live) state = State::waiting;
    tell = true;
    touch::turned = 0;
    wanted = true;
    visible = true;
    try_again = true;
    touch::renew = true;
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
    touch::set_large(!touch::large && visible && state == State::live && touch::focused());
}

std::string_view value(vise_str_view_t json) { // Every payload of ours holds one text.
    const std::string_view all(json.data ? json.data : "", json.data ? json.len : 0);
    const auto at = all.find(":\"");
    if (at == all.npos) return {};
    return all.substr(at + 2, all.find('"', at + 2) - at - 2);
}

void VISE_CALL rested(void*, vise_str_view_t, vise_str_view_t json) { paused = value(json) != "0"; }

// The phone in the player's hand while it shows Android's screen. Empty: it does not any more.
void VISE_CALL held_phone(void*, vise_str_view_t, vise_str_view_t json) {
    static bool refused;
    const auto text = value(json);
    if (!text.empty() && !refused)
        if (const char* problem = handset::install(host)) {
            refused = true;
            log(VISE_LOG_WARN, std::format("FruitBridge: the 3D phone cannot turn, landscape apps use a window: {}", problem));
        }
    static bool stays;
    if (!text.empty() && !refused && !stays)
        if (const char* problem = handset::install_hand(host)) {
            stays = true;
            log(VISE_LOG_WARN, std::format("FruitBridge: the hand stays as it is: {}", problem));
        }
    if (!handset::track(text) && !text.empty() && !refused) log(VISE_LOG_WARN, "FruitBridge: 3D phone not found, landscape apps use a window");
}

// The player's body, for the hand that holds the phone.
void VISE_CALL held_by(void*, vise_str_view_t, vise_str_view_t json) { handset::track_body(value(json)); }

// Turns Android's screen by hand.
void VISE_CALL rotated(void*, vise_str_view_t, vise_str_view_t) {
    if (visible && state == State::live) touch::push(touch::Turn, 0);
}

void VISE_CALL ask_microphones(void*, vise_str_view_t, vise_str_view_t) {
    if (listing.exchange(true)) return;
    if (lister_thread.joinable()) lister_thread.join();
    lister_thread = std::thread([] { guarded(list_microphones); listing = false; });
}

void VISE_CALL pick_microphone(void*, vise_str_view_t, vise_str_view_t json) {
    const size_t at = size_t(atoi(std::string(value(json)).c_str()));
    std::lock_guard lock(list_lock);
    if (at < 1 || at > listed.size()) return;
    const auto& name = listed[at - 1].first;
    HANDLE file = CreateFileW((folder / L"microphone").c_str(), GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
    DWORD written{};
    const bool kept = file != INVALID_HANDLE_VALUE && WriteFile(file, name.data(), DWORD(name.size()), &written, nullptr) && written == name.size();
    if (file != INVALID_HANDLE_VALUE) CloseHandle(file);
    list_new = true;
    // Off and on again: it is opened only then. If it was not kept, it stays as it is.
    if (kept && emulated && mic_told && GetTickCount64() - mic_told < 2000) {
        touch::push(touch::Microphone, 0);
        touch::push(touch::Microphone, 0);
    }
}

void VISE_CALL turned(void*, vise_str_view_t, vise_str_view_t json) {
    around = json.data && std::string_view(json.data, json.len).find("\"1\"") != std::string_view::npos;
}

// Seven numbers in one text, only when something changed.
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

// To the last notification or to the call that rings.
void VISE_CALL answered(void*, vise_str_view_t, vise_str_view_t json) {
    if (!wanted) return;
    noted = 0;
    const auto what = value(json);
    if (what == "open") touch::push(touch::Open, 0);
    else if (what == "accept") touch::push(touch::Accept, 0);
    else if (what == "decline") touch::push(touch::Decline, 0);
}

// The code of a phone that wants to be paired over Wi-Fi.
void VISE_CALL paired(void*, vise_str_view_t, vise_str_view_t json) {
    const auto code = value(json);
    if (wanted && !emulated && code.size() == 6 && std::all_of(code.begin(), code.end(), [](char c) { return c >= '0' && c <= '9'; }))
        touch::push_text(code, 4);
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
    if (lister_thread.joinable()) lister_thread.join();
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
    info->version = {"0.3.2-windows", 13};
    info->author = {"ftaj", 4};
    constexpr std::pair<std::string_view, vise_event_fn> events[]{{"fruitbridge.screen.open", safe<opened>}, {"fruitbridge.screen.close", safe<closed>},
        {"fruitbridge.touch.toggle", safe<touched>}, {"fruitbridge.media", safe<media>}, {"fruitbridge.large.toggle", safe<enlarged>}, {"fruitbridge.pad", safe<padded>},
        {"fruitbridge.text", safe<texted>}, {"fruitbridge.microphone", safe<listened>}, {"fruitbridge.microphones", safe<ask_microphones>},
        {"fruitbridge.microphone.pick", safe<pick_microphone>}, {"fruitbridge.around", safe<turned>}, {"fruitbridge.turn", safe<rotated>},
        {"fruitbridge.paused", safe<rested>}, {"fruitbridge.handset", safe<held_phone>}, {"fruitbridge.body", safe<held_by>},
        {"fruitbridge.answer", safe<answered>}, {"fruitbridge.pair", safe<paired>}};
    auto status = host->register_tick(host->ctx, safe_tick, nullptr, &tick_handle);
    for (const auto& [name, call] : events) {
        vise_handle_t handle{};
        if (status == VISE_OK) status = host->subscribe_event(host->ctx, {name.data(), name.size()}, call, nullptr, &handle);
        if (status == VISE_OK) event_handles.push_back(handle);
    }
    read_settings();
    touch::takes = takes;
    quit = CreateEventW(nullptr, TRUE, FALSE, nullptr);
    notes = CreateMailslotW(std::format(L"\\\\.\\mailslot\\FruitBridge_Notes_{}", GetCurrentProcessId()).c_str(), 1024, 0, nullptr);
    shown_event = CreateEventW(nullptr, TRUE, FALSE, std::format(L"Local\\FruitBridge_Visible_{}", GetCurrentProcessId()).c_str());
    if (status == VISE_OK && (!quit || !shown_event)) status = VISE_ERR_INTERNAL;
    if (status == VISE_OK) {
        try {
            touch::start();
            reader_thread = std::thread(lasting<read>);
            receiver_thread = std::thread(lasting<supervise>);
        } catch (...) { status = VISE_ERR_INTERNAL; }
    }
    if (status != VISE_OK) { // Nothing of it stays behind.
        for (const auto& handle : std::exchange(event_handles, {})) host->unsubscribe_event(host->ctx, handle);
        if (tick_handle.id) host->unregister_tick(host->ctx, tick_handle);
        stop();
        host = nullptr;
    }
    return status;
}

VISE_PLUGIN_SHUTDOWN(const vise_host_api_v1*) {
    if (!host) return;
    visible = wanted = false;
    host->unregister_tick(host->ctx, tick_handle);
    for (const auto& handle : std::exchange(event_handles, {})) host->unsubscribe_event(host->ctx, handle);
    page::remove();
    const bool clean = handset::remove(host);
    stop();
    if (!touch::unfilter() || !clean) { // Another plugin wrapped the same reader: never leave it a dangling pointer.
        HMODULE self{};
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
            reinterpret_cast<const wchar_t*>(&tick), &self);
    }
    host = nullptr;
}
