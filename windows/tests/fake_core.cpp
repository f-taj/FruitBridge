// SPDX-License-Identifier: GPL-3.0-or-later
// Stands in for vise_core.dll: records what the plugin uploads.
#include <windows.h>
#include <cstring>
#include <vise.h>
#include <vise/game_ui.hpp>
extern "C" {
__declspec(dllexport) unsigned uploads, bad_uploads, last_pixel, last_width;
__declspec(dllexport) DWORD upload_thread;
}
static vise_status_t VISE_CALL rgba(void*, const char* name, uint32_t w, uint32_t h, const uint8_t* p, size_t n, uint64_t* key) {
    upload_thread = GetCurrentThreadId();
    if (!name || !((w == 576 && h == 1024) || (w == 1024 && h == 576)) || n != size_t(w) * h * 4 || p[3] != 255) ++bad_uploads;
    last_width = w;
    std::memcpy(&last_pixel, p, 4);
    *key = 0x1000 + uploads++ % 4;
    return VISE_OK;
}
extern "C" __declspec(dllexport) int VISE_CALL vise_core_get_gameui_api(void* out, uint32_t size) {
    static vise_gameui_api_v1 api{};
    api.available = 1;
    api.ctx = &api;
    api.picture_rgba = rgba;
    api.size = size < sizeof api ? size : uint32_t(sizeof api);
    std::memcpy(out, &api, api.size);
    return 1;
}
