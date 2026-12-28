// SPDX-License-Identifier: MIT
// Everything the server needs from the operating system: Windows and Linux.
#pragma once
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <windows.h>
#else
#include <arpa/inet.h>
#include <cerrno>
#include <csignal>
#include <fcntl.h>
#include <netinet/in.h>
#include <poll.h>
#include <sys/file.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <unistd.h>
#endif
#include <atomic>
#include <chrono>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <ctime>
#include <filesystem>
#include <string>
#include <system_error>
#include <thread>

namespace platform {
inline std::tm local_time(std::time_t t) {
    std::tm out{};
#ifdef _WIN32
    localtime_s(&out,&t);
#else
    localtime_r(&t,&out);
#endif
    return out;
}
inline std::tm utc_time(std::time_t t) {
    std::tm out{};
#ifdef _WIN32
    gmtime_s(&out,&t);
#else
    gmtime_r(&t,&out);
#endif
    return out;
}
struct Now { std::tm date{}; int ms=0; };
inline Now now(bool utc) {
    const auto ms=std::chrono::duration_cast<std::chrono::milliseconds>(
        std::chrono::system_clock::now().time_since_epoch()).count();
    return {utc?utc_time(std::time_t(ms/1000)):local_time(std::time_t(ms/1000)),int(ms%1000)};
}
inline unsigned long long ticks_ms() {
    return static_cast<unsigned long long>(std::chrono::duration_cast<std::chrono::milliseconds>(
        std::chrono::steady_clock::now().time_since_epoch()).count());
}
inline void sleep_ms(unsigned long long ms) { std::this_thread::sleep_for(std::chrono::milliseconds(ms)); }

inline unsigned long process_id() {
#ifdef _WIN32
    return GetCurrentProcessId();
#else
    return static_cast<unsigned long>(getpid());
#endif
}
inline std::filesystem::path executable() {
#ifdef _WIN32
    static wchar_t path[32768];
    GetModuleFileNameW(nullptr,path,32768);
    return path;
#else
    std::error_code error;
    return std::filesystem::read_symlink("/proc/self/exe",error);
#endif
}
/// The folder that holds the installed Growtopia and our own GrowtopiaRewrite. Empty if unknown.
inline std::filesystem::path app_data() {
#ifdef _WIN32
    if(const auto* local=std::getenv("LOCALAPPDATA")) return local;
#else
    // The same rule as the client's: an absolute XDG_DATA_HOME, else ~/.local/share.
    if(const auto* data=std::getenv("XDG_DATA_HOME"); data && *data=='/') return data;
    if(const auto* home=std::getenv("HOME"); home && *home) return std::filesystem::path(home)/".local/share";
#endif
    return {};
}

/// Puts `from` in the place of `to` in one step, on disk before it returns.
inline void replace_file(const std::filesystem::path& from,const std::filesystem::path& to) {
#ifdef _WIN32
    if(!MoveFileExW(from.c_str(),to.c_str(),MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH))
        throw std::system_error(int(GetLastError()),std::system_category(),"replace file");
#else
    const auto flush=[](const std::filesystem::path& path,int flags) {
        const int fd=::open(path.c_str(),flags|O_CLOEXEC);
        if(fd<0) throw std::system_error(errno,std::system_category(),"open for flush");
        const int failed=::fsync(fd)?errno:0;
        ::close(fd);
        if(failed) throw std::system_error(failed,std::system_category(),"flush file");
    };
    flush(from,O_RDONLY);
    std::filesystem::rename(from,to);
    flush(to.has_parent_path()?to.parent_path():std::filesystem::path("."),O_RDONLY|O_DIRECTORY);
#endif
}

/// Keeps a second server out of the same data folder while it lives.
class FileLease {
#ifdef _WIN32
    HANDLE handle=INVALID_HANDLE_VALUE;
#else
    int handle=-1;
#endif
public:
    FileLease()=default;
    FileLease(const FileLease&)=delete;
    FileLease& operator=(const FileLease&)=delete;
    ~FileLease() { release(); }
    bool take(const std::filesystem::path& file) {
        release();
#ifdef _WIN32
        handle=CreateFileW(file.c_str(),GENERIC_WRITE,0,nullptr,OPEN_ALWAYS,FILE_ATTRIBUTE_NORMAL,nullptr);
        return handle!=INVALID_HANDLE_VALUE;
#else
        handle=::open(file.c_str(),O_WRONLY|O_CREAT|O_CLOEXEC,0600);
        if(handle>=0 && ::flock(handle,LOCK_EX|LOCK_NB)) release();
        return handle>=0;
#endif
    }
    void release() {
#ifdef _WIN32
        if(handle!=INVALID_HANDLE_VALUE) CloseHandle(handle);
        handle=INVALID_HANDLE_VALUE;
#else
        if(handle>=0) ::close(handle);
        handle=-1;
#endif
    }
};

/// Clears `running` on Ctrl+C, and on Windows also when the console closes.
inline std::atomic<bool>* stop_flag=nullptr;
#ifdef _WIN32
inline BOOL WINAPI stop_handler(DWORD event) {
    if(event!=CTRL_C_EVENT && event!=CTRL_BREAK_EVENT && event!=CTRL_CLOSE_EVENT) return FALSE;
    *stop_flag=false;
    return TRUE;
}
#endif
inline void stop_on_signal(std::atomic<bool>& running) {
    stop_flag=&running;
#ifdef _WIN32
    SetConsoleCtrlHandler(stop_handler,TRUE);
#else
    static_assert(std::atomic<bool>::is_always_lock_free,"the handler may only touch lock-free atomics");
    struct sigaction action{};
    action.sa_handler=[](int) { *stop_flag=false; };
    sigemptyset(&action.sa_mask);
    for(int signal:{SIGINT,SIGTERM,SIGHUP}) sigaction(signal,&action,nullptr);
    std::signal(SIGPIPE,SIG_IGN); // a client that hangs up must not end the server
#endif
}

// TCP sockets of the small HTTP listener.
#ifdef _WIN32
using Socket=SOCKET;
constexpr Socket no_socket=INVALID_SOCKET;
using SocketLength=int;
inline int socket_error() { return WSAGetLastError(); }
inline void set_socket_error(int error) { WSASetLastError(error); }
inline void close_socket(Socket s) { closesocket(s); }
inline void end_sending(Socket s) { shutdown(s,SD_SEND); }
inline void time_out(Socket s,int ms) {
    DWORD value=DWORD(ms);
    setsockopt(s,SOL_SOCKET,SO_RCVTIMEO,reinterpret_cast<const char*>(&value),sizeof(value));
    setsockopt(s,SOL_SOCKET,SO_SNDTIMEO,reinterpret_cast<const char*>(&value),sizeof(value));
}
/// Nobody else may share the port.
inline void own_port(Socket s) {
    BOOL exclusive=TRUE;
    setsockopt(s,SOL_SOCKET,SO_EXCLUSIVEADDRUSE,reinterpret_cast<const char*>(&exclusive),sizeof(exclusive));
}
/// Above 0 when a connection waits, 0 after the time, below 0 on an error.
inline int wait_readable(Socket s,int ms) {
    fd_set readable;
    FD_ZERO(&readable); FD_SET(s,&readable);
    timeval wait{ms/1000,(ms%1000)*1000};
    return select(0,&readable,nullptr,nullptr,&wait);
}
#else
using Socket=int;
constexpr Socket no_socket=-1;
using SocketLength=socklen_t;
inline int socket_error() { return errno; }
inline void set_socket_error(int error) { errno=error; }
inline void close_socket(Socket s) { ::close(s); }
inline void end_sending(Socket s) { ::shutdown(s,SHUT_WR); }
inline void time_out(Socket s,int ms) {
    timeval value{ms/1000,(ms%1000)*1000};
    setsockopt(s,SOL_SOCKET,SO_RCVTIMEO,&value,sizeof(value));
    setsockopt(s,SOL_SOCKET,SO_SNDTIMEO,&value,sizeof(value));
}
/// Linux never shares a listening port; this only lets a restart reuse it at once.
inline void own_port(Socket s) {
    const int on=1;
    setsockopt(s,SOL_SOCKET,SO_REUSEADDR,&on,sizeof(on));
}
inline int wait_readable(Socket s,int ms) {
    pollfd one{s,POLLIN,0};
    const int ready=::poll(&one,1,ms);
    return ready<0 && errno==EINTR?0:ready;
}
#endif
}
