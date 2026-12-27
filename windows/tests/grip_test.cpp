// SPDX-License-Identifier: GPL-3.0-or-later
// Bends the arms of made-up skeletons. With a file's name it also writes what came out,
// to compare with PengVIn's own code.
#include "../plugin/handset.hpp"
#include <cstdio>
#include <vector>
static int failed;
static void check(bool ok, const char* what) { printf("%s %s\n", ok ? "ok  " : "FAIL", what); failed += !ok; }
static uint32_t seed = 1;
static float chance() { seed = seed * 1664525u + 1013904223u; return float(seed >> 8) / 8388608.0f - 1.0f; } // -1 to 1.
// A root, the 18 bones, one between that the grip does not know, the phone's, and one of the left hand.
constexpr uint32_t kAll = 22, kSlots = 24;
struct Body {
    alignas(16) uint8_t skeleton[0x200]{};
    alignas(16) uint8_t buffer[(2 * kSlots + 1) * grip::kSlot + kAll * 4 + 64]{};
    grip::Joint* slot(int bone) { return reinterpret_cast<grip::Joint*>(buffer + (bone + 2) * grip::kSlot); }
};
static std::vector<uint32_t> placed;
static uint8_t find(uintptr_t, uint32_t name, int32_t* out) {
    for (int i = 0; i < 18; ++i) if (grip::kBones[i] == name) { *out = i + 1; return 1; }
    if (name == grip::kProp) { *out = 20; return 1; }
    return 0;
}
static void fill(Body& body, bool jason, float tilt) {
    const auto put = [](void* at, auto v) { memcpy(at, &v, sizeof v); };
    put(body.skeleton, reinterpret_cast<uintptr_t>(body.buffer)); put(body.skeleton + grip::kCount, kAll); put(body.skeleton + grip::kPosed, kSlots);
    auto* table = reinterpret_cast<int16_t*>(grip::table(reinterpret_cast<uintptr_t>(body.buffer), kSlots));
    const int16_t parents[kAll]{-1, 0, 1, 2, 3, 4, 5, 3, 7, 8, 3, 10, 11, 3, 13, 14, 3, 16, 17, 3, 19, 0};
    for (uint32_t i = 0; i < kAll; ++i) {
        table[i] = int16_t(i + 2); table[kAll + i] = parents[i];
        grip::Turn t{chance(), chance(), chance(), chance() + 1.5f};
        const float n = std::sqrt(t[0] * t[0] + t[1] * t[1] + t[2] * t[2] + t[3] * t[3]);
        for (float& v : t) v /= n;
        *body.slot(i) = {t, {.25f + .05f * chance(), .02f * chance(), .02f * chance()}};
    }
    body.slot(7)->at = {jason ? .073f : .061f, 0, 0};
    const float half = tilt / 2 / 57.2957795f; // The phone's bone in the body, tilted by so much.
    *reinterpret_cast<grip::Joint*>(reinterpret_cast<uint8_t*>(body.slot(20)) + (kSlots + 1) * grip::kSlot) = {{0, -std::sin(half), 0, std::cos(half)}, {}};
}
static bool alike(float a, float b, float by = 1e-4f) { return std::abs(a - b) < by; }
int main(int argc, char** argv) {
    grip::find_bone = find;
    grip::place_bone = [](uintptr_t, uint32_t bone) { placed.push_back(bone); };
    FILE* out{};
    if (argc > 1) fopen_s(&out, argv[1], "w");
    bool same = true, whole = true, unit = true;
    for (int n = 0; n < 200; ++n) {
        static Body body;
        fill(body, n % 2 == 0, n % 5 == 4 ? 40.0f : n % 5 == 3 ? 80.0f : 3.0f);
        const auto before = body;
        const auto of = reinterpret_cast<uintptr_t>(body.skeleton);
        grip::hold(0);
        whole &= grip::hold(of) && grip::current->grip == (n % 2 ? &grip::kLucia : &grip::kJason) && grip::current->bones.size() == 20;
        grip::amount = n % 4 == 0 ? 1.0f : (chance() + 1) / 2;
        placed.clear();
        grip::after(of);
        same &= !memcmp(body.slot(0), before.buffer + 2 * grip::kSlot, grip::kSlot) && !memcmp(body.slot(21), before.buffer + 23 * grip::kSlot, grip::kSlot);
        for (int i = 1; i <= 20; ++i) { float s{}; for (const float v : body.slot(i)->turn) s += v * v; unit &= alike(s, 1, 2e-3f); }
        grip::Place at{{{1, 0, 0, 7}, {0, 1, 0, 8}, {0, 0, 1, 9}, {chance() / 10, chance() / 10, chance() / 10, 5}}};
        at = grip::answer(at, grip::amount, false);
        if (out) {
            fprintf(out, "%zu", placed.size());
            for (int i = 0; i < int(kAll); ++i) for (const float v : body.slot(i)->turn) fprintf(out, " %.6f", v);
            for (const auto& row : at.m) for (const float v : row) fprintf(out, " %.6f", v);
            fprintf(out, "\n");
        }
    }
    if (out) fclose(out);
    check(whole, "knows both hands and all that hangs on the arm");
    check(same, "the rest of the body stays as it is");
    check(unit, "every turn stays one");
    static Body body;
    fill(body, true, 0);
    const auto before = body;
    const auto of = reinterpret_cast<uintptr_t>(body.skeleton);
    grip::hold(of); grip::amount = 0; grip::after(of);
    check(!memcmp(&before, &body, sizeof body), "an upright phone changes nothing");
    grip::amount = 1; grip::after(of + 1); grip::said = GetTickCount64() - 1000; grip::after(of);
    check(!memcmp(&before, &body, sizeof body), "nor another body, nor one that was not told for a while");
    grip::Place at{{{1, 0, 0, 7}, {0, 1, 0, 8}, {0, 0, 1, 9}, {0, 0, 0, 5}}};
    const auto left = grip::answer(at, 1, false), right = grip::answer(at, 1, true);
    check(alike(left.m[0][2], -1) && alike(left.m[2][0], 1) && alike(right.m[0][2], 1) && alike(right.m[2][0], -1) && left.m[0][3] == 7 && left.m[3][3] == 5, "the phone turns both ways, and the game's own numbers stay");
    check(alike(left.m[3][0], -.0034f + (.0034f + .03f) * 0 + (-.0115f - .02f)) && alike(left.m[3][1], 0), "about the middle of its screen");
    // One that is laid out in another way, and one that is not there.
    const uint32_t many = 100000;
    memcpy(body.skeleton + grip::kCount, &many, 4);
    grip::hold(0);
    check(!grip::hold(of), "an unknown skeleton is left alone");
    check(!grip::hold(0x10), "nothing happens with a wrong address");
    grip::hold(0);
    fill(body, true, 0); grip::hold(of); grip::amount = 1;
    grip::place_bone = [](uintptr_t, uint32_t) { *reinterpret_cast<volatile int*>(8) = 1; };
    grip::after(of);
    check(grip::broken && !grip::hold(of), "after a fault in the game's function the hand is left alone");
    return failed;
}
