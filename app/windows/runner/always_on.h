#ifndef RUNNER_ALWAYS_ON_H_
#define RUNNER_ALWAYS_ON_H_

#include <windows.h>

// What keeps this computer's node on (ADR 0024): opening the app when the user
// signs in to Windows, and keeping the computer from going to sleep by itself.

// The argument with which Windows opens the app, next to the clock.
constexpr char kBackgroundArgument[] = "--background";

// Whether Windows opens this program when the user signs in. It is false if the
// user turned it off in the Task Manager or in Windows Settings.
bool StartsWithWindows();

// Changes it. Returns false if Windows did not let it.
bool SetStartsWithWindows(bool start);

// Keeps the computer from going to sleep by itself while it is plugged in. The
// screen turns off as usual, and the user can still put it to sleep.
class AwakeRequest {
 public:
  AwakeRequest() = default;
  ~AwakeRequest();
  AwakeRequest(const AwakeRequest&) = delete;
  AwakeRequest& operator=(const AwakeRequest&) = delete;

  void Set(bool wanted);

  // Reads a WM_POWERBROADCAST: the computer was plugged in or unplugged, or it
  // woke up, and Windows ends the requests when the user puts it to sleep.
  void PowerChanged(WPARAM event);

  // Whether the request is in force now.
  bool active() const { return active_; }

 private:
  void Apply();

  HANDLE request_ = nullptr;
  bool wanted_ = false;
  bool active_ = false;
};

#endif  // RUNNER_ALWAYS_ON_H_
