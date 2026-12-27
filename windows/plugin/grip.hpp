// SPDX-License-Identifier: GPL-3.0-or-later
// How the character's hand holds the 3D phone on its side.
//
// Adapted from PengVIn (GPL-3.0, commit 6e797634): crates/pengvin-runtime/src/phone/grip.rs,
// grip/hands.rs and turn.rs. The method, the addresses and the grips fitted to both
// characters come from there. Changed for FruitBridge in 2026-12: written in C++, the
// phone turns both ways, and VISE sets the hooks.
//
// The game poses a body for an upright phone. Right after that the arm that holds it is
// brought to the phone's end: the thumb on the edge above, three fingers straight behind
// and the little finger below. The game poses it anew each time, so nothing has to be undone.
#pragma once
#include <windows.h>
#include <algorithm>
#include <array>
#include <atomic>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <memory>
#include <mutex>
#include <vector>

namespace grip {
using Turn = std::array<float, 4>; // A quaternion: x, y, z, w.
using Vec = std::array<float, 3>;
struct Place { float m[4][4]; }; // Three axes, then where it is. The fourth values are the game's.

// What a grip does to a bone. `by`: it turns it on by `to` from where the game has it, and `from` is
// how the game has it while the character stands. Else it turns it to `to`, wherever it was.
struct Bend { bool by; Turn from, to; };
constexpr size_t kBent = 18, kIndex = 6; // The knuckle of the index finger among them.
struct Grip {
    std::array<Bend, kBent> bends;
    Vec phone; // Where the turned phone goes from the upright one: right, back and up, in metres.
};
// The right upper arm, from which all the others hang, the forearm and the hand; then the thumb, and
// from the knuckle on the index, middle, ring and little finger. Hashes of their names.
constexpr std::array<uint32_t, kBent> kBones{0x0295D8F8, 0xB409B89D, 0xB35ABA83, 0xD70D3104, 0xF3D56A94, 0xE1974618, 0x664F4C02, 0x48509005, 0x3F3E7DE1,
    0xF60D682C, 0xC8638CD9, 0xD9922F36, 0xBFA6810B, 0xD21B25F4, 0xFC3C7A36, 0xBD22FC68, 0x8B5518CD, 0x998A3537};
constexpr uint32_t kProp = 0x81D2D8BE; // The bone that a held object is put at.
inline constexpr Grip kJason{{{
    {true, {-0.0028f, 0.3702f, 0.5672f, 0.7357f}, {-0.0550f, -0.2014f, 0.0717f, 0.9753f}},
    {true, {-0.0241f, -0.0027f, 0.7920f, 0.6100f}, {0.2320f, -0.0161f, -0.0416f, 0.9717f}},
    {true, {0.4498f, -0.0779f, -0.0342f, 0.8891f}, {0.0432f, 0.0859f, -0.1497f, 0.9840f}},
    {false, {}, {-0.0647f, 0.0572f, 0.2884f, 0.9536f}},
    {false, {}, {0.0f, 0.0f, -0.1392f, 0.9903f}},
    {false, {}, {0.0f, 0.0f, -0.3937f, 0.9193f}},
    {false, {}, {-0.0481f, -0.1586f, -0.1867f, 0.9683f}},
    {false, {}, {0.0f, 0.0f, -0.1195f, 0.9928f}},
    {false, {}, {0.0f, 0.0f, -0.0417f, 0.9991f}},
    {false, {}, {-0.0277f, -0.0824f, -0.1971f, 0.9765f}},
    {false, {}, {0.0f, 0.0f, -0.1300f, 0.9915f}},
    {false, {}, {0.0f, 0.0f, -0.0488f, 0.9988f}},
    {false, {}, {-0.0057f, 0.0022f, -0.1034f, 0.9946f}},
    {false, {}, {0.0f, 0.0f, -0.1486f, 0.9889f}},
    {false, {}, {0.0f, 0.0f, -0.0579f, 0.9983f}},
    {false, {}, {0.0670f, -0.0847f, -0.0742f, 0.9914f}},
    {false, {}, {0.0f, 0.0f, -0.1305f, 0.9914f}},
    {false, {}, {0.0f, 0.0f, -0.0523f, 0.9986f}},
}}, {-0.0492f, -0.0069f, 0.0007f}};
inline constexpr Grip kLucia{{{
    {true, {0.0154f, 0.3762f, 0.5460f, 0.7485f}, {-0.1223f, -0.1150f, 0.0464f, 0.9847f}},
    {true, {-0.0157f, 0.0080f, 0.8173f, 0.5760f}, {-0.2988f, -0.1589f, -0.1037f, 0.9353f}},
    {true, {0.4888f, -0.0765f, -0.1462f, 0.8566f}, {-0.0125f, 0.1052f, -0.0217f, 0.9941f}},
    {false, {}, {0.0249f, 0.5193f, -0.0105f, 0.8541f}},
    {false, {}, {-0.1143f, -0.0062f, -0.0540f, 0.9920f}},
    {false, {}, {-0.2136f, -0.0378f, -0.1699f, 0.9613f}},
    {false, {}, {0.0005f, -0.0089f, 0.0612f, 0.9981f}},
    {false, {}, {0.0f, 0.0f, -0.4304f, 0.9027f}},
    {false, {}, {0.0f, 0.0f, -0.1742f, 0.9847f}},
    {false, {}, {0.0249f, 0.0761f, -0.3101f, 0.9473f}},
    {false, {}, {0.0f, 0.0f, -0.1591f, 0.9873f}},
    {false, {}, {0.0f, 0.0f, -0.1009f, 0.9949f}},
    {false, {}, {0.0107f, 0.0395f, -0.2612f, 0.9644f}},
    {false, {}, {0.0f, 0.0f, -0.4188f, 0.9081f}},
    {false, {}, {0.0f, 0.0f, -0.2359f, 0.9718f}},
    {false, {}, {0.0109f, 0.0563f, -0.1903f, 0.9801f}},
    {false, {}, {0.0f, 0.0f, -0.4592f, 0.8883f}},
    {false, {}, {0.0f, 0.0f, -0.2636f, 0.9646f}},
}}, {-0.0398f, 0.0005f, 0.0125f}};

constexpr Vec kOnHand{-0.03f, 0.0f, 0.02f}; // The same for a hand that stays as it is for an upright phone.
constexpr float kMiddle[2]{-0.0034f, 0.0115f}; // The middle of the phone's screen on its model: right and up.

// In a skeleton: how many bones, and how many of them are posed. A posed bone has a slot: its turn from
// its parent, its place there and its scale. After the slots come one more and each bone's place in the body.
constexpr size_t kCount = 0x1D4, kPosed = 0x1D8, kSlot = 48;
constexpr uint32_t kMost = 4096;
constexpr size_t kReach = 12; // The most bones from the upper arm to the phone.

// The game's functions: where one bone is from its parent, and the bone of a name.
inline void (*place_bone)(uintptr_t, uint32_t){};
inline uint8_t (*find_bone)(uintptr_t, uint32_t, int32_t*){};

struct Joint { Turn turn{0, 0, 0, 1}; Vec at{}; }; // A bone from its parent, as it begins in a slot.
static_assert(sizeof(Joint) == 28);

inline Turn times(const Turn& a, const Turn& b) { // The turn `b`, then `a`.
    return {a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]};
}
inline Turn back(const Turn& t) { return {-t[0], -t[1], -t[2], t[3]}; }
inline Vec rotated(const Turn& turn, const Vec& v) {
    const Turn t = times(times(turn, {v[0], v[1], v[2], 0}), back(turn));
    return {t[0], t[1], t[2]};
}
inline float dot(const Vec& a, const Vec& b) { return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; }
inline Vec plus(const Vec& a, const Vec& b, float share) { return {a[0] + b[0] * share, a[1] + b[1] * share, a[2] + b[2] * share}; }
inline Vec scaled(const Vec& v, float by) { return {v[0] * by, v[1] * by, v[2] * by}; }
inline Joint then(const Joint& a, const Joint& on) { return {times(a.turn, on.turn), plus(rotated(a.turn, on.at), a.at, 1)}; }
inline Joint sees(const Joint& a, const Joint& to) { return {times(back(a.turn), to.turn), rotated(back(a.turn), plus(to.at, a.at, -1))}; }
// The turn that is `share` of the way from `a` to `b`.
inline Turn between(const Turn& a, const Turn& b, float share) {
    float along{}, size{};
    for (int i = 0; i < 4; ++i) along += a[i] * b[i];
    Turn to;
    for (int i = 0; i < 4; ++i) {
        to[i] = a[i] * (1 - share) + (along < 0 ? -1.0f : 1.0f) * b[i] * share;
        size += to[i] * to[i];
    }
    size = std::sqrt(size);
    if (!std::isfinite(size) || size <= 1e-3f) return a;
    for (float& v : to) v /= size;
    return to;
}
// The shortest turn that has `a` point where `b` does.
inline Turn onto(const Vec& a, const Vec& b) {
    Turn turn{a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0], std::sqrt(dot(a, a) * dot(b, b)) + dot(a, b)};
    float size{};
    for (const float v : turn) size += v * v;
    size = std::sqrt(size);
    if (!std::isfinite(size) || size <= 1e-6f) return {0, 0, 0, 1};
    for (float& v : turn) v /= size;
    return turn;
}
// The turns of an upper arm, a forearm and a hand that have the hand at `hand`, seen from what the arm
// hangs on. The elbow is on the side it is with `turns`. A hand out of reach is as near as the arm goes.
inline std::array<Turn, 3> reached(const std::array<Joint, 3>& joints, const std::array<Turn, 3>& turns, const Joint& hand) {
    const Vec elbow = joints[1].at, wrist = joints[2].at;
    const float upper = std::sqrt(dot(elbow, elbow)), lower = std::sqrt(dot(wrist, wrist));
    const Vec way = plus(hand.at, joints[0].at, -1);
    float far_ = std::sqrt(dot(way, way));
    if (!(upper > 1e-3f && lower > 1e-3f && far_ > 1e-3f)) return turns;
    const Vec ahead = scaled(way, 1 / far_);
    far_ = (std::min)((std::max)(far_, std::abs(upper - lower) * 1.001f), (upper + lower) * 0.999f);
    // The elbow is on a circle about the way to the hand.
    const float along = (upper * upper - lower * lower + far_ * far_) / (2 * far_);
    const float aside = std::sqrt((std::max)(upper * upper - along * along, 0.0f));
    const Vec was = rotated(turns[0], elbow), side = plus(was, ahead, -dot(was, ahead));
    const float size = std::sqrt(dot(side, side));
    if (!(size >= 1e-4f)) return turns;
    const Vec to_elbow = plus(scaled(ahead, along), side, aside / size), to_hand = plus(scaled(ahead, far_), to_elbow, -1);
    const Turn first = times(onto(was, to_elbow), turns[0]);
    Turn second = times(first, turns[1]);
    second = times(onto(rotated(second, wrist), to_hand), second);
    return {first, times(back(first), second), times(back(second), hand.turn)};
}

