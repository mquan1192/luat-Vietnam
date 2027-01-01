<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:7a0c12,55:b91c1c,100:d9a520&height=190&section=header&text=QLaw&fontSize=52&fontColor=ffffff&fontAlignY=36&desc=Lu%E1%BA%ADt%20Vi%E1%BB%87t%20Nam%20%C2%B7%20Tra%20%C4%91%C3%BAng%20%C4%91i%E1%BB%81u%20lu%E1%BA%ADt%20%C2%B7%20Th%E1%BA%A5y%20r%C3%B5%20ngu%E1%BB%93n%20g%E1%BB%91c&descSize=18&descAlignY=58" width="100%" alt="QLaw · Luật Việt Nam · Tra đúng điều luật · Thấy rõ nguồn gốc" />

**QLaw** là web tra cứu văn bản pháp luật Việt Nam, giúp người đọc tìm tới đúng điều, khoản, điểm và thấy rõ văn bản lấy từ đâu. Viết bằng Rust, chạy trên máy chủ nhà.

[![Mở web](https://img.shields.io/badge/M%E1%BB%9F_web-law.qhome.cloud-b91c1c?style=for-the-badge)](https://law.qhome.cloud/)
[![Phát hành](https://img.shields.io/github/v/release/mquan1192/luat-Vietnam?style=for-the-badge&color=d9a520&label=b%E1%BA%A3n)](https://github.com/mquan1192/luat-Vietnam/releases)
[![Giấy phép](https://img.shields.io/badge/Gi%E1%BA%A5y_ph%C3%A9p-Apache_2.0-555?style=for-the-badge)](LICENSE)

<img src="docs/anh/demo.webp" width="270" alt="Ảnh động trên điện thoại: gõ câu hỏi nghỉ thai sản được mấy tháng, xem câu trả lời kèm căn cứ, mở văn bản tới đúng điều" />

<sub>Trang chạy trên máy thử, khung điện thoại, quay ngày 01/01/2027.</sub>

</div>

> [!IMPORTANT]
> Đây là trang tra cứu cá nhân, không phải cổng thông tin nhà nước. Nội dung trích tự động từ file của nguồn và có thể sai; khi cần căn cứ pháp lý, hãy đối chiếu bản gốc ghi ở Phiếu nguồn.

## ✨ Dùng để làm gì

| | |
|---|---|
| 🔎 **Tìm như nói chuyện** | Gõ có dấu hay không dấu, viết tắt (`nđ`, `tncn`, `bhxh`) hoặc cách nói đời thường (`sổ đỏ`, `bán tải`). Trang ghi rõ đã hiểu câu tìm thế nào. |
| 🎯 **Tới thẳng chỗ cần đọc** | Gõ `Điều 5 Luật Đất đai` hay số hiệu `31/2024/QH15` là mở đúng văn bản, nhảy tới điều. |
| 📖 **Đọc dễ** | Khoản, điểm tách dòng; chỗ dẫn chiếu bấm được; có mục lục, Đọc nhanh, ô tìm trong văn bản (phím `/`) và nút chỉnh cỡ chữ. |
| 🧾 **Rõ nguồn gốc** | Mỗi văn bản có Phiếu nguồn: lấy từ đâu, số Công báo, mã SHA-256 của file gốc, ngày tải. Chép một điều là có sẵn dòng trích dẫn. |
| 🗂️ **Sổ ghi cho AI** | Gom các điều cần dùng, thêm ghi chú, xuất Markdown hoặc prompt "chỉ dựa vào các điều này". Đăng nhập QHome thì cùng một sổ mở được trên mọi máy. |
| 🏷️ **Lọc và theo dõi** | Lọc theo loại, năm, lĩnh vực, tình trạng hiệu lực; xem văn bản sắp có hiệu lực và dòng thời gian ban hành. |

## 🧠 Kỹ thuật nổi bật

| Bài toán | Cách làm | Kết quả đo được | Mã nguồn |
|---|---|---|---|
| 💬 **Người hỏi dùng chữ khác luật** | So nghĩa câu hỏi với từng điều bằng mô hình nhỏ chạy trên CPU, rồi trộn với hạng tìm theo từ | Văn bản đúng nằm trong 3 kết quả đầu ở 108/115 câu mẫu; chỉ tìm theo từ thì 83/115 | [`nghia.rs`](src/nghia.rs) |
| ⌨️ **Gõ không dấu** | Khôi phục dấu theo thống kê cặp âm tiết của chính kho, không cần mô hình | Điều đúng trong 3 điều đầu ở 70/111 câu; không thêm dấu thì 7/111 | [`them_dau.rs`](src/web/them_dau.rs) |
| 🤖 **Chọn điều hợp nhất** | Kết quả nhanh hiện trước; mô hình lớn đọc 30 đến 40 điều rồi chọn 3, máy đông thì dùng mô hình nhỏ | Có điều đúng ở 104/115 câu, đứng đầu ở 86 câu | [`ai_chon.rs`](src/web/ai_chon.rs) |
| 🚦 **Nhiều người hỏi AI cùng lúc** | AI chạy ở hàng chờ riêng, câu trùng chỉ tính một lần | 40 người cùng lúc: mở văn bản trung vị 7 ms (trước là 1.793 ms); đổi lại, khối AI chờ trung vị 28 giây | [`hang_cho.rs`](src/web/hang_cho.rs) |
| 📜 **File cũ, nhiều định dạng** | Ghép văn bản đăng rải nhiều số Công báo, đổi phông TCVN3 sang Unicode, nhận dạng chữ bản scan | Mỗi lần dựng kho đều kiểm; CI không cho qua khi văn bản thiếu phần hoặc không tách được điều | [`kiem.rs`](src/kiem.rs) |
| 🛡️ **Trang gọn và kín** | HTML dựng ở máy chủ, chữ nhúng sẵn, CSP chỉ cho tài nguyên cùng nguồn và khung đăng nhập QHome | Tắt JavaScript vẫn tìm, lọc và đọc được | [`mod.rs`](src/web/mod.rs) |

<sub>Đo ngày 24/12/2026 trên bản v0.1.13, máy thử 4 nhân, kho 27.584 văn bản; riêng số 40 người cùng lúc đo trên kho 21.924 văn bản (<a href="https://github.com/mquan1192/luat-Vietnam/pull/27">PR 27</a>, <a href="https://github.com/mquan1192/luat-Vietnam/pull/40">PR 40</a>). Bộ câu hỏi và cách đo: <a href="tests/do-tim/README.md">tests/do-tim</a>; chi tiết: <a href="docs/TRANG_THAI.md">docs/TRANG_THAI.md</a>.</sub>

```mermaid
flowchart LR
    N["🌐 Công báo · vanban.chinhphu.vn<br/>và các nguồn khác"] -->|"luat: tải, ghi SHA-256"| R["📄 Bản gốc"]
    R -->|"trích chữ, tách điều, kiểm"| D[("Kho dữ liệu<br/>data/ và kb/")]
    D --> T["🔎 Chỉ mục từ<br/>(Tantivy)"]
    D --> V["🧠 Kho vectơ<br/>theo nghĩa"]
    T --> W["🦀 luat-web<br/>trộn hạng, dựng HTML"]
    V --> W
    W --> B["📱 Người đọc"]
```

## 🚦 Trạng thái

Tính năng gộp vào `main` rồi gom lại thành bản phát hành, nên trang đang mở có thể chậm hơn repo.

| Mục | Hiện tại (đo ngày 01/01/2027) |
|---|---|
| Giai đoạn | Đang chạy |
| Bản phát hành v0.1.23 | 27.355 văn bản, 387.157 điều, dữ liệu đến 31/12/2026 |
| Mới ở v0.1.23 | Đầu trang theo mẫu chung của các trang QHome: nút Đăng nhập và A+ có ở mọi cỡ màn, menu rê chuột là mở, sáng tối và chữ to nhớ chung giữa các trang. Đã đăng nhập ở trang QHome khác thì mở QLaw là được nhận ra, không thấy trang đăng nhập nháy qua |
| Mới ở v0.1.22 | Icon chữ Q mới theo khuôn chung của các trang QHome: logo đầu trang, favicon, icon màn hình chính, logo động, ảnh chia sẻ |
| Mới ở v0.1.21 | Rà lại kho: thêm 6.478 quan hệ sửa đổi, 580 văn bản đổi tình trạng hiệu lực, 139 văn bản có thêm chữ. Trên Safari, mở thẳng một điều trong luật dài đã tới đúng chỗ; nút Quay lại về đúng điều đang đọc |
| Mới ở v0.1.20 | Trang không giật khi tải, tìm tên luật có dòng mở thẳng văn bản, trang Trả lời nhanh gập theo lĩnh vực, đọc văn bản trên điện thoại gọn hơn. Sửa quan hệ giữa nghị định và luật bị ghi nhầm. Có toàn văn Luật Ngân sách nhà nước 59/2026/QH16. Đăng nhập và sổ ghi theo tài khoản đã có trong bản này nhưng mặc định tắt |
| Chưa đủ | Điều ước quốc tế: 838 văn bản đọc được toàn văn, khoảng 1.080 văn bản mới có thông tin và liên kết nguồn |

Từng tính năng nằm ở bản nào và cách đếm: [`docs/TRANG_THAI.md`](docs/TRANG_THAI.md).

## 📸 Ảnh

<table>
<tr>
<td width="50%"><img src="docs/anh/trang-chu.webp" alt="Trang chủ: ô tìm to và bốn thẻ"><br><sub><b>Trang chủ</b>: ô tìm to, bốn thẻ và hai menu Văn bản, Tính toán.</sub></td>
<td width="50%"><img src="docs/anh/tim-kiem.webp" alt="Kết quả tìm cho câu nghỉ thai sản được mấy tháng"><br><sub><b>Tìm "nghỉ thai sản được mấy tháng"</b>: trả lời nhanh kèm căn cứ, bên dưới là điều khớp nhất và danh sách đầy đủ.</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/anh/van-ban.webp" alt="Trang văn bản Luật Đất đai"><br><sub><b>Trang văn bản</b>: mục lục, tình trạng hiệu lực, so với văn bản cũ và mới, Phiếu nguồn.</sub></td>
<td width="50%"><img src="docs/anh/toi.webp" alt="Danh mục văn bản ở giao diện tối"><br><sub><b>Danh mục, giao diện tối</b>: lọc theo loại, năm, tình trạng hiệu lực.</sub></td>
</tr>
</table>

<sub>Chụp ngày 01/01/2027 trên máy thử không bật AI, nên không có khối "AI chọn".</sub>

## 🚀 Chạy thử

Cần: Rust 1.88 trở lên ([rustup](https://rustup.rs)).

```bash
cargo build --release
./target/release/luat-web --data . --listen 127.0.0.1:8090   # mở http://127.0.0.1:8090/, thấy ô tìm là đạt
```

Lần đầu máy dựng chỉ mục trước khi mở cổng. Bản clone chỉ có các văn bản nằm trong git; thông tư, quyết định ở gói riêng và tìm theo nghĩa cần tải mô hình, xem [`docs/VAN_HANH.md`](docs/VAN_HANH.md).

## 🛠️ Vận hành

| Việc | Lệnh hoặc nơi xem |
|---|---|
| Máy chạy | Linux x86_64, glibc từ 2.39 (Debian 13 trở lên); từ v0.1.11 build trong container Debian 13 |
| Cài lần đầu | [`deploy/cai-lan-dau.sh`](deploy/cai-lan-dau.sh) |
| Cập nhật | `sudo deploy/cai-ban-phat-hanh.sh` (bản mới nhất) hoặc thêm tên tag |
| Quay lại bản cũ | `sudo deploy/cai-ban-phat-hanh.sh --ve <tag>` |
| Log | `journalctl -u luat-web` |
| Kiểm sống | `/healthz` |
| Cập nhật dữ liệu | Workflow `cap-nhat` chạy hằng ngày và mở PR dữ liệu; bấm chạy trên nhánh khác `main` là chạy thử, không lưu |
| Báo khi hỏng | Workflow `canh-bao` mở issue nhãn `canh-bao` |
| Cấu hình, bí mật | Biến môi trường trong [`luat-web.service`](deploy/luat-web.service); token đặt ở `/etc/qhome/qlaw.env` |

## 📁 Cấu trúc

| Đường dẫn | Là gì |
|---|---|
| `src/` | Công cụ `luat` (thu thập, tách điều, dựng kho) |
| `src/web/`, `src/bin/luat-web.rs` | Máy chủ web và máy tìm |
| `cong-cu/` | Công cụ chạy khi cần (ảnh bảng, biển báo, sửa dấu, logo, đo máy tìm) và cảnh báo khi trang hỏng |
| `raw/` | `meta.json` của từng bản gốc: URL, thời điểm tải, SHA-256 |
| `data/` | Văn bản đã tách điều, danh mục, thẻ trả lời soạn sẵn, luật Nhật |
| `kb/` | Bộ kiến thức Markdown, mỗi văn bản một trang |
| `goi/` (không vào git) | Gói thông tư, quyết định, phát hành qua GitHub Releases |
| `deploy/` | Script cài, cập nhật và mẫu systemd |
| `tests/` | Kiểm thử và bộ câu hỏi đo máy tìm |

## ✅ Kiểm trước khi merge

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets -p cong-cu -p canh-bao -- -D warnings
cargo test
cargo test -p cong-cu -p canh-bao
cargo run --release -- build && git diff --exit-code kb data docs/KIEM_TRA.md   # KB khớp với dữ liệu
cargo run --release -- kiem-tra   # không còn văn bản bị cắt, thiếu điều
```

## 📚 Tài liệu

| Bạn cần | Xem |
|---|---|
| Tính năng nào đã phát hành, số đo | [`docs/TRANG_THAI.md`](docs/TRANG_THAI.md) |
| Cách tìm, các trang, giao diện | [`docs/WEB.md`](docs/WEB.md) |
| Phát hành, cài, cấu hình | [`docs/VAN_HANH.md`](docs/VAN_HANH.md) |
| Lệnh thu thập và dựng kho | [`docs/THU_THAP.md`](docs/THU_THAP.md) |
| Nguồn đã thử, nguồn chặn | [`docs/NGUON.md`](docs/NGUON.md) |
| Giao diện và bản dịch Anh, Nhật | [`docs/NGON_NGU.md`](docs/NGON_NGU.md), [`docs/BAN_DICH.md`](docs/BAN_DICH.md) |
| Kho luật Nhật Bản | [`docs/LUAT_NHAT.md`](docs/LUAT_NHAT.md) |
| Dữ liệu đến ngày nào, theo từng loại | [`TONG-HOP.md`](kb/luat/van-ban/TONG-HOP.md) |
| Tra kho bằng Claude Code | `/kb-search <câu hỏi>` |

## ⚠️ Giới hạn

- Lĩnh vực, quan hệ và tình trạng hiệu lực do máy suy ra, có thể sai; hãy đối chiếu văn bản gốc.
- Bản scan nhận dạng bằng OCR có thể sai chữ, sai số. Trang văn bản có cảnh báo.
- Kho chỉ có văn bản trung ương, chưa có văn bản của địa phương.
- vbpl.vn chặn truy cập tự động. Tình trạng hiệu lực lấy từ nguồn này là bản sao công khai, không cập nhật hằng ngày.

## 📄 Giấy phép

Mã nguồn: [Apache-2.0](LICENSE). Phông Be Vietnam Pro và Source Serif 4: OFL. Tình trạng hiệu lực và một phần toàn văn lấy từ [bản sao vbpl.vn](docs/NGUON.md#bản-sao-vbplvn) do Thịnh Ngô tổng hợp: CC BY 4.0.
