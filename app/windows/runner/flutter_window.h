#ifndef RUNNER_FLUTTER_WINDOW_H_
#define RUNNER_FLUTTER_WINDOW_H_

#include <flutter/dart_project.h>
#include <flutter/flutter_view_controller.h>
#include <flutter/encodable_value.h>
#include <flutter/method_channel.h>

#include <memory>

#include "always_on.h"
#include "tray.h"
#include "win32_window.h"

// A window that does nothing but host a Flutter view.
class FlutterWindow : public Win32Window {
 public:
  // Creates a new FlutterWindow hosting a Flutter view running |project|.
  // With |background| the app starts next to the clock, without showing it.
  FlutterWindow(const flutter::DartProject& project, bool background);
  virtual ~FlutterWindow();

 protected:
  // Win32Window:
  bool OnCreate() override;
  void OnDestroy() override;
  LRESULT MessageHandler(HWND window, UINT const message, WPARAM const wparam,
                         LPARAM const lparam) noexcept override;

 private:
  // Answers lib/notifications.dart.
  void HandleNotifications(
      const flutter::MethodCall<flutter::EncodableValue>& call,
      std::unique_ptr<flutter::MethodResult<flutter::EncodableValue>> result);

  // Answers lib/always_on.dart.
  void HandleComputer(
      const flutter::MethodCall<flutter::EncodableValue>& call,
      std::unique_ptr<flutter::MethodResult<flutter::EncodableValue>> result);

  // Shows or removes the icon next to the clock.
  void UpdateTray();

  // Shows the window again, in front of the others.
  void BringBack();

  // The project to run.
  flutter::DartProject project_;

  // The Flutter instance hosted by this window.
  std::unique_ptr<flutter::FlutterViewController> flutter_controller_;

  // The channel with lib/notifications.dart.
  std::unique_ptr<flutter::MethodChannel<flutter::EncodableValue>>
      notifications_;

  // The channel with lib/always_on.dart.
  std::unique_ptr<flutter::MethodChannel<flutter::EncodableValue>> computer_;

  Tray tray_;
  AwakeRequest awake_;

  // The reasons to go on next to the clock when the window closes.
  bool notices_ = false;
  bool starts_with_windows_ = false;
  bool background_;

  // The words of the icon's menu. Empty until Flutter sends them.
  std::wstring open_;
  std::wstring quit_;
};

#endif  // RUNNER_FLUTTER_WINDOW_H_