// The arm that holds the phone.
struct Arm {
    uintptr_t skeleton{};
    const Grip* grip{}; // None: this body's arm is not as known, and stays as it is.
    std::vector<std::pair<uint32_t, int>> bones; // The upper arm and all that hangs on it, parents first, and its bend or -1.
    std::vector<uint32_t> reach; // From the upper arm to the bone the phone is at.
    int bend(uint32_t bone) const {
        for (const auto& [at, bend] : bones)
            if (at == bone) return bend;
        return -1;
    }
};
// How far an arm held the phone sideways when it was last posed, and where that took the phone's bone,
// seen from where the game had it.
struct Held { bool any{}; float share{}; Joint moved; };

inline std::mutex lock;
inline std::shared_ptr<const Arm> current; // Both under the lock.
inline Held held;
inline std::atomic<uintptr_t> skeleton{}; // Of the player's body, 0 while no phone turns in its hand.
inline std::atomic<ULONGLONG> said{}; // When that was last told.
inline std::atomic<float> amount{}; // How far the phone is on its side, 0 to 1.
inline std::atomic<unsigned> posed{}; // How many times the arm was bent.
inline std::atomic<bool> broken{}; // Something was not as known: the hand stays as it is from then on.

template <class T> bool peek(uintptr_t at, T& to) {
    __try { std::memcpy(&to, reinterpret_cast<const void*>(at), sizeof to); return true; }
    __except (EXCEPTION_EXECUTE_HANDLER) { return false; }
}
inline bool bone(uintptr_t of, uint32_t name, uint32_t& out) {
    int32_t found = -1;
    __try { if (!find_bone(of, name, &found)) return false; }
    __except (EXCEPTION_EXECUTE_HANDLER) { return false; }
    out = uint32_t(found);
    return found >= 0;
}
inline uintptr_t table(uintptr_t buffer, uint32_t slots) { return buffer + (2 * size_t(slots) + 1) * kSlot; }

