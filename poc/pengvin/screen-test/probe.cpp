#include <vise.hpp>
#include <cstdlib>
#include <cstdint>
#include <ctime>
#include <fstream>
#include <string>
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>

extern "C" void fruitbridge_screen_active(int mode);
extern "C" void fruitbridge_android_page(bool open);
extern "C" void fruitbridge_input_paused(bool paused);
extern "C" void fruitbridge_pick_microphone(const void*, size_t);
extern "C" void fruitbridge_handset(const void*, size_t);
static vise_handle_t opened{}, virtual_open{}, closed{}, picker{};
static vise_handle_t radio{}, pause_enter{}, pause_leave{}, handset{};
static const uint64_t* audio_clock{};
static const vise_host_api_v1* display_host{};
extern "C" void fruitbridge_ui_mode_menu() {
    if (display_host) vise::Host(display_host).emit_event("fruitbridge.control.menu", "{}");
}
extern "C" void fruitbridge_ui_selfie(bool on, float shift) {
    if (!display_host) return;
    // Integer thousandths keep the payload independent of the process locale.
    const std::string payload = std::string(R"({"on":)") + (on ? "true" : "false")
        + R"(,"shift":)" + std::to_string(static_cast<int>(shift * 1000.0f)) + "}";
    vise::Host(display_host).emit_event("fruitbridge.camera.selfie", payload.c_str());
}
extern "C" void fruitbridge_ui_large(bool on) {
    if (display_host) vise::Host(display_host).emit_event("fruitbridge.window.large", on ? R"({"on":true})" : R"({"on":false})");
}
extern "C" void fruitbridge_ui_retry() {
    if (display_host) vise::Host(display_host).emit_event("fruitbridge.display.retry", "{}");
}
extern "C" void fruitbridge_ui_boot_failed() {
    if (display_host) vise::Host(display_host).emit_event("fruitbridge.setup.required", R"({"missing":"boot"})");
}
#ifndef FRUITBRIDGE_VERSION
#define FRUITBRIDGE_VERSION "dev"
#endif
static std::string endpoint_path(const char* key, const char* filename) {
    if (key) {
        if (const char* value = std::getenv(key)) return value;
    }
    const char* root = std::getenv("XDG_RUNTIME_DIR");
    return root ? std::string(root) + "/fruitbridge-title-" + std::to_string(getpid()) + "/" + filename : "";
}
static void VISE_CALL check_radio(void* context, vise_str_view_t, vise_str_view_t entry) {
    if (!audio_clock) {
        auto path = endpoint_path("FRUITBRIDGE_AUDIO_CLOCK", "audio-clock");
        int fd = path.empty() ? -1 : open(path.c_str(), O_RDONLY | O_CLOEXEC | O_NOFOLLOW);
        if (fd < 0) return;
        struct stat st{};
        if (fstat(fd, &st) == 0 && S_ISREG(st.st_mode) && st.st_uid == getuid() && st.st_size == 8) {
            void* ptr = mmap(nullptr, 8, PROT_READ, MAP_SHARED, fd, 0);
            if (ptr != MAP_FAILED) audio_clock = static_cast<const uint64_t*>(ptr);
        }
        close(fd);
        if (!audio_clock) return;
    }
    timespec now{};
    clock_gettime(CLOCK_MONOTONIC, &now);
    uint64_t current = uint64_t(now.tv_sec) * 1000000000ULL + now.tv_nsec;
    uint64_t active = __atomic_load_n(audio_clock, __ATOMIC_RELAXED);
    if (active && current >= active && current-active < 600000000ULL)
        vise::Host(static_cast<const vise_host_api_v1*>(context)).emit_event("fruitbridge.radio.off", vise::view(entry));
}
static void VISE_CALL pick(void* context, vise_str_view_t, vise_str_view_t payload) {
    const auto value = vise::view(payload);
    fruitbridge_pick_microphone(value.data(), value.size());
    const char* labels = std::getenv("FRUITBRIDGE_SOURCE_LABELS");
    std::string saved;
    if (!labels) {
        std::ifstream file(endpoint_path(nullptr, "labels"));
        if (std::getline(file, saved)) labels = saved.c_str();
    }
    if (labels) vise::Host(static_cast<const vise_host_api_v1*>(context)).emit_event("fruitbridge.microphone.sources", labels);
}
static void open_provider(int mode, const char* socket_key) {
    fruitbridge_android_page(true);
    if (mode == 2 && access(endpoint_path(nullptr, "virtual-error").c_str(), F_OK) == 0) {
        fruitbridge_ui_boot_failed();
        return;
    }
    if (access(endpoint_path(socket_key, mode == 1 ? "physical" : "virtual").c_str(), F_OK) == 0) {
        fruitbridge_screen_active(mode);
        return;
    }
    if (display_host) {
        const char* status = access(endpoint_path("FRUITBRIDGE_PICKER_SOCKET", "choose").c_str(), F_OK) == 0
            ? (mode == 1 ? R"({"missing":"usb"})" : R"({"missing":"virtual"})")
            : R"({"missing":"launcher"})";
        vise::Host(display_host).emit_event("fruitbridge.setup.required", status);
    }
}
static void VISE_CALL start(void*, vise_str_view_t, vise_str_view_t) {
    open_provider(1, "FRUITBRIDGE_VIDEO_SOCKET");
}
static void VISE_CALL start_virtual(void*, vise_str_view_t, vise_str_view_t) {
    open_provider(2, "FRUITBRIDGE_VIRTUAL_SOCKET");
}
static void VISE_CALL enter_pause(void*, vise_str_view_t, vise_str_view_t) { fruitbridge_input_paused(true); }
static void VISE_CALL leave_pause(void*, vise_str_view_t, vise_str_view_t) { fruitbridge_input_paused(false); }
static void VISE_CALL hold_handset(void*, vise_str_view_t, vise_str_view_t payload) {
    const auto value = vise::view(payload);
    fruitbridge_handset(value.data(), value.size());
}
static void VISE_CALL stop(void*, vise_str_view_t, vise_str_view_t) {
    fruitbridge_android_page(false);
    fruitbridge_screen_active(0);
}

