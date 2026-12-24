// SPDX-License-Identifier: GPL-3.0-or-later
// Stands in for vise-menu.asi: keeps the rows of a page.
#include "../plugin/menu.hpp"
#include <string>
#include <vector>
#define EXPORT extern "C" __declspec(dllexport)
struct Item { std::string label; int value{-1}; void(VISE_CALL* act)(void*){}; void(VISE_CALL* set)(void*, int32_t){}; void* user{}; };
static std::vector<Item> items;
static int32_t open_now = 1;
static vise_status_t add(Item item, menu::Row* row) { items.push_back(std::move(item)); *row = items.size(); return VISE_OK; }
EXPORT const char* label(int i) {
    static std::string text;
    text = items[i].label + (items[i].value < 0 ? "" : " " + std::to_string(items[i].value));
    return text.c_str();
}
EXPORT void choose(int i, int value) { if (items[i].act) items[i].act(items[i].user); else items[i].set(items[i].user, items[i].value = value); }
EXPORT void close_menu() { open_now = 0; }
EXPORT const menu::Api* VISE_CALL vise_menu_get_ext_v1() {
    static menu::Api api{};
    api.size = sizeof api; api.major = 1; api.minor = 2;
    api.register_submenu = [](const char*, const char*, const char*, menu::Row* row) { *row = 99; return VISE_OK; };
    api.unregister_submenu = [](menu::Row) { return VISE_OK; };
    api.register_action = [](const char*, const char* l, const char*, void(VISE_CALL* f)(void*), void* u, menu::Row* r) { return add({l, -1, f, nullptr, u}, r); };
    api.register_toggle = [](const char*, const char* l, const char*, int32_t v, void(VISE_CALL* f)(void*, int32_t), void* u, menu::Row* r) { return add({l, v, nullptr, f, u}, r); };
    api.register_int = [](const char*, const char* l, const char*, int32_t v, int32_t, int32_t, int32_t, void(VISE_CALL* f)(void*, int32_t), void* u, menu::Row* r) { return add({l, v, nullptr, f, u}, r); };
    api.register_header = [](const char*, const char* l, menu::Row* r) { return add({l}, r); };
    api.set_int = [](menu::Row r, int32_t v) { items[r - 1].value = v; return VISE_OK; };
    api.set_toggle_state = api.set_int;
    api.set_label = [](menu::Row r, const char* l) { items[r - 1].label = l; return VISE_OK; };
    api.set_description = api.set_label;
    api.is_menu_open = [] { return open_now; };
    return &api;
}
