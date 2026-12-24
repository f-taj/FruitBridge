// SPDX-License-Identifier: GPL-3.0-or-later
// FruitBridge for Windows. Copyright (c) 2026 ftaj.
// A page in VISE's own menu (vise-menu.asi). The table of functions is part of
// VISE's plugins/vise-menu/src/plugin_menu_registry.hpp, Copyright (c) 2026 letilav0 (MIT).
#pragma once
#include <windows.h>
#include <cstdint>
#include <vise.h>

namespace menu {
using Row = uint64_t;
struct Api { // Menu extension ABI 1.2, in this order.
    uint32_t size;
    uint16_t major, minor;
    vise_status_t(VISE_CALL* register_submenu)(const char* page, const char* title, const char* text, Row*);
    vise_status_t(VISE_CALL* unregister_submenu)(Row);
    vise_status_t(VISE_CALL* register_action)(const char* page, const char* label, const char* text, void(VISE_CALL*)(void*), void*, Row*);
    vise_status_t(VISE_CALL* register_toggle)(const char* page, const char* label, const char* text, int32_t, void(VISE_CALL*)(void*, int32_t), void*, Row*);
    vise_status_t(VISE_CALL* unregister_item)(Row);
    vise_status_t(VISE_CALL* set_toggle_state)(Row, int32_t);
    int32_t(VISE_CALL* is_menu_open)();
    vise_status_t(VISE_CALL* register_int)(const char* page, const char* label, const char* text, int32_t now, int32_t min, int32_t max, int32_t step,
        void(VISE_CALL*)(void*, int32_t), void*, Row*);
    void* register_float;
    void* register_list;
    vise_status_t(VISE_CALL* register_header)(const char* page, const char* label, Row*);
    vise_status_t(VISE_CALL* set_int)(Row, int32_t);
    void *set_float, *set_list_index, *register_info, *set_info_text;
    vise_status_t(VISE_CALL* set_label)(Row, const char*);
    vise_status_t(VISE_CALL* set_description)(Row, const char*);
};

// Null until VISE's menu is there, and with one that is too old.
inline const Api* find() {
    const HMODULE module = GetModuleHandleW(L"vise-menu.asi");
    const auto get = module ? reinterpret_cast<const Api*(VISE_CALL*)()>(GetProcAddress(module, "vise_menu_get_ext_v1")) : nullptr;
    const Api* api = get ? get() : nullptr;
    return api && api->major == 1 && api->size >= sizeof(Api) ? api : nullptr;
}
}
