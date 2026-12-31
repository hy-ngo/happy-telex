# Hướng dẫn sử dụng happyTelex

happyTelex là bộ gõ tiếng Việt kiểu Telex cho máy Mac. Dùng Windows thì xem thêm mục [Windows](#windows) ở cuối trang. Bạn gõ tiếng Việt và tiếng Anh tự nhiên, không cần chuyển chế độ. Gõ từ tiếng Anh thì happyTelex giữ nguyên chữ tiếng Anh.

```
tooi cos meeting   →   tôi có meeting
```

## 1. Cài đặt

Cần macOS 12 trở lên, máy chip Apple hoặc Intel.

1. Tải **[happyTelex.dmg](https://github.com/hy-ngo/happy-telex/releases/latest/download/happyTelex.dmg)**. Chỉ tải từ trang GitHub này.
2. Mở file vừa tải, kéo **happyTelex** theo mũi tên vào **Applications** (Ứng dụng).
3. Mở happyTelex từ thư mục Ứng dụng, không mở ngay trong cửa sổ vừa kéo.
4. Lần đầu, macOS sẽ chặn vì app chưa được Apple xác nhận. Bấm **Xong** (Done), đừng bấm "Chuyển vào Thùng rác".
5. Vào **Cài đặt Hệ thống › Quyền riêng tư & Bảo mật**, kéo xuống mục **Bảo mật**, bấm **Vẫn mở** (Open Anyway) rồi nhập mật khẩu máy. Nút này chỉ hiện trong khoảng một giờ sau khi app bị chặn. Không thấy thì mở app lại một lần nữa.

Nếu máy do công ty quản lý, có thể bạn không có quyền bấm nút này.

### Cập nhật lên bản mới

1. Thoát happyTelex: bấm biểu tượng trên thanh menu, chọn **Thoát**.
2. Làm lại các bước trên, chọn **Thay thế** (Replace) khi macOS hỏi.

macOS có thể chặn một lần nữa với bản mới tải. Quyền Trợ năng được giữ, bạn không phải cấp lại.

Dùng bàn phím ABC hoặc US. Với bộ gõ tiếng Việt khác, happyTelex tạm dừng.

## 2. Cấp quyền Trợ năng

happyTelex cần quyền **Trợ năng** (Accessibility) để đọc phím bạn gõ và gõ lại chữ cho bạn.

1. Mở happyTelex. Cửa sổ chào mừng hiện ra. Bấm **Mở Cài Đặt Hệ Thống**.
2. Trong **Quyền riêng tư & Bảo mật › Trợ năng**, bật **happyTelex**. Nếu không thấy tên, bấm **+** rồi chọn happyTelex trong thư mục Ứng dụng.
3. Cửa sổ báo "Đã xong". Không cần khởi động lại.

Nếu đã bật mà vẫn không gõ được, hoặc trước đây bạn từng cài một bản happyTelex khác (tải từ mục Actions hay tự build): thoát happyTelex, xoá nó khỏi danh sách Trợ năng (nút **−**), mở lại rồi làm lại bước 2.

## 3. Cách gõ

Gõ Telex như bình thường. Dấu hiện ngay trong lúc gõ. Khi happyTelex nhận ra từ tiếng Anh, màn hình hiện lại đúng các phím bạn bấm: `what` ngay từ chữ đầu, `is` ngay khi gõ xong, `coordinate` từ chữ `d`. Một số từ như `how`, `now` chỉ đúng sau khi bạn bấm Space.

Khi một chữ cần hai phím giống nhau, gõ cả hai phím liền nhau:

- `theer` → **thể**
- `ddi` → **đi**
- `chaof banj` → **chào bạn**

Các từ tiếng Anh như `there` và `did` luôn được giữ là tiếng Anh.

## 4. Phím Delete để sửa

Khi gõ xong một từ rồi bấm Space hoặc dấu câu, happyTelex chọn một cách viết. Nếu chọn sai, bấm **Delete** ngay sau từ đó. Từ sẽ đổi sang cách viết còn lại, và không chữ nào bị xoá.

- **Ví dụ 1:** gõ `last`, bấm Space. Màn hình hiện **last**. Bấm Delete: thành **lát**.
- **Ví dụ 2:** gõ `this`, bấm Space. Màn hình hiện **this**. Bấm Delete: thành **thí**.
- **Ví dụ 3:** gõ `w`, bấm Space. Màn hình hiện **w**. Bấm Delete: thành **ư**.
- **Ví dụ 4:** gõ `pos`, bấm Space. Màn hình hiện **pó**. Bấm Delete: thành **pos**.

Nếu cách viết còn lại không phải là chữ có nghĩa, từ sẽ không đổi và Delete chỉ xoá dấu cách: `despite` vẫn là **despite**.

Muốn đổi lại, bấm Space rồi Delete. Với `last`: Delete ra **lát**, Delete tiếp xoá dấu cách, Space rồi Delete ra **last**.

**Gõ trượt phím (đang thử).** Từ dài từ 5 phím, sai đúng một phím bên cạnh, sẽ tự sửa khi bấm Space: `reqyest` thành **request**, `khpong` thành **không**, `trore` thành **trở**. Bấm Delete ngay sau đó để lấy lại chữ đã gõ. Bản Windows chưa có.

## 5. Máy học như thế nào

Nếu bạn đổi cùng một từ theo cùng một hướng hai lần, happyTelex sẽ nhớ cách viết đó. Các lần sau, từ đó được viết theo cách bạn chọn.

Xem danh sách trong menu **Từ đã học**. Chọn **Quên từ này** để bỏ một từ, hoặc **Xóa tất cả** để xoá hết. Danh sách chỉ lưu trên máy này.

## 6. Bỏ qua một ứng dụng

Trong Terminal, trình quản lý mật khẩu hay game, happyTelex không gõ tiếng Việt. Để thêm ứng dụng khác:

1. Chuyển sang ứng dụng đó.
2. Bấm biểu tượng happyTelex trên thanh menu, chọn **Ứng dụng bỏ qua › Thêm "tên ứng dụng"**.

Để bỏ, chọn tên ứng dụng trong **Ứng dụng bỏ qua** rồi chọn **Bỏ khỏi danh sách**.

## 7. Tắt tạm thời

Bấm biểu tượng happyTelex trên thanh menu và bỏ dấu chọn ở **Bật happyTelex**. Biểu tượng mờ đi và mọi phím được gõ như bình thường, không có Telex. Bấm lại mục đó để bật. Mỗi khi mở lại ứng dụng hoặc khởi động lại máy, happyTelex luôn bật.

Muốn tắt hẳn trong một ứng dụng nào đó thì dùng **Ứng dụng bỏ qua** (mục 6).

## 8. Quyền riêng tư

happyTelex không lưu và không gửi đi chữ nào bạn gõ. Trong ô nhập mật khẩu, happyTelex không can thiệp (bản Windows thì khác, xem mục [Windows](#windows)). Trên máy chỉ lưu hai danh sách nhỏ: **từ đã học** và **ứng dụng bỏ qua**.

## 9. Những điều chưa hoàn hảo

- Nếu gửi tin nhắn bằng chuột mà từ cuối là tiếng Anh đang hiện sai (như `how`), hãy bấm Space trước khi gửi. Enter và Cmd+Enter thì tự sửa.
- Từ tiếng Anh trùng với từ tiếng Việt, như `max` hay `car`, có thể bị viết thành tiếng Việt khi nằm giữa câu tiếng Việt: `giá max` thành **giá mã**. Bấm Delete để đổi lại.
- Ở đầu câu, hoặc sau một chữ tiếng Anh, máy có thể chọn sai. Bấm Delete để sửa.
- Một số từ tiếng Việt ít gặp, như **bú**, **tã**, **lơ**, có thể thành tiếng Anh. Đổi cùng một từ hai lần để máy nhớ.
- Tên riêng có thể bị đổi: `Lars` thành **Lá**. Gõ hai phím cuối giống nhau để giữ tên: `Larss` thành **Lars**. Cái giá là tên thật kết thúc bằng hai chữ giống nhau sẽ mất một chữ, ví dụ Voss thành Vos.
- Sau Enter hoặc Tab, Delete chỉ sửa được trong một số ứng dụng như TextEdit, Notes và Safari. Trong Chrome, Slack, Zalo và VS Code, Delete thường chỉ xoá như bình thường.

## Windows

Bản Windows đang thử nghiệm. Tải file **happyTelex-Setup** ở trang [Releases](https://github.com/hy-ngo/happy-telex/releases), mục **cho Windows**. Cách gõ, cách học từ và menu giống bản Mac (mục 3 đến 9). Phím **Delete** trong hướng dẫn này là phím **Backspace** trên bàn phím Windows.

Cần Windows 10 (bản 1809 trở lên) hoặc Windows 11, máy Intel hoặc AMD 64-bit.

**Cài đặt**

1. Mở file **happyTelex-Setup**. Windows có thể báo "Windows protected your PC" vì app chưa được ký. Bấm **More info**, rồi **Run anyway**.
2. Bấm **Cài đặt**. Không cần quyền quản trị.
3. Biểu tượng happyTelex nằm ở góc phải thanh tác vụ. Nếu không thấy, bấm mũi tên **^**. Muốn luôn thấy, kéo biểu tượng từ đó ra thanh tác vụ.

**Cần biết**

- Thoát UniKey, EVKey hoặc OpenKey trước khi dùng. Khi một trong các bộ gõ này đang chạy, happyTelex tạm dừng.
- Dùng bàn phím US. Với bộ gõ Telex có sẵn của Windows, happyTelex tạm dừng.
- Trong ứng dụng chạy bằng quyền quản trị, happyTelex không gõ tiếng Việt được.
- **Ô mật khẩu vẫn gõ Telex.** Mật khẩu có chữ giống cách gõ Telex có thể bị đổi: `Minhs` thành `Mính`. Bạn chỉ thấy dấu chấm nên không nhận ra, và đăng nhập sẽ báo sai. Khi đó, tắt **Bật happyTelex** trong menu rồi gõ lại, hoặc thêm ứng dụng đó vào **Ứng dụng bỏ qua**. happyTelex không học và không lưu từ nào trong ô mật khẩu.
- Một số ứng dụng không cho happyTelex biết chữ trong ô đang gõ. Ở đó bạn vẫn đổi từ được bằng Backspace, nhưng happyTelex không nhớ lựa chọn của bạn.
- Gỡ cài đặt trong **Cài đặt Windows › Ứng dụng**.
