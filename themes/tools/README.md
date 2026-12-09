# Công cụ làm theme

Các công cụ nhỏ phục vụ việc tạo và kiểm tra theme. Tài liệu trong skill (`.claude/skills/messdesk-theme/`, file `testing.md`) hướng dẫn khi nào dùng từng công cụ.

| File | Chức năng | Yêu cầu |
|---|---|---|
| `pixels.py` | Lấy mã màu tại các điểm toạ độ, hoặc các màu xuất hiện nhiều nhất trong một vùng của ảnh chụp PNG | Chỉ cần Python 3 |
| `apply.py` | Gói một theme đã build (kèm tuỳ chọn một script đo đạc) thành file probe | Chỉ cần Python 3 |
| `run.sh` | Khởi chạy lại bản build debug của app kèm probe và in kết quả trả về | macOS, có bản build debug |
| `shoot.sh` | Thay nội dung demo, sau đó chụp ảnh cửa sổ ở kích thước 880×600 | macOS, có bản build debug |
| `demo-shot.js` | Tạo nội dung demo: tên, ảnh đại diện và dòng tin nhắn giả phủ lên đoạn chat đang mở | Được `shoot.sh` gọi dùng |
| `bench.js` | Đo thời gian vẽ khung hình khi đứng yên, khi mở 6 đoạn chat đã đọc, khi cuộn danh sách và cuộn tin nhắn (cùng script này chạy được cả trên Chrome) | Cần probe; nếu không qua `run.sh`, thêm `return await window.__messdeskBench();` ở cuối |
| `typing.js` | Đo theo từng ký tự gõ: tải xử lý của trang và thời gian đến khung hình hiển thị ký tự đó | Cần probe, bật `blockTyping`; nếu không qua `run.sh`, thêm `return await window.__messdeskTyping();` ở cuối |
| `viewer.js` | Mở một ảnh trong đoạn chat mã hoá đã đọc: kiểm tra cờ trình xem ảnh, ẩn các phần trang trí của theme, nhấp đúp để zoom, bấm Escape hai lần | Cần probe |
| `typing-dots.js` | Chờ (tối đa 24 phút) tới khi có người đang gõ trong đoạn chat đang mở, rồi so sánh dấu chấm đang nhập với một tin nhắn thật | Cần probe, có người bên kia đang gõ |

Ví dụ chạy từ thư mục gốc của repo (ba lệnh cuối dành cho macOS, sau khi chạy `npm install` và `npx tauri build --debug --bundles app`). Trên Windows, `python3` có thể là `py` hoặc `python`.

```sh
python3 themes/tools/pixels.py themes/<app>/spec/ref/light.png --scale 2 --box 0,0,64,600   # màu của cột trái
python3 themes/whatsapp/build.py /tmp/wa.css && python3 themes/tools/apply.py /tmp/wa.css /tmp/apply.js --dark
themes/tools/run.sh /tmp/apply.js 60 --env MESSDESK_WINDOW_SIZE=880x600 --env MESSDESK_SNAPSHOT=/tmp/wa-dark.png
themes/tools/run.sh themes/tools/bench.js 200 --env MESSDESK_WINDOW_SIZE=1744x1078
themes/tools/run.sh themes/tools/typing-dots.js 1500     # nhờ người bên kia mở sẵn một đoạn chat đông người
```

Mọi probe đều chạy trong tài khoản Messenger thật của người đang mở MessDesk. Chúng chỉ đọc dữ liệu: chỉ mở các đoạn chat đã đọc (không in đậm trong danh sách), không bao giờ gửi tin nhắn, và xoá sạch mọi ô nhập liệu đã gõ thử. `run.sh` và `shoot.sh` sẽ thoát MessDesk đang chạy trước; `shoot.sh` cũng ghi `theme` và `zoom` vào file `settings.json` thật. Hãy sao lưu file đó trước khi chạy và khôi phục lại sau (xem `testing.md`).

Số liệu đo ngày 2026-11-02 (M2 Pro, màn hình tích hợp 120 Hz, 1395×862): Chrome đạt 119 fps khi đứng yên, fMess 0.1.26 đạt 60 fps, fMess 0.1.28 đạt 119 fps; độ trễ từ lúc bấm phím đến lúc hiện lên màn hình: Chrome 12 ms, fMess 0.1.28 là 17 ms; mở 6 đoạn chat: Chrome có 3 khung hình vượt 50 ms, fMess có 10 đến 11 khung hình, và WebKit khi không có script của fMess có 15 đến 16 khung hình.
