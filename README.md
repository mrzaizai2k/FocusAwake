# Focus Awake

App Windows nhỏ giữ máy thức khi bạn rời máy trong giờ làm. Viết bằng Rust + Slint.

- Chỉ kích hoạt khi không đụng chuột/phím đủ số phút đã chọn (mặc định 4), đụng lại thì ngừng.
- Ba chế độ: theo lịch, luôn bật, tắt.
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
