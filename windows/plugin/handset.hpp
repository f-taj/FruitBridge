// SPDX-License-Identifier: GPL-3.0-or-later
// Turns the 3D phone sideways in the character's hand.
//
// The same as pengvin/src/handset.rs, which is adapted from Pocket-iOS by FaZeBuns
// (https://github.com/FaZeBuns, revision 1da299c, src/victory-mods/phone_bridge.rs,
// GPL-3.0-or-later), itself a change to LarpCity (larpcity/larp, GPL-3.0-or-later).
// The hooked function, the rotation and its offsets come from there. Changed for
// FruitBridge in 2026-12: written in C++, the phone is found through the game's own
// reference instead of a pool search, it turns both ways, and VISE sets the hook.
#pragma once
#include <algorithm>
#include <atomic>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <string_view>
#include <vise.h>

namespace handset {
// Game build 1.0.2.1. Any other build keeps the small window.
constexpr uint32_t kTimestamp = 0x6AF783D4;
// Computes where an attached object goes: (out matrix, entity, flag) -> bool.
constexpr uint64_t kAttached = 0x04FAA1E0;
constexpr uint8_t kAttachedStart[]{0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0x10, 0x01, 0x00, 0x00, 0xC5, 0x78, 0x29, 0xA4, 0x24, 0x00, 0x01, 0x00, 0x00};
// Finds the entity behind a script reference. Address documented by VISE (MIT).
constexpr uint64_t kLookup = 0x004372D0;
constexpr uint8_t kLookupStart[]{0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38};

using Attached = uint8_t (*)(float*, uintptr_t, uint8_t);
using Lookup = uintptr_t (*)(const void*);
inline void* original{}; // Written before the hook goes live, and good until the game ends.
inline Lookup lookup{};
inline vise_handle_t hook{};
inline bool hooked{};
inline std::atomic<uintptr_t> phone{}; // The one in the player's hand. Only compared, never read through.
inline std::atomic<float> turn{}; // From -1 to 1: 1 is a quarter turn to the left.
inline std::atomic<unsigned> drawn{}; // How many times it was drawn turned.

// Rotates rows 0 (right) and 2 (up) about row 1, the way the screen faces. The
// fourth value of each row stays: the last one holds packed sector coordinates.
inline void rotate(float* m, float by) {
    for (int i = 0; i < 16; ++i)
        if (i % 4 != 3 && !std::isfinite(m[i])) return;
    const float t = std::abs(by), ease = t * t * (3 - 2 * t);
    const float angle = std::copysign(1.57079633f * ease, by), sin = std::sin(angle), cos = std::cos(angle);
    for (int i = 0; i < 3; ++i) {
        const float right = m[i], normal = m[4 + i], up = m[8 + i];
        m[i] = cos * right + sin * up;
        m[8 + i] = cos * up - sin * right;
        // Centre the wide screen and bring it in front of the thumb.
        m[12 + i] += ease * (-0.028f * right - 0.068f * normal + 0.014f * up);
    }
}

inline uint8_t attached(float* out, uintptr_t entity, uint8_t flag) {
    const auto ok = reinterpret_cast<Attached>(original)(out, entity, flag);
    if (!ok || !out || !entity || entity != phone.load(std::memory_order_relaxed)) return ok;
    if (const float now = turn.load(std::memory_order_relaxed); std::abs(now) > 0.0005f) {
        rotate(out, now);
        ++drawn;
    }
    return ok;
}

// Null: it can turn. Otherwise why not.
inline const char* install(const vise_host_api_v1* host) {
    if (hooked) return nullptr;
    vise_target_image_info_v1 image{};
    image.size = sizeof image;
    if (host->target_image(host->ctx, &image) != VISE_OK || image.coff_timestamp != kTimestamp) return "unknown game build";
    const auto start = reinterpret_cast<const uint8_t*>(image.base_address + kLookup);
    if (std::memcmp(start, kLookupStart, sizeof kLookupStart)) return "entity lookup differs";
    lookup = reinterpret_cast<Lookup>(image.base_address + kLookup);
    vise_hook_desc_v1 desc{};
    desc.size = sizeof desc;
    desc.target_rva = kAttached;
    desc.detour = reinterpret_cast<void*>(&attached);
    desc.original = &original;
    desc.expected = kAttachedStart;
    desc.expected_len = sizeof kAttachedStart;
    hooked = host->register_hook(host->ctx, &desc, &hook) == VISE_OK;
    return hooked ? nullptr : "hook refused";
}
inline void remove(const vise_host_api_v1* host) {
    phone = 0;
    turn = 0;
    if (std::exchange(hooked, false)) host->unregister_hook(host->ctx, hook);
}

// The 16 bytes of the script's reference, in hexadecimal as they lie in memory.
inline bool reference(std::string_view hex, uint8_t (&out)[16]) {
    if (hex.size() != 32) return false;
    const auto digit = [](char c) { return c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10 : -1; };
    for (int i = 0; i < 16; ++i) {
        const int high = digit(hex[i * 2]), low = digit(hex[i * 2 + 1]);
        if (high < 0 || low < 0) return false;
        out[i] = uint8_t(high << 4 | low);
    }
    return true;
}
// Remembers the phone, or forgets it. On the script thread.
inline bool track(std::string_view hex) {
    alignas(16) uint8_t bytes[16];
    phone = hooked && reference(hex, bytes) ? lookup(bytes) : 0;
    return phone != 0;
}
// One step towards `goal`, a quarter turn in 0.26 s.
inline void step(float goal, double dt) {
    const float most = float((std::min)(dt, 0.1) / 0.26);
    turn = turn + std::clamp(goal - turn, -most, most);
}
}
