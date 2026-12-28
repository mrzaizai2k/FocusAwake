# Focus Awake

[![Release](https://img.shields.io/github/v/release/mrzaizai2k/FocusAwake?cacheSeconds=300)](https://github.com/mrzaizai2k/FocusAwake/releases)
![Code size](https://img.shields.io/github/languages/code-size/mrzaizai2k/FocusAwake)
![Last commit](https://img.shields.io/github/last-commit/mrzaizai2k/FocusAwake)
![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)
![Platform](https://img.shields.io/badge/platform-Windows-blue)

<p align="center">
  <img src="assets/screenshot.png" alt="Focus Awake" width="360">
</p>

App Windows nhỏ giữ máy thức khi bạn rời máy trong giờ làm. Viết bằng Rust + Slint.

- Chỉ kích hoạt khi không đụng chuột/phím đủ số phút đã chọn (mặc định 4), đụng lại thì ngừng.
- Ba chế độ: theo lịch, luôn bật, tắt.
- Chấm trạng thái trên icon tray và trong cửa sổ: xanh lá là đang bật, xám là tắt, giờ nghỉ hoặc ngoài giờ làm.
- Đóng cửa sổ thì app chạy ngầm ở system tray, có thể khởi động cùng Windows.

## Build và cài

Cần Rust (MSVC) và Visual Studio Build Tools.

```powershell
cargo test
cargo build --release
powershell -ExecutionPolicy Bypass -File install.ps1
```

`install.ps1` chép app vào `%LOCALAPPDATA%\FocusAwake`, tạo shortcut desktop và Startup.
Cài đặt lưu ở `%LOCALAPPDATA%\FocusAwake\settings.ini`.
