// SPDX-License-Identifier: MIT
// Synthetic loopback identity/session state for the isolated private fixture only.
// This is NOT a recovered production service and must never accept real accounts.
#pragma once
#include <windows.h>
#include <atomic>
#include <cctype>
#include <cstdio>
#include <cstdlib>
#include <algorithm>
#include <map>
#include <mutex>
#include <sstream>
#include <string>
#include <vector>

struct MockAuthAccount {
    std::string name;
    std::string password;
    int age;
    unsigned int id;
};
struct MockAuthSession {
    std::string account;
    unsigned long long expires_ms;
    bool revoked;
};

static const std::map<std::string, MockAuthAccount>& mock_auth_accounts() {
    static const std::map<std::string, MockAuthAccount> accounts = {
        {"test1", {"TestOne", "testpass", 2, 100001}},
        {"test2", {"TestTwo", "testpass", 2, 100002}},
        {"expired", {"Expired", "testpass", 2, 100003}},
        {"revoked", {"Revoked", "testpass", 2, 100004}},
    };
    return accounts;
}
static std::mutex& mock_auth_mutex() { static std::mutex value; return value; }
static std::map<std::string, MockAuthSession>& mock_auth_sessions() {
    static std::map<std::string, MockAuthSession> value;
    return value;
}
static std::atomic<bool>& mock_auth_maintenance() { static std::atomic<bool> value{false}; return value; }
static std::atomic<unsigned long long>& mock_auth_delay_ms() { static std::atomic<unsigned long long> value{0}; return value; }
static std::atomic<unsigned long long>& mock_auth_accept_delay_ms() { static std::atomic<unsigned long long> value{0}; return value; }
static std::atomic<bool>& mock_auth_suppress_confirmation() { static std::atomic<bool> value{false}; return value; }
static std::atomic<bool>& mock_auth_confirm_mismatch() { static std::atomic<bool> value{false}; return value; }
static std::atomic<unsigned long long>& mock_auth_counter() { static std::atomic<unsigned long long> value{0}; return value; }

static unsigned long long mock_auth_now_ms() { return GetTickCount64(); }

static std::string mock_auth_escape(const std::string& value) {
    std::string out;
    for (char c : value) {
        switch (c) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (static_cast<unsigned char>(c) < 0x20) {
                    char buffer[8];
                    std::snprintf(buffer, sizeof(buffer), "\\u%04x", static_cast<unsigned char>(c));
                    out += buffer;
                } else out += c;
        }
    }
    return out;
}

static std::string mock_auth_url_decode(const std::string& value) {
    std::string out;
    for (size_t i = 0; i < value.size(); ++i) {
        if (value[i] == '+') { out.push_back(' '); continue; }
        if (value[i] == '%' && i + 2 < value.size()) {
            auto hex = [](char c) -> int {
                if (c >= '0' && c <= '9') return c - '0';
                if (c >= 'a' && c <= 'f') return 10 + c - 'a';
                if (c >= 'A' && c <= 'F') return 10 + c - 'A';
                return -1;
            };
            int hi = hex(value[i + 1]), lo = hex(value[i + 2]);
            if (hi >= 0 && lo >= 0) { out.push_back(char((hi << 4) | lo)); i += 2; continue; }
        }
        out.push_back(value[i]);
    }
    return out;
}

static std::string mock_auth_form_value(const std::string& body, const std::string& key) {
    size_t pos = 0;
    while (pos < body.size()) {
        const size_t end = body.find('&', pos);
        const std::string part = body.substr(pos, end == std::string::npos ? std::string::npos : end - pos);
        const size_t equals = part.find('=');
        if (equals != std::string::npos && mock_auth_url_decode(part.substr(0, equals)) == key) {
            return mock_auth_url_decode(part.substr(equals + 1));
        }
        if (end == std::string::npos) break;
        pos = end + 1;
    }
    return "";
}

static std::string mock_auth_result(
    const std::string& status,
    const std::string& message = "",
    const std::string& code = "",
    const std::string& token = "",
    unsigned long long expires_in = 0,
    const MockAuthAccount* account = nullptr) {
    std::ostringstream json;
    json << "{\"status\":\"" << mock_auth_escape(status) << "\"";
    if (!message.empty()) json << ",\"message\":\"" << mock_auth_escape(message) << "\"";
    if (!code.empty()) json << ",\"code\":\"" << mock_auth_escape(code) << "\"";
    if (!token.empty()) json << ",\"token\":\"" << mock_auth_escape(token) << "\"";
    if (expires_in) json << ",\"expires_in\":" << expires_in;
    if (account) {
        json << ",\"account\":{\"name\":\"" << mock_auth_escape(account->name)
             << "\",\"type\":\"growtopia\",\"age\":" << account->age << "}";
    }
    json << "}";
    return json.str();
}

static std::string mock_auth_new_token(const std::string& account) {
    const auto counter = ++mock_auth_counter();
    return "mock-" + account + "-" + std::to_string(counter) + "-" + std::to_string(mock_auth_now_ms());
}

static bool mock_auth_validate(
    const std::string& token,
    std::string& account,
    std::string& code,
    std::string& message) {
    std::lock_guard<std::mutex> lock(mock_auth_mutex());
    const auto found = mock_auth_sessions().find(token);
    if (found == mock_auth_sessions().end()) {
        code = "unknown";
        message = "Session is not recognized.";
        return false;
    }
    if (found->second.revoked) {
        code = "revoked";
        message = "Session was revoked. Sign in again.";
        return false;
    }
    if (mock_auth_now_ms() >= found->second.expires_ms) {
        code = "expired";
        message = "Session expired. Sign in again.";
        return false;
    }
    account = found->second.account;
    return true;
}

