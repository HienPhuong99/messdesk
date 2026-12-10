<p align="center">
  <img src="site/assets/icon-256.png" width="128" alt="MessDesk">
</p>

<h1 align="center">MessDesk</h1>

<p align="center">
  <b>Messenger trở lại trên máy tính.</b><br>
  Ứng dụng native gọn nhẹ cho macOS, Windows và Linux.
</p>

<p align="center">
  <a href="https://github.com/HienPhuong99/messdesk/releases/latest">Tải về</a> ·
  <a href="#hướng-dẫn-sử-dụng">Hướng dẫn sử dụng</a>
</p>

<p align="center">
  <a href="https://github.com/HienPhuong99/messdesk/releases/latest"><img src="https://img.shields.io/github/v/release/HienPhuong99/messdesk?label=release" alt="Bản mới nhất"></a>
  <a href="https://github.com/HienPhuong99/messdesk/actions/workflows/ci.yml"><img src="https://github.com/HienPhuong99/messdesk/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/HienPhuong99/messdesk" alt="Giấy phép MIT"></a>
</p>

<p align="center"><img src="site/assets/og.png" width="720" alt="MessDesk"></p>

Meta đã chính thức khai tử ứng dụng Messenger cho máy tính vào tháng 12/2025 và
Messenger.com vào tháng 4/2026; toàn bộ đoạn chat trên web được chuyển về
facebook.com/messages. MessDesk đưa đoạn chat trở lại một cửa sổ riêng, mang lại
trải nghiệm như ứng dụng gốc.

## Bản fork này: MessDesk

