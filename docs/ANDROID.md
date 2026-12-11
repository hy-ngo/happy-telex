# happyTelex cho Android (bản thử đầu tiên)

Trên Android, happyTelex là một bàn phím. Bạn bật nó trong Cài đặt của Android rồi chọn nó như mọi bàn phím khác. Cách gõ giống bản Mac: gõ Telex, từ tiếng Anh tự trả lại chữ gốc, và nhấn Xóa ngay sau một từ để đổi qua lại.

Đây là bản thử, chưa có trên Play Store.

## 1. Tải file .apk

1. Mở trang **Actions** của kho mã trên GitHub, chọn workflow **Build Android app**.
2. Chọn lần chạy mới nhất có dấu tích xanh.
3. Kéo xuống phần **Artifacts**, tải **Happy-Telex-Android-…** (cần đăng nhập GitHub). File tải về là một file .zip.
4. Giải nén để lấy file **happyTelex-debug.apk**.

## 2. Cài trên điện thoại

1. Chép file .apk vào điện thoại (qua Google Drive, Zalo, cáp USB...).
2. Mở file đó. Android sẽ hỏi có cho phép cài ứng dụng từ nguồn này không: chọn **Cài đặt** rồi bật **Cho phép từ nguồn này**, sau đó quay lại và chọn **Cài đặt**.
3. Nếu Google Play Protect cảnh báo ứng dụng lạ, chọn **Vẫn cài đặt**. Cảnh báo này có vì bản thử được ký bằng khóa thử của máy build, không phải khóa phát hành.

Mỗi bản build mới có thể dùng một khóa thử khác. Nếu Android báo không cài đè được, hãy gỡ bản cũ rồi cài bản mới (danh sách từ đã học sẽ mất).

## 3. Bật và chọn bàn phím

1. Mở ứng dụng **happyTelex** vừa cài.
2. Nhấn **1. Bật bàn phím happyTelex** và bật **happyTelex** trong danh sách. Android sẽ cảnh báo bàn phím có thể đọc những gì bạn gõ: đây là cảnh báo chung cho mọi bàn phím. happyTelex không xin quyền truy cập internet, không lưu và không gửi đi bất cứ chữ nào bạn gõ.
3. Quay lại ứng dụng, nhấn **2. Chọn happyTelex làm bàn phím**.
4. Gõ thử vào ô có sẵn trong ứng dụng.

Đường đi có thể khác một chút tùy máy, thường là **Cài đặt › Hệ thống › Bàn phím** (hoặc **Ngôn ngữ và bàn phím**).

## 4. Cách dùng

- Gõ Telex như bình thường: `tooi cos meeting ` thành "tôi có meeting ".
- Nhấn **Xóa** một lần ngay sau một từ để đổi giữa tiếng Việt và tiếng Anh (`last ` rồi Xóa thành "lát "). Đổi hai lần cho cùng một từ thì bàn phím nhớ lựa chọn của bạn.
- Muốn gõ không có Telex: đổi sang bàn phím khác bằng phím quả địa cầu, hoặc nhấn giữ phím cách.
- Ô mật khẩu, ô số, ô số điện thoại và ô ngày: bàn phím không đổi chữ, phím cách ghi "Không gõ Telex ở ô này".
- Xóa danh sách từ đã học trong ứng dụng happyTelex.

## Giới hạn của bản thử

- Chỉ có bàn phím QWERTY và một trang số, ký hiệu. Chưa có gợi ý từ, emoji, nhấn giữ để ra dấu, giọng nói hay giao diện riêng.
- Chưa thử trên điện thoại thật, chỉ thử trên máy ảo Android trong lúc build.

## Build từ mã nguồn (cho người phát triển)

Cần JDK 17, Android SDK và NDK 27.2.12479018, Rust với ba target Android:

```
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cd android
./gradlew testDebugUnitTest assembleDebug
```

File ra ở `android/app/build/outputs/apk/debug/app-debug.apk`. Bài thử trên máy ảo hoặc điện thoại đang cắm: `./gradlew connectedDebugAndroidTest`.
