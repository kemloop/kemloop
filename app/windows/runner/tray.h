#ifndef RUNNER_TRAY_H_
#define RUNNER_TRAY_H_

#include <windows.h>

#include <shellapi.h>

#include <string>

// The icon next to the clock, with which the app goes on after its window is
// closed, and the notifications, which Windows shows for that icon (ADR 0019).
class Tray {
 public:
  // What the user did with the icon.
  enum class Action { kNone, kOpen, kQuit };

  // The message that the icon sends to its window.
  static constexpr UINT kMessage = WM_APP + 1;

  Tray() = default;
  ~Tray() { Remove(); }
  Tray(const Tray&) = delete;
  Tray& operator=(const Tray&) = delete;

  // Shows the icon for |window|. |open| and |quit| are the words of its menu.
  void Add(HWND window, const std::wstring& open, const std::wstring& quit);
  void Remove();
  bool added() const { return added_; }

  // Explorer forgets the icons when it starts again.
  void AddAgain();

  // Shows a notification with |text|.
  void Notify(const std::wstring& text);

  // Reads a |kMessage|, and shows the menu if it asks for it.
  Action Handle(WPARAM wparam, LPARAM lparam);

 private:
  NOTIFYICONDATA Data() const;

  HWND window_ = nullptr;
  std::wstring open_;
  std::wstring quit_;
  bool added_ = false;
};

#endif  // RUNNER_TRAY_H_