// Looks at a skeleton for the first time. Without a grip when it is not laid out as known.
inline std::shared_ptr<const Arm> look(uintptr_t of) {
    auto found = std::make_shared<Arm>();
    found->skeleton = of;
    std::array<uint32_t, kBent> bent{};
    for (size_t i = 0; i < kBent; ++i)
        if (!bone(of, kBones[i], bent[i])) return found;
    uint32_t prop{}, count{}, slots{};
    uintptr_t buffer{};
    if (!bone(of, kProp, prop) || !peek(of + kCount, count) || !peek(of + kPosed, slots) || !peek(of, buffer) || !buffer ||
        count > kMost || slots > kMost || prop >= count) return found;
    const auto at = table(buffer, slots); // A slot for each bone, then its parent.
    std::vector<int16_t> parents(count);
    for (uint32_t i = 0; i < count; ++i)
        if (!peek(at + (size_t(count) + i) * 2, parents[i])) return found;
    int16_t slot{};
    Joint knuckle;
    if (bent[kIndex] >= count || !peek(at + size_t(bent[kIndex]) * 2, slot) || slot < 0 || uint32_t(slot) >= slots ||
        !peek(buffer + size_t(slot) * kSlot, knuckle)) return found;
    // Which hand it is: 0.073 m on Jason's and 0.061 on Lucia's.
    const Grip* grip = std::sqrt(dot(knuckle.at, knuckle.at)) > 0.067f ? &kJason : &kLucia;
    std::vector<bool> hangs(count);
    for (uint32_t i = 0; i < count; ++i) {
        if (i != bent[0] && (parents[i] < 0 || uint32_t(parents[i]) >= count || !hangs[parents[i]])) continue;
        hangs[i] = true;
        const auto bend = std::find(bent.begin(), bent.end(), i);
        found->bones.emplace_back(i, bend == bent.end() ? -1 : int(bend - bent.begin()));
    }
    for (const uint32_t one : bent)
        if (one >= count || !hangs[one]) return found;
    if (!hangs[prop]) return found;
    for (uint32_t one = prop;; one = uint32_t(parents[one])) {
        found->reach.push_back(one);
        if (one == bent[0]) break;
        if (found->reach.size() >= kReach) return found;
    }
    std::reverse(found->reach.begin(), found->reach.end());
    // The arm itself comes first: only those three are bent on from where the game has them.
    if (found->reach.size() < 4) return found;
    for (int i = 0; i < 3; ++i)
        if (found->reach[i] != bent[i]) return found;
    found->grip = grip;
    return found;
}

