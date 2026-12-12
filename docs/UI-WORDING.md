# happyTelex: every piece of text in the app

The **Text in the app** column is what the app shows now (checked against
`macos/Sources` on 2026-12-10, after #46). Fill in the **New** column where you
want a change. Leave it empty to keep the current text. "(removed)" marks a line
the app no longer shows. `{name}`, `{count}`, `{word}`, `{form}`, `{error}`, `{version}` and `{build}` are filled
in by the app; keep them where you want the value to appear.

## Windows (D67)

The Windows app uses the texts of the tables below, with these differences
(checked against `windows/src` and `windows/installer` on 2026-12-12). It has no
welcome window.

| # | Where | Text in the app | New |
|---|---|---|---|
| W1 | Menu, paused by a program, line 1 | Tạm dừng: {name} đang chạy | |
| W2 | Menu, paused by a program, line 2 | Thoát {name} để gõ với happyTelex | |
| W3 | Tooltip, paused by a program | happyTelex — Tạm dừng: {name} đang chạy | |
| W4 | Menu, paused by a layout, line 3 (instead of 6) | Chuyển sang bàn phím US để gõ với happyTelex | |
| W5 | Excluded apps, submenu (instead of 16) | {count} ứng dụng mặc định | |
| W6 | Learned words, empty, line 2 (instead of 23) | Bấm Space và Backspace ngay sau từ vừa gõ để thay đổi cách viết từ đó. | |
| W7 | Notification, title | happyTelex đang chạy | |
| W8 | Notification, text | Biểu tượng happyTelex nằm ở góc phải thanh tác vụ. Nếu không thấy, bấm mũi tên ^. Bấm biểu tượng để mở menu. | |
| W9 | Error at start | happyTelex không chạy được<br><br>Windows không cho happyTelex đọc bàn phím. | |
| W10 | Installer, option | Mở happyTelex khi đăng nhập Windows | |
| W11 | Installer, last page | Biểu tượng happyTelex nằm ở góc phải thanh tác vụ. Nếu không thấy, bấm mũi tên ^. | |
| W12 | Uninstaller, question | Xóa cả từ đã học và danh sách ứng dụng bỏ qua? | |

## Menu bar icon

| # | Where | Text in the app | New |
|---|---|---|---|
| 1 | Tooltip (hover), normal | happyTelex | |
| 2 | Tooltip, paused | happyTelex — Tạm dừng: đang dùng bộ gõ khác | |
| 45 | Tooltip, turned off (D51) | happyTelex — Đang tắt | |
| 3 | Fallback text if the icon image is missing | HT | |

## Menu: top lines when paused (another input source is on)

| # | Where | Text in the app | New |
|---|---|---|---|
| 4 | Line 1 | Tạm dừng: đang dùng bộ gõ khác | |
| 5 | Line 2 | Bộ gõ đang chọn: {name} | |
| 6 | Line 3 | Chuyển sang bàn phím ABC để gõ với happyTelex | |

## Menu: main items

| # | Where | Text in the app | New |
|---|---|---|---|
| 46 | Top line while turned off (D51) | happyTelex đang tắt | |
| 47 | Item with a checkmark while on, first item (D51) | Bật happyTelex | |
| 7 | Submenu | Ứng dụng bỏ qua | |
| 8 | Submenu | Từ đã học | |
| 9 | Item | Mở khi đăng nhập | |
| 10 | Same item, macOS wants approval | Cần cho phép mở khi đăng nhập | |
| 11 | Same item, macOS older than 13 | Mở khi đăng nhập (cần macOS 13) | |
| 12 | Item | Thoát | |
| 43 | Item, above Thoát (opens the guide on GitHub) | Hướng dẫn sử dụng | |
| 44 | Last line, greyed out | happyTelex {version} (bản {build}) | |

## Submenu: Excluded apps

| # | Where | Text in the app | New |
|---|---|---|---|
| 13 | Explanation, line 1 | happyTelex không gõ tiếng Việt trong các ứng dụng này | |
| 14 | Explanation, line 2 | (removed) | |
| 15 | Per-app action | Bỏ khỏi danh sách | |
| 16 | Built-in apps not installed | + {count} ứng dụng mặc định chưa cài | |
| 17 | Empty list | Danh sách trống | |
| 18 | Front app already listed | “{name}” đã có trong danh sách | |
| 19 | Add the front app | Thêm “{name}” | |
| 20 | No front app known | Thêm ứng dụng đang dùng | |

## Submenu: Learned words

| # | Where | Text in the app | New |
|---|---|---|---|
| 21 | List could not be read | Không tồn tại | |
| 22 | Empty list, line 1 | Chưa có từ nào | |
| 23 | Empty list, line 2 | Bấm Space và Delete ngay sau từ vừa gõ để thay đổi cách viết từ đó. | |
| 24 | Empty list, line 3 | Đổi cùng một từ như vậy hai lần, từ đó sẽ được ghi nhớ. | |
| 25 | Word learned as Vietnamese | {word} → {form} | |
| 26 | Word learned as English | {word} → {word} | |
| 27 | Per-word action | Quên từ này | |
| 28 | Item | Xóa tất cả | |

## Dialog: Clear all learned words

| # | Where | Text in the app | New |
|---|---|---|---|
| 29 | Title | Xóa tất cả từ đã học? | |
| 30 | Text | Trả về mặc định. Tác vụ này không thể hoàn lại. | |
| 31 | Button | Xóa tất cả | |
| 32 | Button | Hủy | |

## Dialog: Launch at login failed

| # | Where | Text in the app | New |
|---|---|---|---|
| 33 | Title | “Mở khi đăng nhập” không thay đổi được | |
| 34 | Text (after the macOS error) | {error}<br><br>Chép happyTelex vào thư mục Ứng dụng rồi thử lại. | |

## Welcome window (first launch, or no Accessibility permission)

| # | Where | Text in the app | New |
|---|---|---|---|
| 35 | Window title | happyTelex | |
| 36 | Heading | Gõ tiếng Việt và tiếng Anh cùng Telex | |
| 37 | Body (Vietnamese) | happyTelex cần quyền Trợ năng (Accessibility) để đọc các phím bạn gõ và gõ lại chữ tiếng Việt hoặc tiếng Anh cho bạn.<br><br>1. Bấm nút bên dưới để mở Cài đặt Hệ thống › Quyền riêng tư & Bảo mật › Trợ năng.<br>2. Bật happyTelex trong danh sách.<br><br>Ứng dụng hoạt động ngay sau khi được cho phép, không cần khởi động lại.<br><br>Hãy dùng bàn phím ABC (hoặc US). Biểu tượng happyTelex trên thanh menu mờ đi và bị vô hiệu hóa khi có bộ gõ tiếng Việt khác đang bật, kể cả bộ gõ mặc định Telex của Apple.<br><br>Không chữ nào bạn gõ được lưu lại hay gửi đi. happyTelex chỉ lưu trên máy này danh sách từ đã học và các ứng dụng bỏ qua. | |
| 38 | Body (English, small grey) | (removed) | |
| 39 | Status, waiting | Đang chờ quyền Trợ năng… | |
| 40 | Button, waiting | Mở Cài Đặt Hệ Thống | |
| 41 | Status, done | ✓ Đã xong. happyTelex đang hoạt động. | |
| 42 | Button, done | Đóng | |
