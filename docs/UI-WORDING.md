# Happy Telex: every piece of text in the app

Fill in the **New** column where you want a change. Leave it empty to keep the
current text. `{name}`, `{count}`, `{word}`, `{form}` and `{error}` are filled
in by the app; keep them where you want the value to appear.

## Menu bar icon

| # | Where | Current | New |
|---|---|---|---|
| 1 | Tooltip (hover), normal | Happy Telex | happyTelex |
| 2 | Tooltip, paused | Happy Telex — Tạm dừng: đang dùng bộ gõ khác (Paused: another input source is on) | happyTelex — Tạm dừng: đang dùng bộ gõ khác |
| 3 | Fallback text if the icon image is missing | HT | |

## Menu: top lines when paused (another input source is on)

| # | Where | Current | New |
|---|---|---|---|
| 4 | Line 1 | Tạm dừng: đang dùng bộ gõ khác (Paused: another input source is on) | Tạm dừng: đang dùng bộ gõ khác |
| 5 | Line 2 | Bộ gõ đang chọn: {name} (Current input source) | Bộ gõ đang chọn: {name} |
| 6 | Line 3 | Chuyển sang bàn phím ABC để gõ với Happy Telex (Switch to ABC) | Chuyển sang bàn phím ABC để gõ với happyTelex |

## Menu: main items

| # | Where | Current | New |
|---|---|---|---|
| 7 | Submenu | Ứng dụng bỏ qua (Excluded apps) | Ứng dụng bỏ qua |
| 8 | Submenu | Từ đã học (Learned words) | Từ đã học |
| 9 | Item | Mở khi đăng nhập (Launch at login) | Mở khi đăng nhập |
| 10 | Same item, macOS wants approval | Mở khi đăng nhập — cần cho phép (Launch at login — needs approval) | Cần cho phép mở khi đăng nhập |
| 11 | Same item, macOS older than 13 | Mở khi đăng nhập (cần macOS 13) (Launch at login, macOS 13+) | Mở khi đăng nhập (cần macOS 13) |
| 12 | Item | Thoát Happy Telex (Quit) | Thoát |

## Submenu: Excluded apps

| # | Where | Current | New |
|---|---|---|---|
| 13 | Explanation, line 1 | Happy Telex không gõ tiếng Việt trong các ứng dụng này | happyTelex không gõ tiếng Việt trong các ứng dụng này |
| 14 | Explanation, line 2 | (Happy Telex stays off in these apps) | [xóa tiếng Anh] |
| 15 | Per-app action | Bỏ khỏi danh sách (Remove) | |
| 16 | Built-in apps not installed | + {count} ứng dụng mặc định chưa cài (built-in, not installed) | + {count} ứng dụng mặc định chưa cài |
| 17 | Empty list | Danh sách trống (No apps) | Danh sách trống |
| 18 | Front app already listed | “{name}” đã có trong danh sách (already excluded) | “{name}” đã có trong danh sách |
| 19 | Add the front app | Thêm “{name}” (Add this app) | Thêm “{name}” |
| 20 | No front app known | Thêm ứng dụng đang dùng (Add the app in front) | Thêm ứng dụng đang dùng |

## Submenu: Learned words

| # | Where | Current | New |
|---|---|---|---|
| 21 | List could not be read | Không có (Not available) | Không tồn tại |
| 22 | Empty list, line 1 | Chưa có từ nào (No learned words yet) | Chưa có từ nào |
| 23 | Empty list, line 2 | Bấm Delete hai lần ngay sau một từ để dạy | Bấm Delete hai lần để ghi nhớ từ vừa gõ |
| 24 | Empty list, line 3 | (Press Delete right after a word, twice, to teach it) | [xóa tiếng Anh] |
| 25 | Word learned as Vietnamese | {word} → {form}  (tiếng Việt) | {word} → {form} |
| 26 | Word learned as English | {word} → {word}  (tiếng Anh · English) | {word} → {word} |
| 27 | Per-word action | Quên từ này (Remove) | |
| 28 | Item | Xoá tất cả… (Clear all) | Xóa tất cả |

## Dialog: Clear all learned words

