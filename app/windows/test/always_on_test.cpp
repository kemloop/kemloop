// Checks ../runner/always_on.cpp against the real registry and power settings
// of the current user. CI runs it (app-release.yml); it needs no Flutter:
//   cl /std:c++17 /EHsc always_on_test.cpp ..\runner\always_on.cpp advapi32.lib
#include "../runner/always_on.h"

#include <cstdio>

namespace {

int failures = 0;

void Check(bool passed, const char* what) {
  std::printf("%s: %s\n", passed ? "ok" : "FAILED", what);
  failures += passed ? 0 : 1;
}

// What the Task Manager writes when the user turns a program off or on.
void TaskManager(BYTE state) {
  const BYTE value[12] = {state};
  RegSetKeyValueW(HKEY_CURRENT_USER,
                  L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\"
                  L"StartupApproved\\Run",
                  L"Kemloop", REG_BINARY, value, sizeof(value));
}

}  // namespace

int main() {
  SetStartsWithWindows(false);
  Check(!StartsWithWindows(), "off at first");
  Check(SetStartsWithWindows(false), "turning it off twice is no failure");
  Check(SetStartsWithWindows(true) && StartsWithWindows(), "turned on");
  TaskManager(3);
  Check(!StartsWithWindows(), "off in the Task Manager is off");
  TaskManager(2);
  Check(StartsWithWindows(), "on again in the Task Manager is on");
  TaskManager(3);
  Check(SetStartsWithWindows(true) && StartsWithWindows(),
        "the app turns it on again");
  Check(SetStartsWithWindows(false) && !StartsWithWindows(), "turned off");

  AwakeRequest awake;
  awake.PowerChanged(PBT_APMPOWERSTATUSCHANGE);
  Check(!awake.active(), "the computer may sleep at first");
  awake.Set(true);
  Check(awake.active(), "kept awake while plugged in");
  awake.PowerChanged(PBT_APMRESUMEAUTOMATIC);
  Check(awake.active(), "asked again after waking up");
  awake.Set(false);
  Check(!awake.active(), "the computer may sleep again");
  return failures;
}
