# Hướng dẫn sử dụng

**MessDesk** là app chat Facebook Messenger trên máy tính Windows, giao diện giống
Zalo PC. MessDesk là bản fork của [fMess](https://github.com/toanbku/fmess) (tác giả
Toan Ho). App không liên kết với Meta hay Zalo.

## 1. Cài đặt

1. Tải file `MessDesk-windows-setup.exe` ở mục [Releases](../../releases/latest) rồi
   mở nó. Nếu bạn tự build thì file nằm ở
   `src-tauri\target\release\bundle\nsis\`.
2. Nếu Windows hiện **"Windows protected your PC"**, bấm **More info** rồi
   **Run anyway**. Cảnh báo này xuất hiện vì app chưa có chữ ký số, không phải
   vì app có virus.
3. Nếu app báo thiếu **WebView2 Runtime**, cài nó từ
   [trang của Microsoft](https://developer.microsoft.com/microsoft-edge/webview2)
   (chọn bản *Evergreen*). Windows 10 và 11 thường đã có sẵn.

> Máy đã cài fMess bản gốc vẫn cài thêm MessDesk được: hai app có thư mục, đăng
> nhập và cài đặt riêng, không đè lên nhau.

## 2. Đăng nhập

- Đăng nhập bằng **tài khoản Facebook** trên trang đăng nhập của chính Facebook
  hiện trong cửa sổ app. App không lưu và không nhìn thấy mật khẩu của bạn.
- Tài khoản chỉ dùng Messenger mà không có Facebook thì không đăng nhập được,
  vì Meta đã đóng messenger.com.
- Lần đầu mở, nếu các đoạn chat mã hoá đầu-cuối trống trơn, hãy nhập **mã PIN
  Messenger** khi được hỏi để lịch sử chat hiện lại.

Ở lần mở đầu tiên app đã dùng sẵn **giao diện Zalo** và tắt kiểm tra chính tả,
để chữ tiếng Việt không bị gạch đỏ.

## 3. Cột bên trái kiểu Zalo

| Nút | Vị trí | Chức năng |
|---|---|---|
| Ảnh đại diện | Trên cùng | Mở menu tài khoản: Cài đặt, Đăng xuất |
| Tin nhắn | Trên | Quay về danh sách chat, hoặc về đoạn chat bạn đang xem dở |
| Danh bạ | Trên | Tìm người để nhắn tin mới (giống `Ctrl+N`) |
| Cloud của tôi | Dưới | Mở đoạn chat với chính bạn, dùng để lưu ghi chú, link, ảnh |
| Cài đặt | Dưới cùng | Mở cửa sổ Cài đặt |

Ô vuông sáng trên cột trái cho biết bạn đang ở mục **Tin nhắn** hay **Cloud của tôi**.

## 4. Phím tắt

Bấm **`Ctrl+/`** trong app để xem toàn bộ phím tắt. Các phím hay dùng nhất:

| Phím | Chức năng |
|---|---|
| `Ctrl+Alt+M` | Mở MessDesk từ bất kỳ app nào; bấm lần nữa để ẩn (đổi hoặc tắt ở Cài đặt › Chung) |
| `Ctrl+K` | Tìm đoạn chat |
| `Ctrl+N` | Tin nhắn mới |
| `Ctrl+1` … `Ctrl+9` | Mở đoạn chat thứ 1 … 9 |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Chuyển sang đoạn chat kế tiếp / trước đó |
| `Ctrl+Shift+H` | Về danh sách chat |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Phóng to / thu nhỏ / về cỡ mặc định |
| `Ctrl+,` | Mở Cài đặt |
| `Ctrl+L` | Khoá MessDesk ngay (cần đặt mật khẩu ở Cài đặt › Khoá ứng dụng) |
| `Ctrl+R` | Tải lại Messenger khi bị đơ |
| `F11` | Toàn màn hình |

## 5. Thông báo và tin chưa đọc

- Có tin mới thì Windows hiện thông báo. Nếu bạn đang dùng app khác, nút MessDesk
  trên thanh tác vụ sẽ **nhấp nháy**.
- Biểu tượng trên thanh tác vụ hiện **số đoạn chat chưa đọc** (1–9, nhiều hơn
  thì `9+`). Đưa chuột lên biểu tượng ở khay hệ thống (góc phải dưới) sẽ thấy
  "N tin chưa đọc".
- Bấm nút **X** chỉ ẩn app xuống khay hệ thống, app vẫn nhận tin. Muốn thoát hẳn
  thì bấm chuột phải vào biểu tượng ở khay rồi chọn **Thoát MessDesk**.

## 6. Thao tác với ảnh

- **Chuột phải vào ảnh → Sao chép ảnh**, rồi dán (`Ctrl+V`) vào Zalo, Word,
  Paint… Chuột phải thêm lần nữa vào cùng ảnh sẽ ra menu gốc của trình duyệt.
- Trong trình xem ảnh: nhấp đúp hoặc chụm hai ngón trên touchpad để phóng to.

## 7. Cài đặt nên biết

Mở bằng nút **Cài đặt** ở cuối cột trái, hoặc bấm `Ctrl+,`.

| Mục | Tác dụng |
|---|---|
| Chung › Mở MessDesk khi đăng nhập máy | Tự mở app khi bật máy. Công tắc này khớp với Task Manager › Startup |
| Chung › Mở ở chế độ chạy nền | Khi tự mở, app nằm sẵn ở khay hệ thống, không hiện cửa sổ |
| Chung › Phím tắt mở MessDesk | Mặc định `Ctrl+Alt+M`; đổi sang `Ctrl+Shift+M`, `Ctrl+Alt+Z` hoặc Tắt. Nếu app khác đang dùng tổ hợp đó, Cài đặt sẽ hiện dòng chữ đỏ báo lỗi |
| Thông báo › Hiện người gửi và nội dung | Tắt đi thì thông báo chỉ ghi "Tin nhắn mới", tiện khi ở văn phòng |
| Quyền riêng tư › Ẩn trạng thái đang nhập | Người khác không thấy "đang nhập…" khi bạn soạn tin |
| Quyền riêng tư › Che thông tin nhạy cảm | Che tên, nội dung và ảnh, dùng khi chụp hoặc chia sẻ màn hình |
| Khoá ứng dụng › Mật khẩu | Khoá MessDesk như màn hình điện thoại: hỏi mật khẩu khi mở app và sau một lúc không dùng (Tự khoá sau: 30 giây đến 1 giờ). Khoá ngay bằng `Ctrl+L` hoặc menu ở khay hệ thống. Khi khoá, thông báo chỉ ghi "Tin nhắn mới". Quên mật khẩu thì MessDesk đăng xuất Facebook và gỡ khoá |
| Khoá ứng dụng › Xoá thông báo khi khoá chủ động / khi tự khoá | Khi khoá, gỡ các thông báo đã hiện (có tên người gửi và nội dung) khỏi danh sách thông báo của Windows/macOS, để người khác không đọc được ở đó. Bật sẵn cả hai |
| Giao diện › Theme | Zalo, WhatsApp, Teams, hoặc giao diện Messenger gốc, mỗi loại có bản sáng và tối |
| Giao diện › Chế độ tối | Sáng, tối, hoặc Tự động theo Windows |
| Giao diện › Phông chữ / Cỡ chữ | Đổi phông và cỡ chữ cho dễ đọc |

## 8. Gặp lỗi thì làm gì

| Hiện tượng | Cách xử lý |
|---|---|
| Danh sách chat trắng, không tải | Bấm `Ctrl+R`. App cũng tự tải lại sau khi máy ngủ dậy hoặc có mạng trở lại |
| Giao diện Zalo bị lệch sau một thời gian | Facebook vừa đổi trang web. Chờ bản cập nhật của app; tạm thời có thể đổi sang theme Messenger gốc |
| Không có thông báo | Kiểm tra Cài đặt › Thông báo › **Thử thông báo**, và Windows Settings › System › Notifications |
| `Ctrl+Alt+M` không có tác dụng | Có app khác đang dùng tổ hợp này. Đổi sang tổ hợp khác trong Cài đặt › Chung |
| Bị đưa ra trang Facebook | App tự quay về trang tin nhắn. Nếu không tự về, bấm `Ctrl+Shift+H` |

## 9. An toàn tài khoản

- App chỉ mở trang facebook.com/messages chính chủ, giống như một tab trình duyệt.
  App không dùng API không chính thức và không tự động gửi tin thay bạn.
- Chỉ tải app từ trang Releases của repo này. Đừng tải các bản "Facebook bot" hay
  "Messenger tool" lạ trên GitHub, vì nhiều bản trong số đó chứa mã độc.
