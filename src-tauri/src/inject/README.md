# Script chèn vào trang

MessDesk chạy một script duy nhất trong trang Messenger (và trong các cửa sổ cuộc gọi mà trang này mở ra), trước các script của chính trang đó. Script được chia thành nhiều phần tại đây, mỗi phần phụ trách một mảng và dùng chung phạm vi một hàm: `build.rs` ghép mọi file `.js` theo thứ tự tên file thành `inject.js`, rồi `webview.rs` chèn vào trang. Nhờ vậy, phần sau dùng được những gì phần trước khai báo, và các số thứ tự ở đầu tên file quy định thứ tự ghép.

| Phần | Chức năng |
|---|---|
| `01-start` | Mở hàm của script; bộ hẹn giờ gốc của trình duyệt; log debug listener; `withRoot` |
| `02-splash` | Màn hình chờ của MessDesk thay cho màn hình của Facebook |
| `03-facebook-modules` | Tinh chỉnh một số module của Facebook khi vừa tải; nút Đóng trong cửa sổ cuộc gọi; màn hình báo lỗi của Messenger |
| `04-privacy` | Ẩn trạng thái đang nhập (Cài đặt của MessDesk) |
| `05-messenger-prefs` | Tải module Facebook theo nhu cầu; tuỳ chọn của Messenger cho cửa sổ Cài đặt |
| `06-routes` | Đường dẫn đoạn chat và các dấu đánh dấu trên `<html>`; đặt con trỏ vào ô soạn tin (không cướp từ ô nhập khác); xử lý link |
| `07-layout` | Bố cục gần giống ứng dụng desktop cũ; dải kéo cửa sổ dưới các nút điều khiển |
| `08-panes` | Kéo đổi kích thước cột danh sách chat và cột chi tiết |
| `09-marks` | Các thuộc tính đánh dấu `data-messdesk-ui` cho theme, nhận diện độc lập với ngôn ngữ giao diện |
| `10-contextmenu` | Chuột phải vào đoạn chat trong danh sách hoặc vào tin nhắn để mở menu (thêm lần nữa: menu của webview) |
| `10-selection` | Vùng cho phép bôi đen; Chọn tất cả; kiểm tra chính tả trong ô nhập (Cài đặt); ảnh đã sao chép dán ra thành ảnh |
| `11-scrollbars` | Thanh cuộn dạng nổi (overlay) |
| `12-viewer` | Trình xem ảnh/video: các nút điều khiển và thu phóng |
| `13-shortcuts` | Phím tắt |
| `14-notifications` | Chuyển thông báo web sang thông báo hệ thống kèm người gửi và đoạn chat; hàm `say` cho lời thoại riêng của MessDesk |
| `15-unread-badge` | Đếm số tin chưa đọc cho Dock và thanh tác vụ |
| `16-read-ahead` | Tải trước các đoạn chat gần đây để mở ngay lập tức |
| `17-pinned-chats` | Ghim đoạn chat lên đầu hộp thư (gộp các ghim đồng bộ từ điện thoại với tuỳ chỉnh cục bộ trên máy tính) |
| `17-theme-hooks` | Các nút, ô tìm kiếm và biểu tượng cảm xúc nhanh mà theme có thể yêu cầu |
| `18-notification-reply` | Xử lý bấm vào thông báo và trả lời nhanh từ thông báo |
| `19-account` | Ảnh đại diện của bạn và menu tài khoản |
| `19-activity` | Báo cho tính năng khoá ứng dụng biết MessDesk đang được sử dụng |
| `19-downloads` | Tải file từ CDN của Facebook và các file chưa có tên; báo khi tải xong kèm nút hiện trong thư mục |
| `19-passkeys` | Giải thích vì sao đăng nhập bằng passkey không hoạt động trong MessDesk và hướng dẫn cách thay thế (#9) |
| `19-recover` | Tự tải lại trang sau khi máy ngủ dậy, khi mất mạng kéo dài, khi báo "Couldn't load chats" hoặc khi chat mã hoá bị kẹt (khi đó khởi động lại MessDesk qua `recover.rs`) |
| `20-theme` | Áp dụng theme đã chọn trong Cài đặt; nhận cài đặt từ MessDesk; đóng hàm |

Script sau khi ghép giống hệt một file đơn trước đây; `node tests/notification-reply.mjs` cũng ghép các phần theo cách tương tự. Để kiểm tra cú pháp của script: `cat src-tauri/src/inject/*.js | node --check`.
