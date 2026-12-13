# app/ — phone and desktop app

Flutter + flutter_rust_bridge on top of `crates/client-core`. Three screens: **Chats**, **Money** and **Settings**, plus the **My Roots** section. No technical words for the user. Keys protected by fingerprint or face unlock (Keystore / Secure Enclave wrapping the PQ keys). Android first (phase 2), then iOS and desktop.

Generated with `flutter create` in phase 2.
