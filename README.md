# Quick Resolution Changer

Công cụ dòng lệnh nhẹ cho Windows, viết bằng **Rust thuần (`std`, không phụ thuộc crate ngoài)** và đóng gói thành **một tệp thực thi duy nhất (`QuickResolutionChanger.exe`)** bằng cách nhúng sẵn `QRes.exe`, `MultiMonitorTool.exe` và cấu hình mặc định. Chương trình cho phép chuyển nhanh giữa nhiều độ phân giải và tần số quét (ví dụ `2560×1440 @ 240 Hz`, `1440×1440 @ 240 Hz`), lưu bố cục đa màn hình riêng theo từng cấu hình và tự động khôi phục khi thiết lập thất bại hoặc người dùng hủy thao tác.

Dự án này trước đây có tên là `QResPortable` và tự động sao chép cấu hình/bố cục từ `%LOCALAPPDATA%\QResPortable\` khi nâng cấp.

---

## Mục lục

- [Tính năng chính](#tính-năng-chính)
- [Tải về & sử dụng nhanh](#tải-về--sử-dụng-nhanh)
  - [Menu tương tác](#menu-tương-tác)
  - [Tham số dòng lệnh](#tham-số-dòng-lệnh)
- [Cách hoạt động](#cách-hoạt-động)
- [Định dạng config.txt & lưu trữ dữ liệu](#định-dạng-configtxt--lưu-trữ-dữ-liệu)
- [Quy trình thiết lập lần đầu & khôi phục an toàn](#quy-trình-thiết-lập-lần-đầu--khôi-phục-an-toàn)
- [Cấu trúc kho mã nguồn](#cấu-trúc-kho-mã-nguồn)
- [Biên dịch từ mã nguồn & kiểm thử](#biên-dịch-từ-mã-nguồn--kiểm-thử)
- [Lưu ý bản quyền công cụ nhúng](#lưu-ý-bản-quyền-công-cụ-nhúng)

---

## Tính năng chính

- **Tệp thực thi di động duy nhất:** Tự giải nén công cụ nhúng vào thư mục tạm theo PID và timestamp (`%TEMP%\QuickResolutionChanger-<pid>-<nanos>`) khi chạy, xóa tự động khi thoát qua `Drop` guard (`struct Temp`).
- **Chuyển nhanh độ phân giải + bố cục đa màn hình:** Áp dụng trực tiếp file `.cfg` đã lưu bằng `MultiMonitorTool.exe /LoadConfig` chỉ với 1 phím chọn chế độ.
- **Tương thích cấu hình mặc định 1 màn hình:** Nếu chưa lưu profile riêng, chương trình đối chiếu chữ ký cấu hình màn hình hiện tại (bỏ qua `Width`, `Height`, `DisplayFrequency`) với preset nhúng sẵn (`2560x1440_240Hz.cfg`, `1440x1440_240Hz.cfg`) và chỉ hỏi dùng preset khi khớp.
- **Thiết lập có lưới an toàn (`BeforeSetup.cfg`):** Luôn sao lưu bố cục hiện tại vào `BeforeSetup.cfg` trước khi gọi `QRes.exe`, mở ngay trang cài đặt hiển thị Windows (`ms-settings:display`) để kiểm tra Hz/vị trí màn hình, và **tự động khôi phục lại bố cục cũ** nếu người dùng chọn `N` hoặc gặp lỗi.
- **Tùy biến danh sách chế độ dễ dàng:** Nhấn `C` để mở `%LOCALAPPDATA%\QuickResolutionChanger\config.txt` bằng Notepad, lưu xong nhấn Enter là menu đọc lại ngay.
- **Kiểm tra cập nhật từ GitHub (`K` / `--check-update`):** Gọi GitHub Releases API (`Section0167/quick-resolution-changer`) bằng `curl.exe`, kiểm tra file PE (`MZ` + kích thước > 64 KB), tải về `QuickResolutionChanger-vX.Y.Z.exe`, fallback sang `%USERPROFILE%\Downloads`, không ghi đè file đang chạy.
- **Kiểm tra nhanh không làm thay đổi màn hình (`--check`):** Chạy `QRes.exe /s` và đọc số màn hình hiện tại qua `MultiMonitorTool.exe /SaveConfig` vào thư mục tạm, in kết quả rồi thoát mà không sửa độ phân giải hay profile người dùng.
- **Tự động sao chép dữ liệu khi nâng cấp:** Sao chép nguyên tử cấu hình và bố cục từ `%LOCALAPPDATA%\QResPortable\` sang `%LOCALAPPDATA%\QuickResolutionChanger\` ở lần chạy đầu tiên, giữ nguyên thư mục cũ.

---

## Tải về & sử dụng nhanh

Vào mục **Releases** của repo và tải trực tiếp **`QuickResolutionChanger.exe`** (chạy ngay, không cần cài đặt), hoặc tải **`QuickResolutionChanger-v1.2.0-win64.zip`** nếu muốn kèm `README.md` và `config.example.txt`.

Đối chiếu toàn vẹn tệp tải về với `SHA256SUMS.txt` bằng PowerShell:

```powershell
Get-FileHash .\QuickResolutionChanger.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

> **SmartScreen:** Tệp `.exe` tự biên dịch chưa ký số nên Windows SmartScreen có thể yêu cầu xác nhận lần chạy đầu tiên (chọn **More info → Run anyway**).

### Menu tương tác

Chạy `QuickResolutionChanger.exe`:

