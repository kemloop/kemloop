#include "flutter_window.h"

#include <flutter/standard_method_codec.h>

#include <optional>
#include <string>
#include <variant>

#include "flutter/generated_plugin_registrant.h"
#include "instance.h"

namespace {

// The text |key| of a call's arguments, or an empty one.
std::wstring Text(const flutter::EncodableValue* arguments, const char* key) {
  const auto* map = std::get_if<flutter::EncodableMap>(arguments);
  if (!map) {
    return L"";
  }
  const auto found = map->find(flutter::EncodableValue(key));
  if (found == map->end()) {
    return L"";
  }
  const auto* text = std::get_if<std::string>(&found->second);
  if (!text || text->empty()) {
    return L"";
  }
  const int length = MultiByteToWideChar(
      CP_UTF8, 0, text->data(), static_cast<int>(text->size()), nullptr, 0);
  std::wstring wide(length, L'\0');
  MultiByteToWideChar(CP_UTF8, 0, text->data(), static_cast<int>(text->size()),
                      wide.data(), length);
  return wide;
}

}  // namespace

FlutterWindow::FlutterWindow(const flutter::DartProject& project,
                             bool background)
    : project_(project), background_(background) {}

FlutterWindow::~FlutterWindow() {}

bool FlutterWindow::OnCreate() {
  if (!Win32Window::OnCreate()) {
    return false;
  }

  RECT frame = GetClientArea();

  // The size here must match the window dimensions to avoid unnecessary surface
  // creation / destruction in the startup path.
  flutter_controller_ = std::make_unique<flutter::FlutterViewController>(
      frame.right - frame.left, frame.bottom - frame.top, project_);
  // Ensure that basic setup of the controller was successful.
  if (!flutter_controller_->engine() || !flutter_controller_->view()) {
    return false;
  }
  RegisterPlugins(flutter_controller_->engine());
  notifications_ =
      std::make_unique<flutter::MethodChannel<flutter::EncodableValue>>(
          flutter_controller_->engine()->messenger(), "kemloop/notifications",
          &flutter::StandardMethodCodec::GetInstance());
  notifications_->SetMethodCallHandler(
      [this](const auto& call, auto result) {
        HandleNotifications(call, std::move(result));
      });
  starts_with_windows_ = StartsWithWindows();
  computer_ = std::make_unique<flutter::MethodChannel<flutter::EncodableValue>>(
      flutter_controller_->engine()->messenger(), "kemloop/computer",
      &flutter::StandardMethodCodec::GetInstance());
  computer_->SetMethodCallHandler([this](const auto& call, auto result) {
    HandleComputer(call, std::move(result));
  });
  SetChildContent(flutter_controller_->view()->GetNativeWindow());

  if (!background_) {
    flutter_controller_->engine()->SetNextFrameCallback([&]() {
      this->Show();
    });
  }

  // Flutter can complete the first frame before the "show window" callback is
  // registered. The following call ensures a frame is pending to ensure the
  // window is shown. It is a no-op if the first frame hasn't completed yet.
  flutter_controller_->ForceRedraw();

  return true;
}

void FlutterWindow::HandleNotifications(
    const flutter::MethodCall<flutter::EncodableValue>& call,
    std::unique_ptr<flutter::MethodResult<flutter::EncodableValue>> result) {
  if (call.method_name() == "configure") {
    notices_ = Text(call.arguments(), "mode") != L"off";
    open_ = Text(call.arguments(), "open");
    quit_ = Text(call.arguments(), "quit");
    UpdateTray();
    result->Success();
  } else if (call.method_name() == "show") {
    tray_.Notify(Text(call.arguments(), "text"));
    result->Success();
  } else {
    result->NotImplemented();
  }
}

void FlutterWindow::HandleComputer(
    const flutter::MethodCall<flutter::EncodableValue>& call,
    std::unique_ptr<flutter::MethodResult<flutter::EncodableValue>> result) {
  const auto* on = std::get_if<bool>(call.arguments());
  if (call.method_name() == "startsWithWindows") {
    // The user may have changed it in Windows.
    starts_with_windows_ = StartsWithWindows();
    UpdateTray();
    result->Success(flutter::EncodableValue(starts_with_windows_));
  } else if (call.method_name() == "setStartsWithWindows" && on) {
    SetStartsWithWindows(*on);
    starts_with_windows_ = StartsWithWindows();
    // Whoever turns it off is looking at the window.
    background_ = false;
    UpdateTray();
    result->Success(flutter::EncodableValue(starts_with_windows_));
  } else if (call.method_name() == "keepAwake" && on) {
    awake_.Set(*on);
    result->Success();
  } else {
    result->NotImplemented();
  }
}

void FlutterWindow::UpdateTray() {
  if (open_.empty()) {
    return;
  }
  if (notices_ || starts_with_windows_ || background_) {
    tray_.Add(GetHandle(), open_, quit_);
  } else {
    tray_.Remove();
  }
}

void FlutterWindow::BringBack() {
  HWND window = GetHandle();
  if (computer_) {
    computer_->InvokeMethod("shown", nullptr);
  }
  ShowWindow(window, IsIconic(window) ? SW_RESTORE : SW_SHOW);
  SetForegroundWindow(window);
}

void FlutterWindow::OnDestroy() {
  tray_.Remove();
  notifications_ = nullptr;
  computer_ = nullptr;
  if (flutter_controller_) {
    flutter_controller_ = nullptr;
  }

  Win32Window::OnDestroy();
}

LRESULT
FlutterWindow::MessageHandler(HWND hwnd, UINT const message,
                              WPARAM const wparam,
                              LPARAM const lparam) noexcept {
  static const UINT explorer_started =
      RegisterWindowMessage(L"TaskbarCreated");
  if (message == explorer_started) {
    // Also when the app started before the taskbar did.
    tray_.AddAgain();
    return 0;
  }
  if (message == ShowMessage()) {
    BringBack();
    return kShown;
  }
  switch (message) {
    case WM_CLOSE:
      // The app goes on next to the clock. Flutter does not hear about it.
      if (tray_.added()) {
        ShowWindow(hwnd, SW_HIDE);
        return 0;
      }
      break;
    case WM_ENDSESSION:
      // Windows is closing, or the installer of a new version asks for it.
      if (wparam) {
        DestroyWindow(hwnd);
      }
      return 0;
    case WM_POWERBROADCAST:
      awake_.PowerChanged(wparam);
      break;
    case Tray::kMessage:
      switch (tray_.Handle(wparam, lparam)) {
        case Tray::Action::kOpen:
          BringBack();
          break;
        case Tray::Action::kQuit:
          DestroyWindow(hwnd);
          break;
        case Tray::Action::kNone:
          break;
      }
      return 0;
  }

  // Give Flutter, including plugins, an opportunity to handle window messages.
  if (flutter_controller_) {
    std::optional<LRESULT> result =
        flutter_controller_->HandleTopLevelWindowProc(hwnd, message, wparam,
                                                      lparam);
    if (result) {
      return *result;
    }
  }

  switch (message) {
    case WM_FONTCHANGE:
      flutter_controller_->engine()->ReloadSystemFonts();
      break;
  }

  return Win32Window::MessageHandler(hwnd, message, wparam, lparam);
}
