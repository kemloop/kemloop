#include "tray.h"

#include <strsafe.h>
#include <windowsx.h>

#include "resource.h"

namespace {

constexpr UINT kIconId = 1;
constexpr UINT kOpen = 1;
constexpr UINT kQuit = 2;

HICON LoadAppIcon(int metric) {
  const int size = GetSystemMetrics(metric);
  // Shared: Windows frees it.
  return static_cast<HICON>(LoadImage(GetModuleHandle(nullptr),
                                      MAKEINTRESOURCE(IDI_APP_ICON),
                                      IMAGE_ICON, size, size, LR_SHARED));
}

}  // namespace

NOTIFYICONDATA Tray::Data() const {
  NOTIFYICONDATA data{};
  data.cbSize = sizeof(data);
  data.hWnd = window_;
  data.uID = kIconId;
  return data;
}

void Tray::Add(HWND window, const std::wstring& open,
               const std::wstring& quit) {
  window_ = window;
  open_ = open;
  quit_ = quit;
  if (!added_) {
    AddAgain();
  }
}

void Tray::AddAgain() {
  if (!window_) {
    return;
  }
  NOTIFYICONDATA data = Data();
  data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
  data.uCallbackMessage = kMessage;
  data.hIcon = LoadAppIcon(SM_CXSMICON);
  StringCchCopy(data.szTip, ARRAYSIZE(data.szTip), L"Kemloop");
  added_ = Shell_NotifyIcon(NIM_ADD, &data);
  data.uVersion = NOTIFYICON_VERSION_4;
  Shell_NotifyIcon(NIM_SETVERSION, &data);
}

void Tray::Remove() {
  if (added_) {
    NOTIFYICONDATA data = Data();
    Shell_NotifyIcon(NIM_DELETE, &data);
  }
  added_ = false;
  window_ = nullptr;
}

void Tray::Notify(const std::wstring& text) {
  if (!added_) {
    return;
  }
  NOTIFYICONDATA data = Data();
  data.uFlags = NIF_INFO;
  data.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON | NIIF_RESPECT_QUIET_TIME;
  data.hBalloonIcon = LoadAppIcon(SM_CXICON);
  StringCchCopy(data.szInfoTitle, ARRAYSIZE(data.szInfoTitle), L"Kemloop");
  StringCchCopy(data.szInfo, ARRAYSIZE(data.szInfo), text.c_str());
  Shell_NotifyIcon(NIM_MODIFY, &data);
}

Tray::Action Tray::Handle(WPARAM wparam, LPARAM lparam) {
  switch (LOWORD(lparam)) {
    case NIN_SELECT:
    case NIN_KEYSELECT:
    case NIN_BALLOONUSERCLICK:
      return Action::kOpen;
    case WM_CONTEXTMENU: {
      HMENU menu = CreatePopupMenu();
      AppendMenu(menu, MF_STRING, kOpen, open_.c_str());
      AppendMenu(menu, MF_STRING, kQuit, quit_.c_str());
      SetMenuDefaultItem(menu, kOpen, FALSE);
      // Without this the menu stays open when the user clicks elsewhere.
      SetForegroundWindow(window_);
      const UINT chosen = TrackPopupMenuEx(
          menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
          GET_X_LPARAM(wparam), GET_Y_LPARAM(wparam), window_, nullptr);
      DestroyMenu(menu);
      if (chosen == kOpen) {
        return Action::kOpen;
      }
      return chosen == kQuit ? Action::kQuit : Action::kNone;
    }
  }
  return Action::kNone;
}
