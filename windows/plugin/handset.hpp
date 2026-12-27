// SPDX-License-Identifier: GPL-3.0-or-later
// Turns the 3D phone sideways in the character's hand.
//
// The turn is adapted from PengVIn (GPL-3.0, commit 6e797634,
// crates/pengvin-runtime/src/phone/turn.rs), as is the hand: see grip.hpp. The first
// version, as in pengvin/src/handset.rs, came from Pocket-iOS by FaZeBuns
// (https://github.com/FaZeBuns, revision 1da299c, src/victory-mods/phone_bridge.rs,
// GPL-3.0-or-later), itself a change to LarpCity (larpcity/larp, GPL-3.0-or-later).
// Changed for FruitBridge in 2026-12: written in C++, the phone is found through the
// game's own reference, it turns both ways, and VISE sets the hooks.
#pragma once
#include <algorithm>
#include <atomic>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <string_view>
#include <utility>
#include <intrin.h>
#include <vise.h>
#include "grip.hpp"

namespace handset {
// Game build 1.0.2.1. Any other build keeps the small window.
constexpr uint32_t kTimestamp = 0x6AF783D4;
// Where an object is held, in its own space: (out place, entity, how its bones are read) -> bool.
constexpr uint64_t kHeldAt = 0x04FAA640;
constexpr uint8_t kHeldAtStart[]{0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x70, 0x48, 0x89, 0xCE, 0x8B, 0x8A, 0x9C, 0x00, 0x00, 0x00};
// Poses a body: (skeleton, clip, moves). And where the game's job that does it for drawing goes on after it.
constexpr uint64_t kPose = 0x04DA5740, kPosedFrom = 0x048AB43B;
constexpr uint8_t kPoseStart[]{0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xEC, 0x28, 0x01, 0x00, 0x00};
// Works out where one bone is, and finds the bone of a name.
constexpr uint64_t kPlaceBone = 0x04DA4E20, kFindBone = 0x000746E0;
constexpr uint8_t kPlaceBoneStart[]{0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xD8, 0x00, 0x00, 0x00};
constexpr uint8_t kFindBoneStart[]{0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x38};
constexpr size_t kSkeletonOf = 0xA8; // Where an entity's class gives its skeleton.
// Finds the entity behind a script reference. Address documented by VISE (MIT).
constexpr uint64_t kLookup = 0x004372D0;
constexpr uint8_t kLookupStart[]{0x41, 0x57, 0x41, 0x56, 0x41, 0x54, 0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x38};

using HeldAt = uint8_t (*)(grip::Place*, uintptr_t, uint8_t);
using Pose = void (*)(uintptr_t, uintptr_t, uintptr_t);
using Lookup = uintptr_t (*)(const void*);
inline void *original{}, *pose_original{}; // Written before the hooks go live, and good until the game ends.
inline uint64_t base{}, size{};
inline Lookup lookup{};
inline vise_handle_t hook{}, pose_hook{};
inline bool hooked{}, posing{}; // The phone turns, and the hand goes with it.
alignas(16) inline uint8_t body[16]{}; // The script's reference of the player's body.
inline bool has_body{};
inline std::atomic<uintptr_t> phone{}; // The one in the player's hand. Only compared, never read through.
inline std::atomic<float> turn{}; // From -1 to 1: 1 is a quarter turn to the left.
inline std::atomic<unsigned> drawn{}; // How many times it was held turned.
inline float eased(float by) { const float t = std::abs(by); return t * t * (3 - 2 * t); }

// Answers where the phone is held as if it were turned about the middle of its screen.
// Nothing of the game's is written, so an upright phone is as the game has it.
inline uint8_t held(grip::Place* out, uintptr_t entity, uint8_t how) {
    const auto ok = reinterpret_cast<HeldAt>(original)(out, entity, how);
    if (!ok || !out || !entity || entity != phone.load(std::memory_order_relaxed)) return ok;
    const float now = turn.load(std::memory_order_relaxed);
    if (std::abs(now) <= 0.0005f) return ok;
    grip::Place at;
    std::memcpy(&at, out, sizeof at);
    for (const auto& row : at.m)
        for (int i = 0; i < 3; ++i)
            if (!std::isfinite(row[i])) return ok;
    at = grip::answer(at, eased(now), now < 0);
    std::memcpy(out, &at, sizeof at);
    ++drawn;
    return ok;
}
inline void posed(uintptr_t skeleton, uintptr_t clip, uintptr_t moves) {
    const auto from = reinterpret_cast<uint64_t>(_ReturnAddress());
    reinterpret_cast<Pose>(pose_original)(skeleton, clip, moves);
    // Others work out a pose with it too. This is the one that a body is drawn with.
    if (from == base + kPosedFrom) grip::after(skeleton);
}

// Null: it can turn. Otherwise why not.
inline const char* install(const vise_host_api_v1* host) {
    if (hooked) return nullptr;
    vise_target_image_info_v1 image{};
    image.size = sizeof image;
    if (host->target_image(host->ctx, &image) != VISE_OK || image.coff_timestamp != kTimestamp) return "unknown game build";
    base = image.base_address;
    size = image.image_size;
    const auto start = reinterpret_cast<const uint8_t*>(image.base_address + kLookup);
    if (std::memcmp(start, kLookupStart, sizeof kLookupStart)) return "entity lookup differs";
    lookup = reinterpret_cast<Lookup>(image.base_address + kLookup);
    vise_hook_desc_v1 desc{};
    desc.size = sizeof desc;
    desc.target_rva = kHeldAt;
    desc.detour = reinterpret_cast<void*>(&held);
    desc.original = &original;
    desc.expected = kHeldAtStart;
    desc.expected_len = sizeof kHeldAtStart;
    hooked = host->register_hook(host->ctx, &desc, &hook) == VISE_OK;
    return hooked ? nullptr : "hook refused";
}
// The same for the hand. Without it the phone turns all the same.
inline const char* install_hand(const vise_host_api_v1* host) {
    if (posing) return nullptr;
    if (!hooked) return "the phone does not turn";
    if (std::memcmp(reinterpret_cast<const void*>(base + kPlaceBone), kPlaceBoneStart, sizeof kPlaceBoneStart) ||
        std::memcmp(reinterpret_cast<const void*>(base + kFindBone), kFindBoneStart, sizeof kFindBoneStart) ||
        *reinterpret_cast<const uint8_t*>(base + kPosedFrom - 5) != 0xE8) return "its bones are not as known";
    grip::place_bone = reinterpret_cast<decltype(grip::place_bone)>(base + kPlaceBone);
    grip::find_bone = reinterpret_cast<decltype(grip::find_bone)>(base + kFindBone);
    vise_hook_desc_v1 desc{};
    desc.size = sizeof desc;
    desc.target_rva = kPose;
    desc.detour = reinterpret_cast<void*>(&posed);
    desc.original = &pose_original;
    desc.expected = kPoseStart;
    desc.expected_len = sizeof kPoseStart;
    posing = host->register_hook(host->ctx, &desc, &pose_hook) == VISE_OK;
    return posing ? nullptr : "hook refused";
}
// False: the game is inside one of them, and this module has to stay loaded.
inline bool remove(const vise_host_api_v1* host) {
    phone = 0;
    turn = 0;
    grip::hold(0);
    const auto out = [&](bool& in, vise_handle_t& which) {
        if (!std::exchange(in, false)) return true;
        for (int tries = 0; tries < 50; ++tries, Sleep(2))
            if (host->unregister_hook(host->ctx, which) == VISE_OK) return true;
        return false;
    };
    const bool hand = out(posing, pose_hook);
    return out(hooked, hook) && hand;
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
inline bool track_body(std::string_view hex) { return has_body = reference(hex, body); }
// The skeleton of the player's body as the game gives it now, or 0.
inline uintptr_t skeleton() {
    __try {
        const uintptr_t entity = lookup(body);
        if (!entity) return 0;
        const auto get = *reinterpret_cast<const uintptr_t*>(*reinterpret_cast<const uintptr_t*>(entity) + kSkeletonOf);
        return get - base < size ? reinterpret_cast<uintptr_t (*)(uintptr_t)>(get)(entity) : 0;
    } __except (EXCEPTION_EXECUTE_HANDLER) { return 0; }
}
// One step towards `goal`, a quarter turn in 0.28 s. The hand goes along, if it may. False: this body's hand cannot.
inline bool step(float goal, double dt, bool hand) {
    const float most = float((std::min)(dt, 0.1) / 0.28);
    turn = turn + std::clamp(goal - turn, -most, most);
    const bool turns = turn != 0.0f || goal != 0.0f;
    grip::amount = eased(turn);
    const uintptr_t of = turns && hand && posing && has_body && phone ? skeleton() : 0;
    return grip::hold(of);
}
}
