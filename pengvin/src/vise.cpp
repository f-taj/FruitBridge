// SPDX-License-Identifier: GPL-3.0-or-later
// FruitBridge for PengVIn. Copyright (c) 2026 ftaj.
// VISE's C++ side, as plain functions for lib.rs. The same events as the plugin
// for Windows, so both use the same script.
#include <vise.h>
#include <cstddef>
#include <cstring>
#include <iterator>

namespace {
const vise_host_api_v1* host;
// Given by lib.rs, so that the library shows no names but PengVIn's.
void (*told)(const char* name, const char* json, size_t length);
void (*ticked)();
vise_handle_t tick_handle{};
constexpr const char* names[]{"fruitbridge.screen.open", "fruitbridge.screen.close", "fruitbridge.touch.toggle", "fruitbridge.media",
    "fruitbridge.large.toggle", "fruitbridge.pad", "fruitbridge.text", "fruitbridge.microphone", "fruitbridge.place",
    "fruitbridge.turn", "fruitbridge.handset", "fruitbridge.around", "fruitbridge.paused", "fruitbridge.tile",
    "fruitbridge.microphones", "fruitbridge.microphone.pick", "fruitbridge.answer", "fruitbridge.pair"};
vise_handle_t handles[std::size(names)]{};

void VISE_CALL event(void* which, vise_str_view_t, vise_str_view_t json) {
    told(static_cast<const char*>(which), json.data ? json.data : "", json.data ? json.len : 0);
}
void VISE_CALL tick(void*, double) { ticked(); }
}

extern "C" {
void fruitbridge_join(decltype(told) event, decltype(ticked) tick) {
    told = event;
    ticked = tick;
}
void fruitbridge_emit(const char* name, const char* json) {
    if (host) host->emit_event(host->ctx, {name, std::strlen(name)}, {json, std::strlen(json)}, 0);
}
}

VISE_PLUGIN_ENTRY(const vise_host_api_v1* api, vise_plugin_info_v1* info) {
    if (!vise_host_compatible(api)) return VISE_ERR_ABI_MISMATCH;
    if (!info || !told || !ticked) return VISE_ERR_INVALID_ARG;
    if (host) return VISE_ERR_ALREADY_REGISTERED;
    host = api;
    info->size = sizeof *info;
    info->abi_major = VISE_ABI_MAJOR;
    info->abi_minor = VISE_ABI_MINOR;
    info->name = {"FruitBridge", 11};
    info->version = {"0.3.2", 5};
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
    told("shutdown", "", 0);
    host = nullptr;
}
