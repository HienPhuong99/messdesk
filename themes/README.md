# Theme cho MessDesk

Theme thay đổi giao diện của Messenger bên trong MessDesk. Mỗi theme chỉ là một file CSS: MessDesk chèn nó vào trang, và bạn chọn trong **Cài đặt › Theme**. Messenger vẫn chạy bên dưới nên mọi tính năng đều hoạt động bình thường. Zalo, WhatsApp và Teams đã được đóng gói sẵn cùng MessDesk. Bạn có thể tự thêm theme của riêng mình, và gửi đóng góp để mọi người cùng dùng.

## Dùng file theme

1. Vào **Cài đặt › Theme › Thêm…** rồi chọn file `.css`. MessDesk sẽ kiểm tra file, lưu một bản sao và chọn áp dụng ngay. Bấm **Xoá** để gỡ theme đang chọn.
2. Bản sao được lưu trong thư mục dữ liệu của MessDesk, đặt tên theo file gốc:

   | Hệ điều hành | Thư mục |
   |---|---|
   | macOS | `~/Library/Application Support/io.github.hienphuong99.messdesk/themes/` |
   | Windows | `%APPDATA%\io.github.hienphuong99.messdesk\themes\` |
   | Linux | `~/.local/share/io.github.hienphuong99.messdesk/themes/` |

3. Khi đang viết hoặc chỉnh sửa theme, hãy sửa trực tiếp bản sao trong thư mục trên (hoặc build thẳng vào đó) rồi bấm **Tải lại** (`Cmd+R` trên macOS, `Ctrl+R` trên Windows và Linux). MessDesk đọc lại file mỗi lần tải trang, không cần build lại cả ứng dụng.

Theme thuần tuý chỉ là CSS: dung lượng tối đa 2 MB, không có `@import`, và không dùng `url()` ngoài dạng `data:` để không thể tải thêm hay gửi dữ liệu ra ngoài. Hình ảnh, icon và phông chữ phải nhúng trực tiếp vào file dưới dạng URL `data:`. MessDesk sẽ từ chối file nào vi phạm các quy tắc này.

File theme bắt đầu bằng phần chú thích khai báo tên và bảng màu xem trước:

```css
/* MessDesk theme
   name: Theme của tôi
   preview: #f3f6f6 #ffffff #eef3f2 #0f8b7d #ffffff
*/
```

`preview` gồm năm mã màu cho thẻ xem trước của theme trong Cài đặt: cột bên trái, danh sách chat, khung chat, tin nhắn của bạn, tin nhắn của người khác. Chỉ thêm `mode: light` nếu theme không có bảng màu tối: khi đó MessDesk sẽ giữ lớp Messenger nền dưới ở chế độ sáng.

## Tự tạo theme

**Đổi màu theo ý riêng** (giữ bố cục của Messenger, đổi màu mới, bo tròn bóng chat hơn…): sao chép [`starter/starter.css`](starter/starter.css), chỉnh các token màu sáng và tối ở đầu file, rồi thêm vào như hướng dẫn trên. Chú thích trong file giải thích từng biến tô màu cho phần nào.

**Mô phỏng giao diện ứng dụng khác** (Discord, Slack, Telegram, messenger.com cũ…): repo có sẵn skill cho coding agent trong [`.claude/skills/messdesk-theme/`](../.claude/skills/messdesk-theme/SKILL.md). Mở repo trong Claude Code (hoặc trỏ agent khác tới thư mục đó), nói tên ứng dụng và gửi kèm ảnh chụp màn hình của ứng dụng đó (cả sáng và tối nếu có). Agent có thể làm việc chỉ từ ảnh chụp, hoặc tự đo trên bản web thật nếu bạn đang đăng nhập ứng dụng đó trong Chrome. Nó sẽ tạo theme dưới `themes/<app>/` và kiểm tra trực tiếp trong MessDesk.

Danh sách những gì theme có thể tác động (các thuộc tính đánh dấu của MessDesk trên trang, biến màu của Messenger, các nút theme có thể vẽ và các hành động MessDesk chạy hộ: `account`, `settings`, `chats`, `contacts`, `cloud`; cùng các điểm cần tránh) nằm trong [`hooks.md`](../.claude/skills/messdesk-theme/hooks.md).

## Cấu trúc thư mục `themes/`

| Thư mục | Nội dung |
|---|---|
| `starter/` | Theme mẫu gọn nhẹ để sao chép: bố cục Messenger với bảng màu của bạn |
| `whatsapp/` | Mã nguồn theme WhatsApp: `whatsapp.src.css` với các placeholder `{{…}}`, icon, hoạ tiết nền chat, phông chữ và script `build.py` |
| `teams/` | Mã nguồn theme Teams theo cách tương tự, kèm Fluent Emoji (`emoji/`) và `NOTES.md` (ánh xạ từng thành phần và những điểm Messenger không có) |
| `tools/` | Công cụ lấy màu từ ảnh chụp màn hình, probe cho bản debug, chụp ảnh demo ([README](tools/README.md)) |

Các theme đã build sẵn đi kèm MessDesk nằm trong `src-tauri/themes/`. Để build lại một theme, chạy `python3 themes/whatsapp/build.py` (hoặc `teams/`): nếu không truyền tham số, lệnh sẽ ghi ra `src-tauri/themes/<name>.css` (giống hệt từng byte nếu không có gì thay đổi). Có thể truyền đường dẫn đích để build thẳng ra nơi khác, chẳng hạn thư mục dữ liệu ở bảng trên. Riêng theme Zalo không có file nguồn ở đây: `src-tauri/themes/zalo.css` được chỉnh sửa trực tiếp bằng tay.

Dữ liệu đo đạc và ảnh chụp màn hình tham chiếu của theme (`themes/<app>/spec/`) không được commit lên git vì chúng lấy từ tài khoản thật của người dùng.

## Gửi đóng góp theme

Fork repo, tạo theme, và mở pull request kèm theo:

- Mã nguồn trong `themes/<app>/` (cùng `build.py` nếu dùng placeholder), và file đã build ở `src-tauri/themes/<app>.css` dưới 2 MB;
- Thêm theme vào `BUILT_IN` trong `src-tauri/src/themes.rs`, đảm bảo `cargo test themes` (chạy trong `src-tauri/`) vượt qua;
- Ảnh chụp màn hình theme chạy trong MessDesk, cả chế độ sáng và tối, chỉ hiển thị nội dung demo hoặc đoạn chat thử nghiệm của riêng bạn: tuyệt đối không lộ tên, ảnh đại diện hay tin nhắn của người khác;
- Nguồn gốc của các icon, hình ảnh, phông chữ đã dùng kèm giấy phép tương ứng.

Người bảo trì sẽ lo các phần còn lại: icon ứng dụng đi theo theme, website và phát hành. Không tự tăng số phiên bản.

## Giấy phép

Roboto (trong `whatsapp/`) dùng giấy phép Apache License 2.0. Fluent Emoji (trong `teams/emoji/`) dùng giấy phép MIT, đính kèm trong `LICENSE-fluentui-emoji`. Các icon, logo và hoạ tiết của WhatsApp, Teams và Zalo thuộc sở hữu của chủ quản tương ứng và chỉ dùng tại đây để tái hiện giao diện của chính các ứng dụng đó. Khi làm theme mới, hãy ưu tiên icon và phông chữ có giấy phép mở (Fluent UI System Icons, Material Symbols, phông chữ theo OFL hoặc Apache), không bao giờ đóng gói phông chữ độc quyền (Segoe UI, SF, hoặc phông riêng của doanh nghiệp), và ghi rõ nguồn gốc mọi tài nguyên trong pull request.