```text
  Quick Resolution Changer v1.2.0  |  Độ phân giải và bố cục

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
| `C` | Tạo (nếu chưa có) và mở `%LOCALAPPDATA%\QuickResolutionChanger\config.txt` bằng Notepad để thêm/sửa chế độ |
| `R` | Khôi phục bố cục đã sao lưu trước lần thiết lập gần nhất (`BeforeSetup.cfg`, có hỏi xác nhận `[Y/N]`) |
| `K` | Kiểm tra phiên bản mới trên GitHub Releases, tải file `.exe` mới hoặc mở trang Release |
| `0` | Thoát chương trình |

### Tham số dòng lệnh

```powershell
.\QuickResolutionChanger.exe --check
.\QuickResolutionChanger.exe --check-update
```

- `--check`: Kiểm tra nhanh khả năng giải nén và thực thi của `QRes.exe /s` + `MultiMonitorTool.exe /SaveConfig`, in số màn hình phát hiện (`Màn hình: <N>`). Không thay đổi độ phân giải hay ghi đè profile.
- `--check-update`: Kiểm tra phiên bản mới nhất từ GitHub Releases API, hiển thị thông báo cập nhật nếu có.

---

## Cách hoạt động

```text
QuickResolutionChanger.exe
  ├── Giải nén công cụ nhúng vào %TEMP%\QuickResolutionChanger-<pid>-<nanos>
  │     (tự xóa khi thoát qua Drop guard)
  ├── Đọc danh sách chế độ từ %LOCALAPPDATA%\QuickResolutionChanger\config.txt
  │     (nếu chưa có thì dùng bản CONFIG nhúng sẵn trong EXE)
  └── Khi người dùng chọn chế độ <N> (hoặc U để thiết lập lại):
        ├── Đã có %LOCALAPPDATA%\QuickResolutionChanger\MonitorLayouts\<W>x<H>_<Hz>Hz.cfg
        │     → Chạy MultiMonitorTool.exe /LoadConfig <profile> và thoát
        └── Chưa có profile (hoặc chọn U để thiết lập lại):
              1. Lưu dự phòng bố cục hiện tại → BeforeSetup.cfg
              2. Gọi QRes.exe /x <W> /y <H> /r <Hz>
              3. Mở Windows Display Settings (explorer.exe ms-settings:display)
              4. Hỏi xác nhận lưu bố cục [Y/N]:
                   Y → MultiMonitorTool.exe /SaveConfig → ghi tên vào <W>x<H>_<Hz>Hz.cfg
                   N hoặc lỗi → MultiMonitorTool.exe /LoadConfig BeforeSetup.cfg
```

---

## Định dạng config.txt & lưu trữ dữ liệu

Mỗi dòng hợp lệ gồm 4 trường phân tách bằng ký tự `|` (`Nhãn hiển thị | Rộng | Cao | Tần số quét (Hz)`). Hỗ trợ BOM UTF-8, dòng trống và dòng chú thích bắt đầu bằng `#`:

```text
# Tên hiển thị | Chiều rộng | Chiều cao | Tần số quét (Hz)
2560 x 1440 | 2560 | 1440 | 240
1440 x 1440 | 1440 | 1440 | 240
1800 x 1440 | 1800 | 1440 | 240
```

**Quy tắc parser (`parse()` trong `main.rs`):**
- Phải có đúng 4 cột, cột tên không được rỗng.
- 3 cột số phải là số nguyên dương (`u32 > 0`).
- File cấu hình không được trống hoàn toàn (ít nhất 1 chế độ hợp lệ).
- Nếu sai cú pháp, báo rõ số dòng bị lỗi (`Kiểm tra dòng <n>`) và vẫn giữ menu để sửa.

**Lưu trữ dữ liệu:**
```text
%LOCALAPPDATA%\QuickResolutionChanger\
├── config.txt
└── MonitorLayouts\
    ├── BeforeSetup.cfg
    ├── 2560x1440_240Hz.cfg
    ├── 1440x1440_240Hz.cfg
    └── <W>x<H>_<Hz>Hz.cfg
```

> [!NOTE]
> Khi nâng cấp từ `QResPortable` (`v1.0.0`, `v1.1.0`), chương trình tự động sao chép toàn bộ cấu hình từ `%LOCALAPPDATA%\QResPortable\` sang `%LOCALAPPDATA%\QuickResolutionChanger\`. Thư mục cũ được giữ lại, không bị xóa.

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

## Cấu trúc kho mã nguồn

```text
quick-resolution-changer/
├── .gitignore
├── README.md
├── config.example.txt
└── main.rs
```

---

## Biên dịch từ mã nguồn & kiểm thử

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

*(Các file `.exe` của bên thứ ba không được commit vào kho mã nguồn này; thư mục `assets/` đã được thêm vào `.gitignore`.)*

### Lệnh biên dịch bằng `rustc` (Windows MSVC)

Bản tiêu chuẩn:

```powershell
rustc -O main.rs -o QuickResolutionChanger.exe
```

Bản phát hành sạch (bỏ thông tin debug và ký hiệu):

```powershell
rustc -O -C debuginfo=0 -C strip=symbols main.rs -o QuickResolutionChanger.exe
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
- **MultiMonitorTool** (NirSoft, [nirsoft.net](https://www.nirsoft.net))

Vui lòng tải trực tiếp từ nguồn chính thức của tác giả và tuân thủ điều khoản sử dụng khi tự đóng gói lại file thực thi.