// The player's body holds a phone that turns, or no body does (0). False: its arm is not known. On the script thread.
inline bool hold(uintptr_t of) {
    if (!of || broken) {
        skeleton = 0;
        if (std::lock_guard guard(lock); true) { current.reset(); held = {}; } // The next body may be another one.
        return !of;
    }
    std::shared_ptr<const Arm> now;
    if (std::lock_guard guard(lock); true) now = current;
    if (!now || now->skeleton != of) {
        now = look(of);
        std::lock_guard guard(lock);
        current = now;
        held = {};
    }
    said = GetTickCount64();
    skeleton = of;
    return now->grip != nullptr;
}

// How far the game itself has the phone on its side, as it does for its camera, from 0 to 1. It tilts
// an upright phone by up to 8 degrees, and has one on its side at 75.
inline float sideways(const Turn& bone) {
    const float up = std::clamp(rotated(bone, {1, 0, 0})[2], -1.0f, 1.0f);
    return std::clamp((std::asin(up) * 57.2957795f - 15) / 55, 0.0f, 1.0f);
}

// Bends the arm to hold the phone `by` of the way on its side, or by what the game leaves of that. Only
// what is in it and in the skeleton is touched, on the thread that has just posed that one.
inline Held bend(const Arm& arm, float by) {
    if (!(by > 0) || !arm.grip) return {};
    uintptr_t buffer;
    uint32_t count, slots;
    std::memcpy(&buffer, reinterpret_cast<const void*>(arm.skeleton), sizeof buffer);
    std::memcpy(&count, reinterpret_cast<const void*>(arm.skeleton + kCount), sizeof count);
    std::memcpy(&slots, reinterpret_cast<const void*>(arm.skeleton + kPosed), sizeof slots);
    if (!buffer || count > kMost || slots > kMost) return {};
    const auto slot = [&](uint32_t bone) -> Joint* {
        if (bone >= count) return nullptr;
        const int16_t at = reinterpret_cast<const int16_t*>(table(buffer, slots))[bone];
        return at >= 0 && uint32_t(at) < slots ? reinterpret_cast<Joint*>(buffer + size_t(at) * kSlot) : nullptr;
    };
    std::array<Joint, kReach> joints;
    const size_t length = arm.reach.size();
    for (size_t i = 0; i < length; ++i) {
        const Joint* at = slot(arm.reach[i]);
        if (!at) return {};
        joints[i] = *at;
    }
    const auto* in_body = reinterpret_cast<const Joint*>(reinterpret_cast<uintptr_t>(slot(arm.reach.back())) + (size_t(slots) + 1) * kSlot);
    by *= 1 - sideways(in_body->turn);
    if (!(by > 0)) return {true, 0, {}};
    const Turn none{0, 0, 0, 1};
    // Where the phone's bone goes from the arm's first, when a body that does not sway is bent: so the
    // phone keeps its place in the hand however the game moves that.
    const auto reach = [&](float share) {
        Joint on;
        for (size_t i = 0; i < length; ++i) {
            Joint at = joints[i];
            if (const int b = arm.bend(arm.reach[i]); b >= 0 && arm.grip->bends[b].by)
                at.turn = times(arm.grip->bends[b].from, between(none, arm.grip->bends[b].to, share));
            on = then(on, at);
        }
        return on;
    };
    const Joint moved = sees(reach(0), reach(by));
    const std::array<Joint, 3> three{joints[0], joints[1], joints[2]};
    std::array<Turn, 3> turns;
    for (int i = 0; i < 3; ++i) turns[i] = times(three[i].turn, between(none, arm.grip->bends[i].to, by));
    Joint on;
    for (size_t i = 3; i < length; ++i) on = then(on, joints[i]);
    const Joint usual = then(then(then(three[0], three[1]), three[2]), on);
    turns = reached(three, turns, then(then(usual, moved), sees(on, {})));
    for (const auto& [bone, b] : arm.bones) {
        if (Joint* at = slot(bone); at && b >= 0) at->turn = b < 3 ? turns[b] : between(at->turn, arm.grip->bends[b].to, by);
        place_bone(arm.skeleton, bone);
    }
    return {true, by, moved};
}
inline bool guarded(const Arm& arm, float by, Held& out) {
    __try { out = bend(arm, by); return true; }
    __except (EXCEPTION_EXECUTE_HANDLER) { return false; }
}