| # | Where | Current | New |
|---|---|---|---|
| 29 | Title | Xoá tất cả từ đã học? (Clear all learned words?) | Xóa tất cả từ đã học? |
| 30 | Text | Happy Telex sẽ quay về cách đoán mặc định cho mọi từ. Không thể hoàn tác.<br>(Every word goes back to its default. This cannot be undone.) | happyTelex sẽ quay về chế độ mặc định. |
| 31 | Button | Xoá tất cả (Clear all) | Xóa tất cả |
| 32 | Button | Huỷ (Cancel) | Hủy |

## Dialog: Launch at login failed

| # | Where | Current | New |
|---|---|---|---|
| 33 | Title | Không đổi được “Mở khi đăng nhập” (Could not change Launch at login) | "Mở khi đăng nhập" không thay đổi được |
| 34 | Text (after the macOS error) | {error}<br><br>Hãy chép Happy Telex vào thư mục Ứng dụng (Applications) rồi thử lại.<br>(Move Happy Telex to Applications and try again.) | {error}<br><br>Chép happyTelex vào thư mục Ứng dụng rồi thử lại. |

## Welcome window (first launch, or no Accessibility permission)

| # | Where | Current | New |
|---|---|---|---|
| 35 | Window title | Happy Telex | happyTelex |
| 36 | Heading | Chào mừng đến với Happy Telex | Gõ tiếng Anh với Telex |
| 37 | Body (Vietnamese) | Happy Telex cần quyền Trợ năng (Accessibility) để đọc các phím bạn gõ và gõ lại chữ tiếng Việt cho bạn.<br><br>1. Bấm nút bên dưới để mở Cài đặt Hệ thống › Quyền riêng tư & Bảo mật › Trợ năng.<br>2. Bật Happy Telex trong danh sách.<br><br>Happy Telex hoạt động ngay, không cần mở lại.<br><br>Hãy dùng bàn phím ABC (hoặc US). Nếu đang bật một bộ gõ tiếng Việt khác, kể cả bộ gõ Tiếng Việt có sẵn của Apple, hãy chuyển sang ABC: khi đó Happy Telex tạm dừng và biểu tượng trên thanh menu mờ đi.<br><br>Không chữ nào bạn gõ được lưu lại hay gửi đi. Happy Telex chỉ lưu, trên máy này, danh sách từ đã học và danh sách ứng dụng bỏ qua. | happyTelex cần quyền Trợ năng (Accessibility) để đọc các phím bạn gõ và gõ lại chữ tiếng Việt hoặc tiếng Anh cho bạn.<br><br>1. Bấm nút bên dưới để mở Cài đặt Hệ thống › Quyền riêng tư & Bảo mật › Trợ năng.<br>2. Bật happyTelex trong danh sách.<br><br>Ứng dụng hoạt động ngay sau khi được cho phép, không cần khởi động lại.<br><br>Hãy dùng bàn phím ABC (hoặc US). Biểu tượng happyTelex trên thanh menu mờ đi và bị vô hiệu hóa khi có bộ gõ tiếng Việt khác đang bật, kể cả bộ gõ mặc định Telex của Apple<br><br>Không chữ nào bạn gõ được lưu lại hay gửi đi. happyTelex chỉ lưu trên máy này danh sách từ đã học và các ứng dụng bỏ qua. |
| 38 | Body (English, small grey) | Happy Telex needs Accessibility access to read your keys and type Vietnamese. Turn it on in System Settings › Privacy & Security › Accessibility. Use the ABC (or US) keyboard: under any other input source, including Apple's own Vietnamese, Happy Telex pauses and its menu bar icon dims. Nothing you type is stored or sent. | [xóa tiếng Anh] |
| 39 | Status, waiting | Đang chờ quyền Trợ năng…<br>(Waiting for Accessibility access) | Đang chờ quyền Trợ năng... |
| 40 | Button, waiting | Mở Cài đặt Hệ thống (Open System Settings) | Mở Cài Đặt Hệ Thống |
| 41 | Status, done | ✓ Đã xong. Happy Telex đang hoạt động.<br>(Done. Happy Telex is working.) | ✓ Đã xong. happyTelex đang hoạt động. |
| 42 | Button, done | Đóng (Close) | Đóng |
