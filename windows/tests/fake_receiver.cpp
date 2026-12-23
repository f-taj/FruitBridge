// SPDX-License-Identifier: GPL-3.0-or-later
// Stands in for the phone receiver. The first run dies without cleaning up.
#include <windows.h>
#include <cstdio>
#include <cwchar>
int wmain(int argc, wchar_t** argv) {
    if (argc < 3 || wcscmp(argv[1], L"--managed")) return 2;
    wchar_t name[64];
    swprintf(name, 64, L"Local\\FruitBridge_Stop_%ls", argv[2]);
    HANDLE stop = OpenEventW(SYNCHRONIZE, FALSE, name);
    if (!stop) return 3;
    const bool again = GetFileAttributesW(L"ran-once") != INVALID_FILE_ATTRIBUTES;
    HANDLE file = CreateFileMappingW(INVALID_HANDLE_VALUE, nullptr, PAGE_READWRITE, 0, 64 + 464 * 1024 * 4, L"Local\\FruitBridge_FB_v2");
    if (!file || GetLastError() == ERROR_ALREADY_EXISTS) { puts("mapping still held"); return 4; }
    HANDLE mutex = CreateMutexW(nullptr, FALSE, L"Local\\FruitBridge_FB_Mutex");
    auto* view = static_cast<DWORD*>(MapViewOfFile(file, FILE_MAP_WRITE, 0, 0, 0));
    printf("run %d\n", again); fflush(stdout);
    for (DWORD n = 1; WaitForSingleObject(stop, 33) == WAIT_TIMEOUT; ++n) {
        WaitForSingleObject(mutex, INFINITE);
        for (int i = 0; i < 464 * 1024; ++i) view[16 + i] = again ? 0xFF0000FF : 0xFFFF0000; // Blue, then red.
        view[1] = 464; view[2] = 1024; view[3] = n; view[0] = 0x56504846;
        ReleaseMutex(mutex);
        if (!again && n == 60) { fclose(_wfopen(L"ran-once", L"w")); TerminateProcess(GetCurrentProcess(), 9); }
    }
    puts("stopped"); fflush(stdout);
    return 0;
}