VISE_PLUGIN_ENTRY(const vise_host_api_v1* host, vise_plugin_info_v1* info) {
    vise::Host api(host);
    if (auto s = api.check(); s != VISE_OK) return s;
    if (auto s = vise::fill_info(info, "FruitBridge", FRUITBRIDGE_VERSION, "ftaj"); s != VISE_OK) return s;
    auto s = api.subscribe_event("fruitbridge.screen.open", start, nullptr, &opened);
    if (s == VISE_OK) s = api.subscribe_event("fruitbridge.screen.virtual", start_virtual, nullptr, &virtual_open);
    if (s == VISE_OK) s = api.subscribe_event("fruitbridge.screen.close", stop, nullptr, &closed);
    if (s == VISE_OK) s = api.subscribe_event("fruitbridge.microphone.pick", pick, const_cast<vise_host_api_v1*>(host), &picker);
    if (s == VISE_OK) s = api.subscribe_event("fruitbridge.radio.check", check_radio, const_cast<vise_host_api_v1*>(host), &radio);
    if (s == VISE_OK) s = api.subscribe_event("fruitbridge.pause.enter", enter_pause, nullptr, &pause_enter);
    if (s == VISE_OK) s = api.subscribe_event("fruitbridge.pause.leave", leave_pause, nullptr, &pause_leave);
    if (s == VISE_OK) s = api.subscribe_event("fruitbridge.handset", hold_handset, nullptr, &handset);
    if (s == VISE_OK) display_host = host;
    else {
        if (opened.id != 0) api.unsubscribe_event(opened);
        if (virtual_open.id != 0) api.unsubscribe_event(virtual_open);
        if (closed.id != 0) api.unsubscribe_event(closed);
        if (picker.id != 0) api.unsubscribe_event(picker);
        if (radio.id != 0) api.unsubscribe_event(radio);
        if (pause_enter.id != 0) api.unsubscribe_event(pause_enter);
        if (pause_leave.id != 0) api.unsubscribe_event(pause_leave);
        if (handset.id != 0) api.unsubscribe_event(handset);
    }
    return s;
}
VISE_PLUGIN_SHUTDOWN(const vise_host_api_v1* host) {
    vise::Host api(host);
    display_host = nullptr;
    fruitbridge_android_page(false);
    fruitbridge_screen_active(0);
    api.unsubscribe_event(pause_enter);
    api.unsubscribe_event(pause_leave);
    api.unsubscribe_event(handset);
    fruitbridge_input_paused(false);
    api.unsubscribe_event(radio);
    if (audio_clock) {
        munmap(const_cast<uint64_t*>(audio_clock), 8);
        audio_clock = nullptr;
    }
    api.unsubscribe_event(picker);
    api.unsubscribe_event(opened);
    api.unsubscribe_event(virtual_open);
    api.unsubscribe_event(closed);
}
