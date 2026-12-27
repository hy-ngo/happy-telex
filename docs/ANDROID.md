# happyTelex cho Android (bản thử đầu tiên)

Trên Android, happyTelex là một bàn phím. Bạn bật nó trong Cài đặt của Android rồi chọn nó như mọi bàn phím khác. Cách gõ giống bản Mac: gõ Telex, từ tiếng Anh tự trả lại chữ gốc, và nhấn Xóa ngay sau một từ để đổi qua lại.

Đây là bản thử, chưa có trên Play Store.

## 1. Tải file .apk

1. Mở trang **Actions** của kho mã trên GitHub, chọn workflow **Build Android app**.
2. Chọn lần chạy mới nhất có dấu tích xanh.
3. Kéo xuống phần **Artifacts**, tải **Happy-Telex-Android-…** (cần đăng nhập GitHub). File tải về là một file .zip.
4. Giải nén để lấy file **happyTelex.apk**.

## 2. Cài trên điện thoại

1. Chép file .apk vào điện thoại (qua Google Drive, Zalo, cáp USB...).
2. Mở file đó. Android sẽ hỏi có cho phép cài ứng dụng từ nguồn này không: chọn **Cài đặt** rồi bật **Cho phép từ nguồn này**, sau đó quay lại và chọn **Cài đặt**.
3. Nếu Google Play Protect cảnh báo ứng dụng lạ, chọn **Vẫn cài đặt**. Cảnh báo này có thể hiện vì ứng dụng không đến từ Play Store.

Các bản build được ký bằng cùng một khóa phát hành, nên bản mới cài đè lên bản cũ và giữ danh sách từ đã học. Riêng các bản cũ ký bằng khóa thử (trước khi có khóa phát hành) phải gỡ một lần rồi cài lại, danh sách từ đã học sẽ mất. Android cũng không cho cài đè bản có số build thấp hơn bản đang dùng.

## 3. Bật và chọn bàn phím

1. Mở ứng dụng **happyTelex** vừa cài.
2. Nhấn **1. Bật bàn phím happyTelex** và bật **happyTelex** trong danh sách. Android sẽ cảnh báo bàn phím có thể đọc những gì bạn gõ: đây là cảnh báo chung cho mọi bàn phím. happyTelex không xin quyền truy cập internet, không lưu và không gửi đi bất cứ chữ nào bạn gõ.
3. Quay lại ứng dụng, nhấn **2. Chọn happyTelex làm bàn phím**.
4. Gõ thử vào ô có sẵn trong ứng dụng.

Đường đi có thể khác một chút tùy máy, thường là **Cài đặt › Hệ thống › Bàn phím** (hoặc **Ngôn ngữ và bàn phím**).

## 4. Cách dùng

- Gõ Telex như bình thường: `tooi cos meeting ` thành "tôi có meeting ". Dấu hiện ngay trong lúc gõ. Khi bàn phím nhận ra từ tiếng Anh, nó hiện lại đúng các phím bạn nhấn: `what` ngay từ chữ đầu, `is` ngay khi gõ xong, `coordinate` từ chữ `d`. Một số từ như `how`, `now` chỉ đúng sau khi bạn nhấn phím cách.
- Nút Gửi gửi đi đúng những gì đang hiện. Nếu từ cuối là tiếng Anh mà đang hiện sai, nhấn phím cách trước khi gửi.
- Gõ `w` một mình thì ra **w**. Nhấn phím cách rồi **Xóa** để đổi thành **ư**.
- Nhấn **Xóa** một lần ngay sau một từ để đổi giữa tiếng Việt và tiếng Anh (`last ` rồi Xóa thành "lát "). Đổi hai lần cho cùng một từ thì bàn phím nhớ lựa chọn của bạn.
- **Gõ trượt phím (đang thử):** từ dài từ 5 phím, sai đúng một phím bên cạnh, sẽ tự sửa khi nhấn phím cách: `reqyest` thành "request", `khpong` thành "không". Nhấn **Xóa** ngay sau đó để lấy lại chữ đã gõ.
- Muốn gõ không có Telex: đổi sang bàn phím khác bằng phím quả địa cầu, hoặc nhấn giữ phím cách (hay nhấn giữ phím quả địa cầu) để chọn trong danh sách.
- Ô mật khẩu, ô số, ô số điện thoại và ô ngày: bàn phím không đổi chữ, phím cách ghi "Không gõ Telex ở ô này".
- **Vùng chạm thông minh (đang thử):** khi bạn chạm sát mép một phím mà chữ đó không tạo được từ Việt hay Anh nào, bàn phím gõ phím bên cạnh nếu phím đó hợp lệ. Nếu nó chọn sai (thường là tiếng lóng hay tên riêng), xóa chữ đó rồi gõ lại: lần này bàn phím gõ đúng phím bạn chạm. Không hoạt động ở ô mật khẩu và ô số. Vị trí chạm không được lưu.
- Xóa danh sách từ đã học trong ứng dụng happyTelex.

## Quay lại happyTelex từ bàn phím khác

Bàn phím khác, như bàn phím Samsung, có thể không có phím đổi bàn phím. Có hai cách quay lại:

1. **Ô "Đổi bàn phím" trong Cài đặt nhanh.** Mở ứng dụng happyTelex, nhấn **3. Thêm ô "Đổi bàn phím" vào Cài đặt nhanh** (Android 13 trở lên thêm được ngay; máy cũ hơn thì vuốt xuống hai lần từ đầu màn hình, chạm biểu tượng bút chì và kéo ô vào). Sau đó, ở bất cứ đâu: vuốt xuống, chạm **Đổi bàn phím**, chọn **happyTelex**.
2. **Nút bàn phím trên thanh điều hướng (máy Samsung, không cần ứng dụng).** Vào **Cài đặt › Quản lý chung › Danh sách bàn phím và mặc định**, bật **Nút bàn phím trên thanh điều hướng** (máy để tiếng Anh: **Settings › General management › Keyboard list and default › Keyboard button on navigation bar**). Khi đang gõ, một nút nhỏ hiện ở góc dưới màn hình để chọn bàn phím. Tên và vị trí mục này có thể khác một chút tùy phiên bản One UI.

## Giới hạn của bản thử

- Chỉ có bàn phím QWERTY (có hàng số ở trên) và một trang ký hiệu. Chưa có gợi ý từ, emoji, nhấn giữ để ra dấu, giọng nói hay giao diện riêng.
- Chưa thử trên điện thoại thật, chỉ thử trên máy ảo Android trong lúc build.

## Build từ mã nguồn (cho người phát triển)

Cần JDK 17, Android SDK và NDK 27.2.12479018, Rust với ba target Android:

```
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cd android
./gradlew testDebugUnitTest assembleRelease
```

File cho điện thoại ra ở `android/app/build/outputs/apk/release/app-release.apk` (bản thu gọn, chỉ cho chip ARM, D60). Bài thử trên máy ảo x86_64: `./gradlew connectedEmulatorTestAndroidTest` (bản thu gọn như bản cho điện thoại). Bản `assembleDebug` dùng khi phát triển.

`assembleRelease` ký bằng khóa phát hành khi có hai biến môi trường `HAPPYTELEX_KEYSTORE` (đường dẫn tới file khóa) và `HAPPYTELEX_KEYSTORE_PASSWORD`; nếu không có, nó ký bằng khóa debug của máy bạn (D63).
