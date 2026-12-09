# Theme Teams: ghi chú

Được dựng ngày 2026-11-02 từ `spec/` đo trên tài khoản của người bảo trì (`teams.live.com/v2`, các token Fluent UI v9; không đưa vào git vì chứa ảnh chụp đoạn chat thật). `teams.src.css` + `icons.json` + `emoji/emoji.css` (Fluent Emoji, MIT, từ agent emoji) → `python3 build.py` → `src-tauri/themes/teams.css` (429 KB, trong đó 338 KB là emoji).

## Ánh xạ thành phần

| Teams | Hook của Messenger / MessDesk | Cách thực hiện |
|---|---|---|
| Cửa sổ #ebebeb / #0a0a0a | `html`, `body`, phần tử cha của nav | `--tm-window` |
| Thanh tiêu đề, 48px | `html[data-messdesk-chats]::before` (dải nền, z-index 0), `--header-height: 48px` trong giao diện chat; dải kéo trên macOS cao 48px và chừa khoảng trống cho ô tìm kiếm | các nút cửa sổ giữ nguyên tại vị trí macOS đặt |
| Ô tìm kiếm trên thanh tiêu đề, căn giữa | `#messdesk-search-box` của riêng MessDesk (`--messdesk-search-box: 1`), chuyển focus vào ô nhập của Messenger; ô gốc vẫn ở trong danh sách nhưng gập lại cho đến khi dùng (dùng `position: fixed` nhìn ổn trên ảnh chụp nhưng WebKit cắt mất trên màn hình thật) | cao 32px, bo góc 8px, rộng tối đa 468px; hiện chữ "Search" khi Facebook dùng tiếng Anh |
| Nút "…" (Settings and more) + ảnh đại diện kèm trạng thái, góc trên phải | `--messdesk-window-buttons: settings -53 8 32, account -12 8 32` (hook mới trong `inject.js`), ảnh vẽ trên `body::before` | mở Cài đặt / menu tài khoản của MessDesk; khi rê chuột = viên thuốc trắng 70% kiểu Teams |
| Thanh ứng dụng, 68px: logo Teams ở trên cùng (các nút cửa sổ giữ hàng tiêu đề của nó), Chat đang chọn (icon tô chuyển sắc), Meet, People, Communities, Calendar, Activity | `[data-messdesk-list]` `padding-left: 68px`, `::before` (màu nền, ô khi rê chuột), `::after` (một lớp mask); `--messdesk-buttons` cho hiệu ứng hover | icon nét mảnh màu #242424 (`colorNeutralForeground1` của Teams, đã đo), Copilot dùng ảnh màu của Teams (`assets/copilot.png`, xuất từ chính ảnh của Teams, 48px); khi rê chuột: nền trắng, icon tô chuyển sắc, tooltip nền trắng kèm tên mục của Teams (`data-messdesk-hover`); các nút phụ không thực thi hành động |
| Nút bật/tắt thanh bên (thanh tiêu đề) | `sidebar` trong `--messdesk-window-buttons`, `body::after` | gập hẳn thanh ứng dụng như Teams (`data-messdesk-sidebar-collapsed`): ẩn dải cột, logo, icon, badge và tooltip; danh sách chat bắt đầu ngay từ mép cửa sổ |
| Badge chưa đọc trên Chat | `html[data-messdesk-unread]::after` | bộ đếm màu đỏ ở góc icon |
| Hàng tiêu đề "Chat" (61px), các icon, đường kẻ dưới | hàng chứa `#messdesk-account`, `h1`, `[data-messdesk-ui="list-menu"]` (`more-horizontal-20`: mở menu của Messenger), `a[href="/messages/new/"]` (`compose-20`) | chữ 18px/700 cách lề 32px; hiện "Chat" khi Facebook dùng tiếng Anh, ngôn ngữ khác giữ tiêu đề của Messenger |
| Hàng thẻ lọc (41px), đường kẻ dưới | `[role="tab"]` và hàng chứa nó | viên thuốc 24px, đường kẻ #d1d1d1, cách lề 32px; thẻ đang chọn tô màu thương hiệu |
| Hàng đoạn chat | `[role="row"] a[role="link"]` | cao 52px, ảnh đại diện 36px (`zoom`), chữ 14/12px; thời gian nằm bên phải cùng hàng với tên (ẩn dấu " · ", biến mất khi rê chuột); đoạn đã đọc nền xám (`:not(:has([role="button"]))` = không có chấm chưa đọc), đang chọn nền trắng, rê chuột trắng 70% + viền |
| Thẻ khung chat | `[role="main"]` | nền trắng, bo góc 10px, `shadow8`, cách mép cửa sổ 8px |
| Tiêu đề đoạn chat | `chat-header`, `audio-call`, `video-call`, `info` | tên đậm 20px, ảnh đại diện 32px; nút video đứng trước nút gọi thoại với màu tím thương hiệu (tô đặc), vạch ngăn, icon "more" cho nút thông tin |
| Bong bóng tin nhắn | các biến `--chat-*` | bo góc 12px, padding 8/12, chữ 14/20; tin của bạn #e8ebfa / #2b2b40, của họ #f5f5f5 / #1f1f1f |
| Tên người gửi (trong nhóm) | `[data-scope="messages_table"] h4 span` | 12px #616161 |
| Mốc ngày | `[data-scope="date_break"]` | chữ xám 12px đơn giản |
| Biểu tượng cảm xúc (reactions) | viên thuốc dưới bong bóng (theo cấu trúc DOM) + Fluent Emoji | viên thuốc trắng, viền 1px #e0e0e0 |
| Đã xem (seen) | ảnh nhỏ 14px của người đọc (theo cấu trúc DOM) | icon con mắt màu thương hiệu Teams |
| Ô soạn tin | `composer`, `emoji`, `attach`, `more-actions`, like/`send` | hộp viền 1px #e0e0e0, bo góc 6px, gạch chân 2px màu thương hiệu khi focus; emoji, đính kèm, +, │, gửi |
| Thẻ trích dẫn trong ô nhập (trả lời, xem trước link) | gộp `composer-bar` + `composer` thành một hộp có viền; nội dung bên trong bar định dạng như thẻ Teams | #fafafa, viền 1px #f0f0f0, bo góc 4px, `shadow2`, vạch trái 3px #c7c7c7, dòng tên xám 12px, chữ tối 14px, nút X 20px; nền tối #242424 / #3d3d3d / #757575 (thanh bar nền tối chưa đo được trực tiếp) |
| Thẻ thao tác khi rê chuột | nút react / reply / more của Messenger (nhận diện qua icon) + nút thả cảm xúc nhanh của MessDesk (`--messdesk-quick-reactions`) | nằm phía trên tin nhắn (tin của họ canh từ đầu tin, tin của bạn kết thúc ở cuối tin), nền trắng, bo góc 8px, `shadow16`: 👍 ❤️ 😆 😮, thêm cảm xúc, vạch ngăn, trả lời, thêm |
| Tooltip | `[role="tooltip"]` | thẻ trắng (nền tối ở chế độ tối), chữ 12px, bo góc 4px, đổ bóng; không đảo màu |
| Menu | `[role="menu"]` (trừ bảng chọn cảm xúc) | bo góc 4px, `shadow16`, mục cao 32px màu #424242, rê chuột nền xám, không mũi tên |
| Vòng focus | `--focus-ring-*` | nét 2px màu đen kiểu Fluent (trắng ở chế độ tối) |
| Phông chữ | bộ font stack | dùng font stack của chính Teams, không đóng gói kèm file font |

