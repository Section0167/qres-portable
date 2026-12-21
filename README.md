# QResPortable

Công cụ dòng lệnh gọn nhẹ viết bằng **Rust thuần (`std`, không phụ thuộc crate ngoài)** cho Windows, đóng gói thành **một tệp thực thi duy nhất (`QResPortable.exe`)** bằng cách nhúng sẵn `QRes.exe`, `MultiMonitorTool.exe` và cấu hình mặc định. Chương trình cho phép chuyển nhanh giữa nhiều độ phân giải & tần số quét (ví dụ `2560×1440 @ 240 Hz`, `1440×1440 @ 240 Hz`), lưu bố cục đa màn hình riêng theo từng cấu hình và tự động khôi phục khi thiết lập thất bại hoặc người dùng hủy thao tác.

---

## Mục lục

- [Tính năng chính](#tính-năng-chính)
- [Cách hoạt động](#cách-hoạt-động)
- [Cấu trúc thư mục](#cấu-trúc-thư-mục)
- [Tải về & sử dụng nhanh](#tải-về--sử-dụng-nhanh)
  - [Menu tương tác](#menu-tương-tác)
  - [Tham số dòng lệnh (`--check`)](#tham-số-dòng-lệnh---check)
  - [Định dạng tệp `config.txt`](#định-dạng-tệp-configtxt)
  - [Lưu trữ dữ liệu người dùng](#lưu-trữ-dữ-liệu-người-dùng)
- [Quy trình thiết lập lần đầu & khôi phục an toàn](#quy-trình-thiết-lập-lần-đầu--khôi-phục-an-toàn)
- [Biên dịch từ mã nguồn](#biên-dịch-từ-mã-nguồn)
- [Lưu ý bản quyền công cụ nhúng](#lưu-ý-bản-quyền-công-cụ-nhúng)

---

## Tính năng chính

- **Một tệp EXE di động duy nhất:** Tự giải nén các công cụ nhúng (`QRes.exe`, `MultiMonitorTool.exe`, tài liệu đi kèm) vào thư mục tạm riêng theo PID + timestamp (`%TEMP%\QRes-<pid>-<nanos>`) khi chạy và tự động xóa sạch khi thoát qua `Drop` guard (`struct Temp`).
- **Chuyển nhanh độ phân giải + bố cục đa màn hình:** Áp dụng trực tiếp tệp bố cục `.cfg` đã lưu bằng `MultiMonitorTool.exe /LoadConfig` chỉ với 1 phím chọn chế độ.
- **Tương thích cấu hình mặc định 1 màn hình có sẵn:** Nếu chưa lưu profile riêng cho máy hiện tại, chương trình đối chiếu chữ ký cấu hình màn hình hiện tại (bỏ qua `Width`, `Height`, `DisplayFrequency`) với preset nhúng sẵn (`1440x1440_240Hz.cfg`, `2560x1440_240Hz.cfg`) và chỉ hỏi dùng preset khi cấu hình màn hình khớp.
- **Thiết lập có lưới an toàn (`BeforeSetup.cfg`):** Luôn sao lưu bố cục hiện tại vào `BeforeSetup.cfg` trước khi gọi `QRes.exe`, mở ngay trang cài đặt hiển thị Windows (`ms-settings:display`) để kiểm tra Hz/vị trí màn hình, và **tự động khôi phục lại bố cục cũ** nếu người dùng chọn `N` hoặc gặp lỗi trong quá trình đổi.
- **Tùy biến danh sách chế độ dễ dàng:** Nhấn `C` để mở `%LOCALAPPDATA%\QResPortable\config.txt` bằng Notepad, lưu xong nhấn Enter là menu đọc lại ngay.
- **Kiểm tra cập nhật từ GitHub (`K` / `--check-update`):** Gọi trực tiếp GitHub Releases API (`Section0167/qres-portable`) bằng `curl.exe` tích hợp sẵn trên Windows để đối chiếu phiên bản mới nhất, cho phép tải ngay tệp `QResPortable-vX.Y.Z.exe` mới (có kiểm tra chữ ký PE `MZ`, không ghi đè tệp đang chạy) hoặc mở trang Release.
- **Kiểm tra nhanh không làm thay đổi màn hình (`--check`):** Chạy `QRes.exe /s` và đọc số màn hình hiện tại qua `MultiMonitorTool.exe /SaveConfig` vào thư mục tạm rồi thoát.

---

## Cách hoạt động

```text
QResPortable.exe
  ├── Giải nén công cụ nhúng vào %TEMP%\QRes-<pid>-<nanos> (tự xóa khi thoát)
  ├── Đọc danh sách chế độ từ %LOCALAPPDATA%\QResPortable\config.txt
  │   (nếu chưa có thì dùng bản CONFIG nhúng sẵn trong EXE)
  └── Khi người dùng chọn chế độ <N> (hoặc U để thiết lập lại):
        ├── Đã có %LOCALAPPDATA%\QResPortable\MonitorLayouts\<W>x<H>_<Hz>Hz.cfg
        │     → Chạy MultiMonitorTool.exe /LoadConfig <profile> và thoát
        └── Chưa có profile (hoặc chọn U để thiết lập lại):
              1. Lưu dự phòng bố cục hiện tại → BeforeSetup.cfg (ghi qua tệp staging rồi rename)
              2. Gọi QRes.exe /x <W> /y <H> /r <Hz>
              3. Mở Windows Display Settings (explorer.exe ms-settings:display)
              4. Hỏi xác nhận lưu bố cục [Y/N]:
                 - Y → MultiMonitorTool.exe /SaveConfig → đổi tên vào <W>x<H>_<Hz>Hz.cfg
                 - N hoặc có lỗi → MultiMonitorTool.exe /LoadConfig BeforeSetup.cfg (khôi phục ngay)
```

---

## Cấu trúc thư mục

```text
qres-portable/
├── main.rs              # Mã nguồn Rust chính (275 dòng, std thuần, kèm #[test] cho parser)
├── config.example.txt   # Mẫu tệp config.txt minh họa định dạng
├── .gitignore
└── README.md
```

---

## Tải về & sử dụng nhanh

Vào mục **Releases** của repo và tải trực tiếp **`QResPortable.exe`** (chạy ngay, không cần cài đặt), hoặc tải **`QResPortable-v1.1.0-win64.zip`** nếu muốn có kèm `README.md` và `config.example.txt`.

> Lưu ý: Tệp `.exe` tự biên dịch chưa ký số nên Windows SmartScreen có thể hỏi xác nhận ở lần chạy đầu tiên (chọn **More info → Run anyway**).

### Menu tương tác

Chạy `QResPortable.exe`:

```text
  QRes Portable v1.1.0  |  Độ phân giải và bố cục

  1. 2560 x 1440  ·  240 Hz
  2. 1440 x 1440  ·  240 Hz

  U. Thiết lập lại bố cục
  C. Sửa cấu hình
  R. Khôi phục trước khi thiết lập
  K. Kiểm tra cập nhật (GitHub)
  0. Thoát
Chọn:
```

| Phím | Chức năng |
|---|---|
| `1`, `2`, `...` | Chuyển sang chế độ tương ứng trong danh sách (nạp profile đã lưu, hoặc vào luồng thiết lập nếu chưa có) |
| `U` | Thiết lập lại và ghi đè bố cục cho một số chế độ đã chọn (hữu ích khi thay đổi cách sắp xếp đa màn hình) |
| `C` | Tạo (nếu chưa có) và mở `%LOCALAPPDATA%\QResPortable\config.txt` bằng Notepad để thêm/sửa chế độ |
| `R` | Khôi phục bố cục đã sao lưu trước lần thiết lập gần nhất (`BeforeSetup.cfg`, có hỏi xác nhận `[Y/N]`) |
| `K` | Kiểm tra phiên bản mới trên GitHub Releases, tải tệp `.exe` mới hoặc mở trang Release |
| `0` | Thoát chương trình |

### Tham số dòng lệnh (`--check`, `--check-update`)

```powershell
.\QResPortable.exe --check
.\QResPortable.exe --check-update
```

Kiểm tra nhanh khả năng giải nén và thực thi của `QRes.exe /s` + `MultiMonitorTool.exe /SaveConfig` rồi in ra số lượng màn hình phát hiện được (`Màn hình: <N>`). Không thay đổi độ phân giải hay ghi đè profile người dùng.

### Định dạng tệp `config.txt`

Mỗi dòng hợp lệ gồm 4 trường phân tách bằng ký tự `|` (`Nhãn hiển thị | Rộng | Cao | Tần số quét Hz`). Hỗ trợ BOM UTF-8, dòng trống và dòng chú thích bắt đầu bằng `#`:

```text
# Tên hiển thị | Chiều rộng | Chiều cao | Tần số quét (Hz)
2560 x 1440 | 2560 | 1440 | 240
1440 x 1440 | 1440 | 1440 | 240
1800 x 1440 | 1800 | 1440 | 240
```

Quy tắc kiểm tra hợp lệ của parser (`parse()` trong `main.rs`):
- Phải có đúng 4 cột, cột tên không được rỗng.
- 3 cột số phải là số nguyên dương (`u32 > 0`).
- Tệp cấu hình không được trống hoàn toàn (ít nhất 1 chế độ hợp lệ).
- Nếu sai cú pháp, chương trình báo rõ số dòng bị lỗi (`Kiểm tra dòng <n> trong config.txt`) và vẫn giữ menu để nhấn `C` sửa lại.

### Lưu trữ dữ liệu người dùng

Tất cả cấu hình và bố cục riêng của máy được tách khỏi tệp `.exe` và lưu tại:

```text
%LOCALAPPDATA%\QResPortable\
├── config.txt
└── MonitorLayouts\
    ├── BeforeSetup.cfg
    ├── 2560x1440_240Hz.cfg
    ├── 1440x1440_240Hz.cfg
    └── <W>x<H>_<Hz>Hz.cfg
```

---

## Quy trình thiết lập lần đầu & khôi phục an toàn

Khi chạy trên máy có cấu hình màn hình mới (chưa khớp với preset 1 màn hình nhúng sẵn):

1. Chọn số chế độ muốn thiết lập (hoặc nhấn `U` rồi nhập số chế độ).
2. Xác nhận `Y` khi được hỏi `Đổi màn hình chính sang <W> × <H> @ <Hz> Hz? [Y/N]`.
3. Chương trình tự động lưu bố cục hiện tại vào `BeforeSetup.cfg`, gọi `QRes.exe` đổi độ phân giải và mở cửa sổ **Settings → System → Display**.
4. Kiểm tra lại tần số quét (Hz), kéo chỉnh vị trí các màn hình nếu cần và nhấn **Apply** trong Windows Settings.
5. Quay lại cửa sổ dòng lệnh:
   - Nhấn **`Y`** để lưu bố cục hiện tại thành `<W>x<H>_<Hz>Hz.cfg`.
   - Nhấn **`N`** (hoặc đóng cửa sổ sau lỗi) để chương trình tự gọi `MultiMonitorTool.exe /LoadConfig BeforeSetup.cfg` khôi phục nguyên trạng ban đầu.
6. Từ các lần sau, chỉ cần chọn số chế độ là áp dụng tức thì cả độ phân giải lẫn vị trí đa màn hình.

---

## Biên dịch từ mã nguồn

### Yêu cầu trước khi build

`main.rs` dùng macro `asset!` gọi `include_bytes!` để nhúng tĩnh các tệp tài nguyên từ thư mục `assets/` cạnh `main.rs` tại thời điểm biên dịch:

```text
assets/
├── QRes.exe
├── qres.htm
├── MultiMonitorTool.exe
├── MultiMonitorTool.chm
├── readme.txt
├── config.txt
└── MonitorLayouts/
    ├── 1440x1440_240Hz.cfg
    └── 2560x1440_240Hz.cfg
```

*(Các tệp `.exe` của bên thứ ba không được commit vào kho mã nguồn này; thư mục `assets/` đã được thêm vào `.gitignore`.)*

### Lệnh biên dịch bằng `rustc` (Windows MSVC)

```powershell
rustc -O main.rs -o QResPortable.exe
```

### Chạy unit test cho parser `config.txt`

```powershell
rustc --test main.rs -o tests.exe
.\tests.exe
```

---

## Lưu ý bản quyền công cụ nhúng

Repo này chỉ lưu mã nguồn phần vỏ điều phối bằng Rust (`main.rs`). Hai công cụ nhị phân được nhúng khi đóng gói thuộc bản quyền của tác giả tương ứng:
- **QRes** (Anders Kjersem)
- **MultiMonitorTool** (NirSoft)

Vui lòng tải trực tiếp từ nguồn chính thức của tác giả và tuân thủ điều khoản sử dụng khi tự đóng gói lại tệp thực thi.