**MessDesk** ([HienPhuong99/messdesk](https://github.com/HienPhuong99/messdesk)) là bản fork của
[toanbku/fmess](https://github.com/toanbku/fmess) (tác giả Toan Ho), được tinh chỉnh cho Windows và
giao diện kiểu Zalo PC. Những điểm khác biệt so với bản gốc:

- Tên và App ID riêng (`MessDesk`, `io.github.hienphuong99.messdesk`): cài được cạnh fMess
  gốc, không dùng chung thư mục cài, cài đặt, đăng nhập, thông báo hay mục tự mở khi
  đăng nhập máy.
- Bản cập nhật lấy từ [các bản phát hành của repo này](https://github.com/HienPhuong99/messdesk/releases/latest),
  ký bằng khoá riêng; không bao giờ cài bản cập nhật của bản gốc.
- Mở lần đầu là giao diện Zalo, tắt kiểm tra chính tả để chữ tiếng Việt không bị gạch đỏ. Các nút trên cột trái kiểu Zalo
  đều bấm được: Tin nhắn, Danh bạ (tin nhắn mới), Cloud của tôi (chat với chính mình), Cài đặt.
- Chuột phải vào ảnh › Sao chép ảnh. `Ctrl+/` xem mọi phím tắt. `Ctrl+Alt+M` mở hoặc ẩn
  app từ bất kỳ đâu (Cài đặt › Chung).
- Windows: biểu tượng trên thanh tác vụ hiện số đoạn chat chưa đọc (1–9, rồi 9+), chú
  thích của icon khay cũng ghi số đó, và nút trên thanh tác vụ nhấp nháy khi có tin
  nhắn mà app không ở trên cùng. Công tắc tự mở khi đăng nhập khớp với Task Manager › Startup.
- Windows: Messenger chỉ tải một lần khi mở app, và cửa sổ ẩn xuống khay vẫn chạy
  bộ hẹn giờ bình thường, để thông báo không bị đến trễ.

Để phát hành, chủ repo thêm secret `TAURI_SIGNING_PRIVATE_KEY` (nội dung file khoá
riêng `.signing/messdesk.key`, nằm trong thư mục git bỏ qua; khoá không có mật khẩu nên
không cần `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) trong **Settings → Secrets and
variables → Actions** trên GitHub, rồi làm theo mục [Phát hành](#phát-hành).
Không bao giờ commit khoá đó.

## Tính năng

- **Thông báo native.** Hiển thị ảnh đại diện người gửi, tên nhóm và trả lời
  nhanh ngay trên banner (macOS). Đọc đoạn chat là thông báo tự biến mất.
- **Gọi thoại và video**, hỗ trợ cả cuộc trò chuyện mã hoá đầu cuối trên macOS.
- **Giao diện tập trung.** Lược bỏ News Feed, Reels và thanh công cụ; nút cửa sổ
  nổi trên trang như bản gốc.
- **Ẩn trạng thái đang nhập.** Đối phương không thấy "đang nhập…" khi bạn soạn tin.
- **Khoá ứng dụng.** Mật khẩu hỏi khi mở MessDesk và sau một lúc không dùng
  (30 giây đến 1 giờ), như khoá màn hình điện thoại. Khi khoá, thông báo chỉ
  ghi "Tin nhắn mới", và các thông báo đã hiện được gỡ khỏi danh sách thông báo
  (khi khoá chủ động, khi tự khoá, hoặc cả hai: tuỳ chọn trong Cài đặt).
- **Cài đặt Messenger tập trung.** Âm thanh, Không làm phiền, Dark Mode và trạng
  thái hoạt động nằm cạnh cài đặt của MessDesk, đồng bộ với điện thoại.
- **Theme.** Giao diện Messenger gốc, hoặc kiểu Zalo, WhatsApp, Teams, đủ cả sáng lẫn
  tối. Tự thêm theme của bạn từ một file CSS.
- **Tối ưu bàn phím.** Phím tắt bên dưới; mở đoạn chat là con trỏ nằm sẵn trong ô soạn tin.
- **Zoom ảnh mượt mà.** Chụm hai ngón hoặc nhấp đúp trong trình xem ảnh.
- **Luôn chạy nền.** Badge tin chưa đọc trên Dock hoặc taskbar, biểu tượng trên
  thanh hệ thống, đóng cửa sổ vẫn nhận tin.
- **Link sạch.** Link trong chat mở bằng trình duyệt, đã gỡ trang chuyển hướng và
  mã theo dõi của Facebook.
- **Tự cập nhật.** MessDesk kiểm tra phiên bản mới trên GitHub và cài khi bạn đồng ý.
- **Nhẹ.** Chỉ vài MB nhờ dùng webview có sẵn của hệ điều hành thay vì kèm Chromium.

## Cài đặt

Tải bản phù hợp với máy bạn ở
[bản phát hành mới nhất](https://github.com/HienPhuong99/messdesk/releases/latest) (nếu bạn tự build trên Windows thì bộ cài nằm ở `src-tauri\target\release\bundle\nsis\`).

| Hệ điều hành | Tải về |
|---|---|
| macOS 12+, Apple silicon (M1 trở lên) | [MessDesk-mac-apple-silicon.dmg](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-mac-apple-silicon.dmg) |
| macOS 12+, Intel | [MessDesk-mac-intel.dmg](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-mac-intel.dmg) |
| Windows 10 và 11 | [MessDesk-windows-setup.exe](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-windows-setup.exe) · bản portable, không cần cài: [MessDesk-windows-portable.exe](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-windows-portable.exe) |
| Linux | [AppImage](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux.AppImage) · [.deb](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux.deb) · [.rpm](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux.rpm) · ARM64: [AppImage](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux-arm64.AppImage) · [.deb](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux-arm64.deb) · [.rpm](https://github.com/HienPhuong99/messdesk/releases/latest/download/MessDesk-linux-arm64.rpm) |

> Máy đã cài fMess bản gốc vẫn cài thêm MessDesk được: hai app có thư mục, đăng nhập và cài đặt riêng, không đè lên nhau.

- **Bản portable (Windows):** Là một file `.exe` duy nhất dành cho máy tính không cho phép cài đặt phần mềm: bạn đặt ở đâu cũng chạy được. Dữ liệu chat và cài đặt vẫn lưu trong thư mục người dùng như bản cài đặt. Khi có phiên bản mới, MessDesk sẽ mở link tải về; bạn chỉ cần thay file mới vào chỗ file cũ.
- **macOS chưa ký số:** Ứng dụng cho Mac chưa được Apple ký hay notarize. Nếu macOS không cho mở, vào **System Settings › Privacy & Security** rồi bấm **Open Anyway**.
- **Windows SmartScreen:** Nếu Windows báo **"Windows protected your PC"**, bấm **More info** rồi **Run anyway**. Cảnh báo này xuất hiện vì MessDesk chưa được ký số cho Windows, không phải vì app có virus.
- **Thiếu WebView2 Runtime (Windows):** Nếu MessDesk báo không tìm thấy WebView2 Runtime, hãy cài lại từ [trang WebView2 của Microsoft](https://developer.microsoft.com/microsoft-edge/webview2) (chọn bản *Evergreen*). Windows 10 và 11 thường đã có sẵn, nhưng một số bản Windows rút gọn đã gỡ mất.

## Hướng dẫn sử dụng

### Đăng nhập

- Đăng nhập bằng **tài khoản Facebook** trên trang đăng nhập của chính Facebook
  hiện trong cửa sổ app. App không lưu và không nhìn thấy mật khẩu của bạn.
- Tài khoản chỉ dùng Messenger mà không có Facebook thì không đăng nhập được,
  vì Meta đã đóng messenger.com.
- Lần đầu mở, nếu các đoạn chat mã hoá đầu cuối trống trơn, hãy nhập **mã PIN
  Messenger** khi được hỏi để lịch sử chat hiện lại.

Ở lần mở đầu tiên, app đã dùng sẵn **giao diện Zalo** và tắt kiểm tra chính tả
để chữ tiếng Việt không bị gạch đỏ.

### Cột bên trái kiểu Zalo

| Nút | Vị trí | Chức năng |
|---|---|---|
| Ảnh đại diện | Trên cùng | Mở menu tài khoản: Cài đặt, Đăng xuất |
| Tin nhắn | Trên | Quay về danh sách chat, hoặc về đoạn chat bạn đang xem dở |
| Danh bạ | Trên | Tìm người để nhắn tin mới (giống `⌘N` / `Ctrl+N`) |
| Cloud của tôi | Dưới | Mở đoạn chat với chính bạn, dùng để lưu ghi chú, link, ảnh |
| Cài đặt | Dưới cùng | Mở cửa sổ Cài đặt |

Ô vuông sáng trên cột trái cho biết bạn đang ở mục **Tin nhắn** hay **Cloud của tôi**.

### Phím tắt

Bấm **`⌘/`** (hoặc **`Ctrl+/`** trên Windows và Linux) trong app để xem toàn bộ phím tắt. Trên Windows và Linux, thay `⌘` bằng `Ctrl` và `⌥` bằng `Alt`.

| Phím tắt | Chức năng |
|---|---|
| `⌘K` | Tìm kiếm đoạn chat |
| `⌘N` | Tin nhắn mới |
| `⌘1` … `⌘9` | Mở đoạn chat thứ 1 … 9 |
| `⌘⇧]` / `⌘⇧[`, `⌃Tab` / `⌃⇧Tab` | Đoạn chat kế tiếp / trước đó |
| `⌘⇧H` | Về danh sách chat |
| `⌘+` / `⌘−` / `⌘0` | Phóng to / thu nhỏ / về cỡ mặc định |
| `⌘,` | Mở Cài đặt |
| `⌘L` | Khoá MessDesk ngay (cần đặt mã khoá ở Cài đặt › Khoá ứng dụng) |
| `⌘R` | Tải lại Messenger khi bị đơ |
| `F11` (Windows / Linux) | Toàn màn hình |
| `⌘/` | Xem tất cả phím tắt |
| `⌘⌥M` (ở bất kỳ đâu) | Mở hoặc ẩn MessDesk (đổi hoặc tắt ở Cài đặt › Chung) |

### Thông báo và tin chưa đọc

- Có tin mới thì hệ thống hiện thông báo. Trên Windows, nếu bạn đang dùng app khác, nút MessDesk
  trên thanh tác vụ sẽ **nhấp nháy**.
- Biểu tượng trên Dock hoặc thanh tác vụ hiện **số đoạn chat chưa đọc** (1–9, nhiều hơn
  thì `9+`). Đưa chuột lên biểu tượng ở khay hệ thống (góc phải dưới trên Windows) sẽ thấy
  "N tin chưa đọc".
- Bấm nút **X** chỉ ẩn app xuống khay hệ thống, app vẫn chạy nền để nhận tin. Muốn thoát hẳn
  thì bấm chuột phải vào biểu tượng ở khay rồi chọn **Thoát MessDesk**.

### Thao tác với ảnh

- **Chuột phải vào ảnh → Sao chép ảnh**, rồi dán (`Ctrl+V`) vào Zalo, Word,
  Paint… Chuột phải thêm lần nữa vào cùng ảnh sẽ ra menu gốc của trình duyệt.
- Trong trình xem ảnh: nhấp đúp hoặc chụm hai ngón trên touchpad để phóng to.

### Cài đặt nên biết

Mở bằng nút **Cài đặt** ở cuối cột trái, hoặc bấm `⌘,` / `Ctrl+,`.

| Mục | Tác dụng |
|---|---|
| Chung › Mở MessDesk khi đăng nhập máy | Tự mở app khi bật máy. Trên Windows, công tắc này khớp với Task Manager › Startup |
| Chung › Mở ở chế độ chạy nền | Khi tự mở, app nằm sẵn ở khay hệ thống, không hiện cửa sổ |
| Chung › Phím tắt mở MessDesk | Mặc định `Ctrl+Alt+M` (`⌘⌥M`); đổi sang `Ctrl+Shift+M`, `Ctrl+Alt+Z` hoặc Tắt. Nếu app khác đang dùng tổ hợp đó, Cài đặt sẽ hiện dòng chữ đỏ báo lỗi |
| Thông báo › Hiện người gửi và nội dung | Tắt đi thì thông báo chỉ ghi "Tin nhắn mới", tiện khi ở văn phòng |
| Quyền riêng tư › Ẩn trạng thái đang nhập | Người khác không thấy "đang nhập…" khi bạn soạn tin |
| Quyền riêng tư › Che thông tin nhạy cảm | Che tên, nội dung và ảnh, dùng khi chụp hoặc chia sẻ màn hình |
| Khoá ứng dụng › Mã khoá | Khoá MessDesk như màn hình điện thoại: hỏi mã 4 số (nhập vào 4 ô) khi mở app và sau một lúc không dùng (Tự khoá sau: 30 giây đến 1 giờ). Khoá ngay bằng `⌘L` / `Ctrl+L` hoặc menu ở khay hệ thống. Khi khoá, thông báo chỉ ghi "Tin nhắn mới". Mật khẩu đặt từ bản cũ vẫn dùng được; nếu nó là 4 chữ số thì từ lần mở khoá đúng đầu tiên sẽ hỏi bằng 4 ô. Quên mã thì MessDesk đăng xuất Facebook và gỡ khoá |
| Khoá ứng dụng › Xoá thông báo khi khoá chủ động / khi tự khoá | Khi khoá, gỡ các thông báo đã hiện (có tên người gửi và nội dung) khỏi danh sách thông báo của Windows/macOS, để người khác không đọc được ở đó. Bật sẵn cả hai |
| Giao diện › Theme | Zalo, WhatsApp, Teams, hoặc giao diện Messenger gốc, mỗi loại có bản sáng và tối |
| Giao diện › Chế độ tối | Sáng, tối, hoặc Tự động theo hệ thống |
| Giao diện › Phông chữ / Cỡ chữ | Đổi phông và cỡ chữ cho dễ đọc |

### Xử lý sự cố thường gặp

| Hiện tượng | Cách xử lý |
|---|---|
| Danh sách chat trắng, không tải | Bấm `⌘R` / `Ctrl+R`. App cũng tự tải lại sau khi máy ngủ dậy hoặc có mạng trở lại |
| Giao diện Zalo bị lệch sau một thời gian | Facebook vừa đổi trang web. Chờ bản cập nhật của app; tạm thời có thể đổi sang theme Messenger gốc |
| Không có thông báo | Kiểm tra Cài đặt › Thông báo › **Thử thông báo**, và cài đặt thông báo của hệ điều hành (trên Windows: Settings › System › Notifications) |
| `Ctrl+Alt+M` không có tác dụng | Có app khác đang dùng tổ hợp này. Đổi sang tổ hợp khác trong Cài đặt › Chung |
| Bị đưa ra trang Facebook | App tự quay về trang tin nhắn. Nếu không tự về, bấm `⌘⇧H` / `Ctrl+Shift+H` |

## So với app khác

Kiểm tra ngày 1/11/2026: trang GitHub của từng dự án, bản tải về mới nhất cho Mac (Apple silicon) và kết quả kiểm tra chữ ký của chính macOS. Cột MessDesk lấy từ bản phát hành ngày 7/12/2026 (0.1.41).

| | MessDesk | [Messenger Next](https://github.com/rozsazoltan/messenger) | [Caprine](https://github.com/sindresorhus/caprine) | [Ferdium](https://github.com/ferdium/ferdium-app) | Mở trong trình duyệt |
|---|---|---|---|---|---|
| Làm cho | Messenger | Messenger | Messenger | Nhiều dịch vụ trong một app | Cả Facebook, có luôn feed |
| Mã nguồn | Mở (MIT) | Đóng | Mở (MIT) | Mở (Apache 2.0) | – |
| Dung lượng tải về (Mac) | 5.9 MB | 9.6 MB | 98 MB | 160 MB | – |
| Nền tảng | Webview của hệ thống (Tauri) | Webview của hệ thống (Tauri) | Electron | Electron | Trình duyệt |
| Ký số trên Mac | Không | Không | Có | Có, Apple đã xác thực | – |
| Bản mới nhất | Tháng 12/2026 | Tháng 9/2026 | Tháng 1/2026, trước khi messenger.com đóng cửa | Tháng 9/2026 | – |

Vì sao mã nguồn quan trọng: app Messenger nào cũng giữ phiên đăng nhập Facebook của bạn và thấy mọi tin nhắn. Mã nguồn của MessDesk công khai, ai cũng kiểm tra được app làm gì với chúng và tự build lấy; với app đóng mã nguồn, bạn chỉ có thể tin lời nhà phát triển.

## Quyền riêng tư và an toàn tài khoản

- MessDesk hiển thị trang facebook.com/messages chính chủ bằng webview có sẵn của hệ điều hành, giống như một tab trình duyệt. Bạn đăng nhập trực tiếp trên trang của Facebook; MessDesk không thấy mật khẩu, không có máy chủ riêng và không gửi dữ liệu phân tích.
- App không dùng API không chính thức và không tự động gửi tin thay bạn.
- Trang web chỉ được phép yêu cầu MessDesk làm vài việc giới hạn như hiện thông báo (`src-tauri/capabilities/messenger-web.json`), không đọc được file hay chạy chương trình trên máy bạn.
- Chỉ tải app từ trang [Releases](https://github.com/HienPhuong99/messdesk/releases/latest) của repo này. Đừng tải các bản "Facebook bot" hay "Messenger tool" lạ trên GitHub, vì nhiều bản trong số đó chứa mã độc.

## Tự làm theme

Theme chỉ là một file CSS, thêm vào ở **Cài đặt › Theme › Thêm…**. Muốn đổi màu theo ý
mình thì bắt đầu từ [`themes/starter/starter.css`](themes/starter/starter.css). Muốn giao
diện giống một app khác thì nhờ coding agent dùng skill trong
[`.claude/skills/messdesk-theme`](.claude/skills/messdesk-theme/SKILL.md), chỉ cần gửi screenshot
của app đó. Chi tiết và cách gửi theme lên cho mọi người dùng nằm ở
[`themes/README.md`](themes/README.md).

## Build từ mã nguồn

Cần Rust (stable), Node.js và các
[yêu cầu của Tauri](https://v2.tauri.app/start/prerequisites/) cho hệ điều hành của bạn.

```sh
npm install
npm run tauri dev       # chạy kèm log
npm run tauri build     # .app/.dmg, .msi/.exe, .deb/.rpm/.AppImage
```

Chạy test bằng `cargo test` trong `src-tauri/`.

Ảnh người gửi và trả lời nhanh trên thông báo macOS cần bản build đã ký với
entitlement Communication Notifications: đặt provisioning profile vào
`src-tauri/signing/` và build với `--config src-tauri/tauri.signed.conf.json`.
Các bản build khác hiển thị thông báo thường.

## Phát hành

1. Tăng phiên bản trong `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` và `package.json`.
2. Push một tag như `v0.2.0`. [Workflow Release](.github/workflows/release.yml) build
   mọi nền tảng vào một bản nháp, kèm file cập nhật đã ký và `latest.json`.
3. Publish bản nháp. Các máy đã cài sẽ được mời cập nhật trong vài giờ, hoặc ngay
   lập tức qua **Kiểm tra cập nhật…**.

Website trong `site/` được [GitHub Pages](.github/workflows/pages.yml) triển khai lên
hienphuong99.github.io/messdesk mỗi lần push lên `main`, sau khi bật Pages trong
Settings › Pages của repo (Source: GitHub Actions).

## Cách hoạt động

Cửa sổ tải trực tiếp facebook.com/messages. MessDesk chèn một script vào trang
(`src-tauri/src/inject/`, ghép thành một script lúc build) để chỉnh giao diện qua chính các biến CSS của Facebook,
thêm phím tắt và cài đặt, rồi chuyển thông báo sang hệ điều hành. Cuộc gọi trong
chat mã hoá dùng đường WebKit có sẵn của Facebook, vốn đang bị Facebook khoá bằng
cờ; MessDesk bật cờ đó lên (Cài đặt → Cuộc gọi).

## Hạn chế

- Facebook thay đổi trang web liên tục; một bản cập nhật phía Facebook có thể làm
  hỏng tính năng cho tới khi MessDesk kịp vá.
- Trên Linux, cuộc gọi phụ thuộc vào hỗ trợ WebRTC của WebKitGTK.
- Trên Windows và Linux, webview có thể giảm tốc khi cửa sổ bị ẩn.

## Ghi công

MessDesk do [HienPhuong99](https://github.com/HienPhuong99) phát triển, dựa trên
[fMess](https://github.com/toanbku/fmess) của [Toan Ho](https://github.com/toanbku).

MessDesk không liên kết với, không được bảo trợ hay tài trợ bởi Meta Platforms, Inc. hoặc Zalo.
Messenger và Facebook là nhãn hiệu của Meta Platforms, Inc.

## Giấy phép

[MIT](LICENSE)
