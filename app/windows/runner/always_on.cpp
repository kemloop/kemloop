#include "always_on.h"

#include <string>
#include <vector>

namespace {

constexpr wchar_t kRunKey[] =
    L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";
// Where the Task Manager and Windows Settings keep what the user turned off.
constexpr wchar_t kApprovedKey[] =
    L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved"
    L"\\Run";
// installer.iss removes it from both keys.
constexpr wchar_t kName[] = L"Kemloop";

// How Windows opens this program.
std::wstring Command() {
  std::vector<wchar_t> path(32768);
  const DWORD length = GetModuleFileNameW(nullptr, path.data(),
                                          static_cast<DWORD>(path.size()));
  const std::string argument = kBackgroundArgument;
  return L"\"" + std::wstring(path.data(), length) + L"\" " +
         std::wstring(argument.begin(), argument.end());
}

// What the key holds, or an empty text.
std::wstring Registered() {
  std::vector<wchar_t> value(32768);
  DWORD size = static_cast<DWORD>(value.size() * sizeof(wchar_t));
  if (RegGetValueW(HKEY_CURRENT_USER, kRunKey, kName, RRF_RT_REG_SZ, nullptr,
                   value.data(), &size) != ERROR_SUCCESS) {
    return L"";
  }
  return value.data();
}

// The first byte is odd when the user turned the program off.
bool TurnedOffInWindows() {
  BYTE value[64] = {};
  DWORD size = sizeof(value);
  return RegGetValueW(HKEY_CURRENT_USER, kApprovedKey, kName,
                      RRF_RT_REG_BINARY, nullptr, value,
                      &size) == ERROR_SUCCESS &&
         size > 0 && (value[0] & 1) != 0;
}

bool Remove(const wchar_t* key) {
  const LSTATUS result = RegDeleteKeyValueW(HKEY_CURRENT_USER, key, kName);
  return result == ERROR_SUCCESS || result == ERROR_FILE_NOT_FOUND;
}

// Desktops, and computers that do not say, count as plugged in.
bool PluggedIn() {
  SYSTEM_POWER_STATUS status;
  return !GetSystemPowerStatus(&status) || status.ACLineStatus != 0;
}

}  // namespace

bool StartsWithWindows() {
  return lstrcmpiW(Registered().c_str(), Command().c_str()) == 0 &&
         !TurnedOffInWindows();
}

bool SetStartsWithWindows(bool start) {
  if (!start) {
    return Remove(kRunKey);
  }
  const std::wstring command = Command();
  return RegSetKeyValueW(
             HKEY_CURRENT_USER, kRunKey, kName, REG_SZ, command.c_str(),
             static_cast<DWORD>((command.size() + 1) * sizeof(wchar_t))) ==
             ERROR_SUCCESS &&
         Remove(kApprovedKey);
}

AwakeRequest::~AwakeRequest() {
  if (request_) {
    CloseHandle(request_);
  }
}

void AwakeRequest::Set(bool wanted) {
  wanted_ = wanted;
  Apply();
}

void AwakeRequest::PowerChanged(WPARAM event) {
  if (event == PBT_APMRESUMEAUTOMATIC && active_) {
    PowerClearRequest(request_, PowerRequestSystemRequired);
    active_ = false;
  }
  if (event == PBT_APMRESUMEAUTOMATIC || event == PBT_APMPOWERSTATUSCHANGE) {
    Apply();
  }
}

void AwakeRequest::Apply() {
  const bool now = wanted_ && PluggedIn();
  if (now == active_) {
    return;
  }
  if (!request_) {
    wchar_t reason[] = L"The Kemloop node is on";
    REASON_CONTEXT context{};
    context.Version = POWER_REQUEST_CONTEXT_VERSION;
    context.Flags = POWER_REQUEST_CONTEXT_SIMPLE_STRING;
    context.Reason.SimpleReasonString = reason;
    HANDLE request = PowerCreateRequest(&context);
    if (request == INVALID_HANDLE_VALUE) {
      return;
    }
    request_ = request;
  }
  if (now ? PowerSetRequest(request_, PowerRequestSystemRequired)
          : PowerClearRequest(request_, PowerRequestSystemRequired)) {
    active_ = now;
  }
}
