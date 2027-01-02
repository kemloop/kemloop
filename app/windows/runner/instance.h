#ifndef RUNNER_INSTANCE_H_
#define RUNNER_INSTANCE_H_

#include <windows.h>

// The class of the app's window, with which a second start finds the first.
constexpr wchar_t kWindowClassName[] = L"KEMLOOP_WINDOW";

// What the window answers to |ShowMessage|.
constexpr LRESULT kShown = 0x6b65;

// The message that asks the window to show itself.
UINT ShowMessage();

// Whether the app is already running.
bool IsAppRunning();

// Shows the app that is already running. Returns false if there is none, or if
// it is closing, as happens right after an update.
bool ShowRunningApp();

#endif  // RUNNER_INSTANCE_H_
