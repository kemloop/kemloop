#include "instance.h"

UINT ShowMessage() {
  static const UINT message = RegisterWindowMessage(L"KemloopShow");
  return message;
}

bool IsAppRunning() {
  return FindWindow(kWindowClassName, nullptr) != nullptr;
}

bool ShowRunningApp() {
  HWND window = FindWindow(kWindowClassName, nullptr);
  if (!window) {
    return false;
  }
  // Only the program the user has just started may put a window in front.
  DWORD process = 0;
  GetWindowThreadProcessId(window, &process);
  AllowSetForegroundWindow(process);
  DWORD_PTR answer = 0;
  return SendMessageTimeout(window, ShowMessage(), 0, 0, SMTO_ABORTIFHUNG,
                            3000, &answer) != 0 &&
         answer == static_cast<DWORD_PTR>(kShown);
}