static bool mock_auth_account_by_name(const std::string& name, MockAuthAccount& out) {
    const auto& accounts = mock_auth_accounts();
    const auto found = accounts.find(name);
    if (found == accounts.end()) return false;
    out = found->second;
    return true;
}

static std::string mock_auth_handle(const std::string& method, const std::string& path, const std::string& body) {
    const std::string base = "/mock-auth";
    if (method != "POST" && method != "GET") {
        return mock_auth_result("failed", "Unsupported authentication method.", "method");
    }
    if (path == base + "/login") {
        const auto delay = mock_auth_delay_ms().load();
        if (delay) Sleep(static_cast<DWORD>(std::min<unsigned long long>(delay, 5000)));
        if (mock_auth_maintenance().load()) {
            return mock_auth_result("maintenance", "Authentication service maintenance. Try again later.", "maintenance");
        }
        const std::string username = mock_auth_form_value(body, "username");
        const std::string password = mock_auth_form_value(body, "password");
        const auto& accounts = mock_auth_accounts();
        const auto found = accounts.find(username);
        if (found == accounts.end()) {
            return mock_auth_result("failed", "Unknown synthetic account.", "unknown_account");
        }
        if (found->second.password != password) {
            return mock_auth_result("failed", "Invalid synthetic password.", "invalid_credentials");
        }
        const auto token = mock_auth_new_token(username);
        {
            std::lock_guard<std::mutex> lock(mock_auth_mutex());
            const unsigned long long lifetime = username == "expired" ? 1 : 120000;
            mock_auth_sessions()[token] = MockAuthSession{username, mock_auth_now_ms() + lifetime, false};
        }
        return mock_auth_result("success", "", "", token, 120, &found->second);
    }
    if (path == base + "/validate" || path == base + "/session") {
        const auto token = mock_auth_form_value(body, "token");
        std::string account, code, message;
        if (!mock_auth_validate(token, account, code, message)) {
            return mock_auth_result("failed", message, code);
        }
        MockAuthAccount info{};
        if (!mock_auth_account_by_name(account, info)) {
            return mock_auth_result("failed", "Synthetic account missing.", "unknown_account");
        }
        return mock_auth_result("success", "", "", token, 120, &info);
    }
    if (path == base + "/logout" || path == base + "/revoke") {
        const auto token = mock_auth_form_value(body, "token");
        const auto username = mock_auth_form_value(body, "username");
        std::lock_guard<std::mutex> lock(mock_auth_mutex());
        size_t count = 0;
        for (auto& [key, session] : mock_auth_sessions()) {
            if ((!token.empty() && key == token) || (!username.empty() && session.account == username)) {
                session.revoked = true;
                ++count;
            }
        }
        if (token.empty() && username.empty()) {
            return mock_auth_result("failed", "Token or username required.", "invalid_request");
        }
        return mock_auth_result(count ? "success" : "failed", count ? "" : "No matching synthetic session.", count ? "" : "unknown");
    }
    if (path == base + "/expire") {
        const auto token = mock_auth_form_value(body, "token");
        const auto username = mock_auth_form_value(body, "username");
        std::lock_guard<std::mutex> lock(mock_auth_mutex());
        size_t count = 0;
        for (auto& [key, session] : mock_auth_sessions()) {
            if ((!token.empty() && key == token) || (!username.empty() && session.account == username)) {
                session.expires_ms = 0;
                ++count;
            }
        }
        return mock_auth_result(count ? "success" : "failed", count ? "" : "No matching synthetic session.", count ? "" : "unknown");
    }
    if (path == base + "/maintenance") {
        const auto on = mock_auth_form_value(body, "on");
        mock_auth_maintenance().store(on == "1" || on == "true");
        return mock_auth_result("success", mock_auth_maintenance().load() ? "maintenance on" : "maintenance off");
    }
    if (path == base + "/control") {
        if (body.find("delay_ms=") != std::string::npos) {
            const auto value = std::strtoull(mock_auth_form_value(body, "delay_ms").c_str(), nullptr, 10);
            mock_auth_delay_ms().store(std::min<unsigned long long>(value, 5000));
        }
        if (body.find("maintenance=") != std::string::npos) {
            mock_auth_maintenance().store(mock_auth_form_value(body, "maintenance") == "1");
        }
        if (body.find("accept_delay_ms=") != std::string::npos) {
            const auto value = std::strtoull(mock_auth_form_value(body, "accept_delay_ms").c_str(), nullptr, 10);
            mock_auth_accept_delay_ms().store(std::min<unsigned long long>(value, 8000));
        }
        if (body.find("suppress_confirmation=") != std::string::npos) {
            mock_auth_suppress_confirmation().store(mock_auth_form_value(body, "suppress_confirmation") == "1");
        }
        if (body.find("confirm_mismatch=") != std::string::npos) {
            mock_auth_confirm_mismatch().store(mock_auth_form_value(body, "confirm_mismatch") == "1");
        }
        return mock_auth_result("success", "control updated");
    }
    return mock_auth_result("failed", "Unknown mock-auth path.", "not_found");
}
