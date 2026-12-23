// Asks the system for the address of a host, in a thread of its own: the answer can take seconds. No decision is taken
// here, except that an IPv4 address goes first, because hosts listen on IPv4.
#ifdef _WIN32
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#else
// Without it, glibc hides the resolver from strict C.
#define _DEFAULT_SOURCE
#include <netdb.h>
#include <netinet/in.h>
#include <pthread.h>
#include <sys/socket.h>
#endif
#include <stdatomic.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

enum { WAITING = 0, UNKNOWN = 1, FOUND_V4 = 4, FOUND_V6 = 6 };

typedef struct {
    atomic_int holders; // The thread and the game. The last one to leave frees the question.
    atomic_int answer;
    uint8_t address[16];
    char name[];
} Question;

void names_stop(Question *q) {
    if (atomic_fetch_sub(&q->holders, 1) == 1) free(q);
}

static int look_up(Question *q) {
    struct addrinfo hints = {.ai_family = AF_UNSPEC, .ai_socktype = SOCK_DGRAM};
    struct addrinfo *list = NULL;
    if (getaddrinfo(q->name, NULL, &hints, &list) != 0) return UNKNOWN;
    int answer = UNKNOWN;
    for (struct addrinfo *info = list; info && answer != FOUND_V4; info = info->ai_next) {
        if (info->ai_family == AF_INET) {
            memcpy(q->address, &((struct sockaddr_in *)info->ai_addr)->sin_addr, 4);
            answer = FOUND_V4;
        } else if (info->ai_family == AF_INET6 && answer == UNKNOWN) {
            memcpy(q->address, &((struct sockaddr_in6 *)info->ai_addr)->sin6_addr, 16);
            answer = FOUND_V6;
        }
    }
    freeaddrinfo(list);
    return answer;
}

static void answer(Question *q) {
    atomic_store_explicit(&q->answer, look_up(q), memory_order_release);
    names_stop(q);
}

#ifdef _WIN32
static DWORD WINAPI run(void *q) {
    WSADATA data;
    bool started = WSAStartup(MAKEWORD(2, 2), &data) == 0;
    answer(q);
    if (started) WSACleanup();
    return 0;
}

static bool start(Question *q) {
    HANDLE thread = CreateThread(NULL, 0, run, q, 0, NULL);
    if (thread) CloseHandle(thread);
    return thread != NULL;
}
#else
static void *run(void *q) {
    answer(q);
    return NULL;
}

static bool start(Question *q) {
    pthread_t thread;
    if (pthread_create(&thread, NULL, run, q) != 0) return false;
    pthread_detach(thread);
    return true;
}
#endif

// NULL when the system has no memory or no thread left.
Question *names_start(const uint8_t *name, size_t length) {
    // One zeroed byte more ends the name.
    Question *q = calloc(1, sizeof(Question) + length + 1);
    if (!q) return NULL;
    memcpy(q->name, name, length);
    atomic_store(&q->holders, 2);
    if (start(q)) return q;
    free(q);
    return NULL;
}

// `out` has 16 bytes: an IPv4 address fills the first four.
int32_t names_poll(Question *q, uint8_t *out, size_t room) {
    int answer = atomic_load_explicit(&q->answer, memory_order_acquire);
    if (answer >= FOUND_V4) memcpy(out, q->address, room < 16 ? room : 16);
    return answer;
}