## Những thứ Messenger không có

- Nút gập thanh bên trên thanh tiêu đề và logo Teams ở góc đó (không có nút điều khiển tương ứng; trên macOS vị trí đó dành cho các nút cửa sổ).
- Tên người gửi phía trên mỗi cụm tin nhắn đến trong chat 1:1, tiêu đề phân nhóm (Favorites / Chats), vạch "Last read", dấu thời gian chỉ hiện khi rê chuột: Messenger không render các phần tử này.
- Icon cây bút (sửa tin nhắn) trên thẻ thao tác khi rê chuột vào tin nhắn của bạn: thao tác gốc của Messenger chỉ có cảm xúc, trả lời, thêm; tính năng sửa vẫn nằm trong mục "thêm". Thẻ thao tác tin của bạn nằm canh từ đầu bong bóng chứ không kết thúc ở đuôi bong bóng như Teams. Dấu giờ khi rê chuột dùng tooltip của Messenger thay vì chữ phẳng của Teams.
- Chữ thay thế ("Chat", "Search", "Type a message") chỉ áp dụng khi Facebook dùng tiếng Anh; các ngôn ngữ khác giữ nguyên chữ của Messenger.
- Các tab Chat / Files / Photos: bỏ qua (nhãn "Chat" sẽ chỉ có tiếng Anh và không bấm chuyển gì được).
- Chỉ báo đang nhập (các chấm bi động kiểu Teams): không có dấu hiệu đánh dấu riêng và không thể kích hoạt để đo khi không gõ; giữ nguyên dấu chấm của Messenger nhưng tô theo màu bong bóng.
- Thẻ tài khoản của Teams khi bấm ảnh đại diện: thay vào đó sẽ mở menu native của MessDesk.
- Cửa sổ cuộc gọi giữ nguyên giao diện của Facebook (cửa sổ cuộc gọi không nhận theme).