// Right after the game has posed a body.
inline void after(uintptr_t of) {
    if (!of || of != skeleton.load(std::memory_order_acquire) || broken) return;
    std::shared_ptr<const Arm> now;
    if (std::lock_guard guard(lock); true) now = current;
    if (!now || now->skeleton != of) return;
    Held result;
    // Told each frame. Later that body may be gone.
    if (GetTickCount64() - said < 250 && !guarded(*now, amount, result)) {
        broken = true;
        result = {};
    }
    if (result.any) ++posed;
    std::lock_guard guard(lock);
    if (current == now) held = result;
}

// `at` in the space of the phone, when that is turned by `share` of a quarter to the left (or right) and goes `to`.
inline Place turned(const Place& at, float share, bool right, const Vec& to) {
    const float angle = share * 1.57079633f * (right ? -1 : 1), sin = std::sin(angle), cos = std::cos(angle);
    Place out = at;
    out.m[3][0] -= kMiddle[0] + to[0] * share;
    out.m[3][1] -= to[1] * share;
    out.m[3][2] -= kMiddle[1] + to[2] * share;
    for (auto& row : out.m) {
        const float x = row[0], z = row[2];
        row[0] = cos * x + sin * z;
        row[2] = cos * z - sin * x;
    }
    out.m[3][0] += kMiddle[0];
    out.m[3][2] += kMiddle[1];
    return out;
}

// Where the phone is held, once it is turned: by the arm as it was last bent, or by a hand that stays.
inline Place answer(const Place& at, float share, bool right) {
    Held now;
    const Grip* grip{};
    if (std::lock_guard guard(lock); true) {
        now = held;
        if (current) grip = current->grip;
    }
    if (!now.any || !grip) return turned(at, share, right, kOnHand);
    const auto out = [&](const Vec& v) {
        Vec sum{};
        for (int axis = 0; axis < 3; ++axis)
            for (int i = 0; i < 3; ++i) sum[i] += v[axis] * at.m[axis][i];
        return sum;
    };
    Place to = at;
    for (int axis = 0; axis < 3; ++axis) {
        Vec one{};
        one[axis] = 1;
        const Vec row = out(rotated(now.moved.turn, one));
        std::copy(row.begin(), row.end(), to.m[axis]);
    }
    const Vec by = out(now.moved.at);
    for (int i = 0; i < 3; ++i) to.m[3][i] += by[i];
    return turned(to, now.share, right, grip->phone);
}
}
