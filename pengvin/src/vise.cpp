// SPDX-License-Identifier: GPL-3.0-or-later
// FruitBridge for PengVIn. Copyright (c) 2026 ftaj.
// VISE's C++ side, as plain functions for lib.rs. The same events as the plugin
// for Windows, so both use the same script.
#include <vise.h>
#include <vise/game_ui.hpp>
#include <dlfcn.h>
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <string>

extern "C" {
void fruitbridge_event(const char* name, const char* json, size_t length);
void fruitbridge_tick();
}

namespace {
const vise_host_api_v1* host;
vise_gameui_api_v1 ui;
bool old_vise{};
vise_handle_t tick_handle{};
constexpr const char* names[]{"fruitbridge.screen.open", "fruitbridge.screen.close", "fruitbridge.touch.toggle", "fruitbridge.media",
    "fruitbridge.large.toggle", "fruitbridge.pad", "fruitbridge.text", "fruitbridge.microphone"};
vise_handle_t handles[std::size(names)]{};

void VISE_CALL event(void* which, vise_str_view_t, vise_str_view_t json) {
    fruitbridge_event(static_cast<const char*>(which), json.data ? json.data : "", json.data ? json.len : 0);
}
void VISE_CALL tick(void*, double) { fruitbridge_tick(); }

bool bridge() {
    if (ui.picture_rgba) return true;
    // PengVIn loads a renamed copy of VISE: ask where the host's functions live.
    Dl_info info{};
    if (!host || !dladdr(reinterpret_cast<void*>(host->log), &info) || !info.dli_fname) return false;
    void* self = dlopen(info.dli_fname, RTLD_NOW | RTLD_NOLOAD);
    if (!self) return false;
    const auto get = reinterpret_cast<int(VISE_CALL*)(void*, uint32_t)>(dlsym(self, "vise_core_get_gameui_api"));
    vise_gameui_api_v1 api{};
    const bool answered = get && get(&api, sizeof api);
    dlclose(self);
    old_vise = !get || (answered && api.size < offsetof(vise_gameui_api_v1, picture_rgba) + sizeof api.picture_rgba);
    if (!answered || old_vise || !api.available || !api.picture_rgba) return false;
    ui = api;
    return true;
}
}

extern "C" {
// 0 not yet, 1 ready, 2 this VISE cannot take pictures.
int fruitbridge_vise() { return bridge() ? 1 : old_vise ? 2 : 0; }

int fruitbridge_picture(const char* name, uint32_t width, uint32_t height, const uint8_t* rgba, uint64_t* key) {
    return ui.picture_rgba ? int(ui.picture_rgba(ui.ctx, name, width, height, rgba, size_t(width) * height * 4, key)) : -1;
}

void fruitbridge_emit(const char* name, const char* json) {
    if (host) host->emit_event(host->ctx, {name, std::strlen(name)}, {json, std::strlen(json)}, 0);
}

void fruitbridge_log(const char* text) {
    if (host) host->log(host->ctx, VISE_LOG_INFO, {text, std::strlen(text)});
}
}

VISE_PLUGIN_ENTRY(const vise_host_api_v1* api, vise_plugin_info_v1* info) {
    if (!vise_host_compatible(api)) return VISE_ERR_ABI_MISMATCH;
    if (!info) return VISE_ERR_INVALID_ARG;
    if (host) return VISE_ERR_ALREADY_REGISTERED;
    host = api;
    info->size = sizeof *info;
    info->abi_major = VISE_ABI_MAJOR;
    info->abi_minor = VISE_ABI_MINOR;
    info->name = {"FruitBridge", 11};
    info->version = {"0.2.0", 5};
    info->author = {"ftaj", 4};
    auto status = host->register_tick(host->ctx, tick, nullptr, &tick_handle);
    for (size_t i = 0; status == VISE_OK && i < std::size(names); ++i)
        status = host->subscribe_event(host->ctx, {names[i], std::strlen(names[i])}, event, const_cast<char*>(names[i]), &handles[i]);
    if (status != VISE_OK) host = nullptr;
    return status;
}

VISE_PLUGIN_SHUTDOWN(const vise_host_api_v1*) {
    if (!host) return;
    for (auto& handle : handles) host->unsubscribe_event(host->ctx, handle);
    host->unregister_tick(host->ctx, tick_handle);
    fruitbridge_event("shutdown", "", 0);
    host = nullptr;
    ui = {};
}