## Khác biệt đã biết so với Teams

- Thẻ "All" của Messenger luôn ở trạng thái được chọn, nên luôn có một viên thuốc tím nổi bật; Teams không làm nổi sẵn thẻ nào.
- Kết quả tìm kiếm hiện ngay trong danh sách (bảng gợi ý của Messenger), không bật popup bên dưới ô tìm kiếm; khi đang tìm, nút quay lại của Messenger nằm bên trái ô tìm kiếm. Chiều rộng ô tìm kiếm dùng giá trị CSS dự phòng của Teams (468px, hẹp hơn trên cửa sổ nhỏ), không dùng giá trị tính bằng JS.
- Mũi tên gửi khi ô soạn tin trống chỉ là hình ảnh vẽ (không bấm được), màu #424242 giống Teams; khi có chữ, nó là nút gửi của Messenger tô màu tím thương hiệu (trạng thái "có chữ" của Teams chưa đo được trực tiếp).
- Ô soạn tin cao 48px (Teams là 46px); tiêu đề đoạn chat cao 57px (Teams là 61px).
- Viên thuốc cảm xúc vẫn nằm tại chỗ Messenger đặt (góc dưới bong bóng), không nằm ngay dưới mép đầu bong bóng.
- Chat nhóm hiện một icon con mắt cho từng ảnh đại diện người đã xem.
- Màu và kích thước badge chưa đọc: chưa đo được trong Teams (không có badge trên màn hình lúc đo); đang dùng bộ đếm cảnh báo (danger counter) chuẩn Fluent.
- Không có biểu tượng kim cương cao cấp trên thanh ứng dụng; ảnh đại diện cỡ 28px nằm trong nút 32px (Teams là 40px). Tên các mục trong tooltip giữ nguyên tiếng Anh của Teams.
- Trên macOS, dải nền phía trên dùng để kéo cửa sổ, trừ vùng ô tìm kiếm và hai nút bên phải.
- Danh sách chat rộng tối thiểu 348px (68px thanh ứng dụng + 280px, mức tối thiểu của Teams); mức tối thiểu gốc của Messenger là 300px.
- Tốc độ cuộn đạt 52 fps khi bật theme so với 57 fps khi tắt (đo mỗi lượt 2 giây, cùng một đoạn chat).

## Các hook `inject.js` mà theme này bổ sung

- `data-messdesk-hover` / `data-messdesk-window-hover`: tên nút theme đang sáng (vòng 5), phục vụ tooltip trên thanh ứng dụng của Teams.
- Nút cửa sổ `sidebar` + `data-messdesk-sidebar-collapsed` (vòng 6; trước đây là `list`, gập danh sách chat), và `data-messdesk-reacted` sau khi thả cảm xúc nhanh (nhóm trưởng, vòng 4); đã test bằng cách thả 👍 vào một tin nhắn của chính mình rồi gỡ lại.
- `--messdesk-quick-reactions` (vòng 3): các nút emoji trong thanh thao tác khi rê chuột vào tin nhắn, tự chọn emoji tương ứng trong bảng chọn của Messenger; đã test thông suốt một lần (thả 👍 vào một tin nhắn của chính mình rồi gỡ lại).
- `--messdesk-search-box` (nhóm trưởng, vòng 3): ô tìm kiếm riêng của MessDesk mà theme đặt lên dải tiêu đề.
- `--messdesk-window-buttons` (vòng 2): các nút của theme đặt ở bất kỳ đâu trên cửa sổ, tương tự `--messdesk-buttons` nhưng khai báo trên `:root` và tính theo px cửa sổ; đã ghi trong `hooks.md` của skill.
- Nút thích (ngón tay cái) gốc của Messenger đã được đánh dấu là `like` (1537252), nên không cần đường vòng ở đây.
