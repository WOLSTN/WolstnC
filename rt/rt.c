#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#ifdef _WIN32
#include <windows.h>
#endif

typedef struct {
    char* data;
    uint64_t len;
} WolstnString;

void wolstn_rt_console_log(WolstnString str) {
#ifdef _WIN32
    WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), str.data, (DWORD)str.len, NULL, NULL);
    WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), "\n", 1, NULL, NULL);
#else
    write(STDOUT_FILENO, str.data, str.len);
    write(STDOUT_FILENO, "\n", 1);
#endif
}

void* wolstn_rt_alloc(uint64_t size) {
    return malloc((size_t)size);
}

void wolstn_rt_free(void* ptr) {
    free(ptr);
}

void wolstn_rt_panic(const char* msg) {
    fprintf(stderr, "panic: %s\n", msg);
    abort();
}

int64_t wolstn_rt_main_wrapper(int64_t (*main_fn)(void)) {
    return main_fn();
}
