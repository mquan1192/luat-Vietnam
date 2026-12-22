<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&amp;color=0:7a0c12,55:b91c1c,100:d9a520&amp;height=190&amp;section=header&amp;text=QLaw&amp;fontSize=46&amp;fontColor=ffffff&amp;fontAlignY=36&amp;desc=Lu%E1%BA%ADt%20Vi%E1%BB%87t%20Nam%20%C2%B7%20Tra%20%C4%91%C3%BAng%20%C4%91i%E1%BB%81u%20lu%E1%BA%ADt%20%C2%B7%20Th%E1%BA%A5y%20r%C3%B5%20ngu%E1%BB%93n%20g%E1%BB%91c&amp;descSize=18&amp;descAlignY=58&amp;animation=fadeIn" width="100%" alt="QLaw · Luật Việt Nam · Tra đúng điều luật · Thấy rõ nguồn gốc" />

<img src="https://readme-typing-svg.demolab.com?font=Be+Vietnam+Pro&amp;weight=600&amp;size=21&amp;pause=1300&amp;color=B91C1C&amp;center=true&amp;vCenter=true&amp;width=760&amp;lines=H%C6%A1n+26.000+v%C4%83n+b%E1%BA%A3n%2C+h%C6%A1n+369.000+%C4%91i%E1%BB%81u;G%C3%B5+%22%C4%91%C4%83ng+ki%E1%BB%83m+b%C3%A1n+t%E1%BA%A3i%22+v%E1%BA%ABn+ra+%C4%91%C3%BAng+th%C3%B4ng+t%C6%B0;M%E1%BB%97i+v%C4%83n+b%E1%BA%A3n+ghi+ngu%E1%BB%93n+v%C3%A0+m%C3%A3+%C4%91%E1%BB%91i+chi%E1%BA%BFu+b%E1%BA%A3n+g%E1%BB%91c" alt="Hơn 26.000 văn bản; gõ đời thường vẫn ra đúng văn bản; mỗi văn bản ghi nguồn" />

QLaw (tên cũ Luật Việt Nam) là web tra cứu văn bản pháp luật Việt Nam tới từng điều, khoản, điểm. Viết bằng Rust, chạy trên máy chủ nhà.

[![Mở web](https://img.shields.io/badge/M%E1%BB%9F_web-qhome.cloud%2Fluat-b91c1c?style=for-the-badge)](https://qhome.cloud/luat/)
[![Rust](https://img.shields.io/badge/Rust-axum_%C2%B7_Tantivy-8a1c12?style=for-the-badge&logo=rust&logoColor=white)](#web-tra-cứu)
[![Phát hành](https://img.shields.io/github/v/release/mquan1192/luat-Vietnam?style=for-the-badge&color=d9a520&label=b%E1%BA%A3n)](https://github.com/mquan1192/luat-Vietnam/releases)
[![Giấy phép](https://img.shields.io/badge/Gi%E1%BA%A5y_ph%C3%A9p-Apache_2.0-555?style=for-the-badge)](LICENSE)

<img src="docs/anh/trang-chu.jpg" width="88%" alt="Trang chủ: ô tìm, số văn bản, số điều đã tách" />

</div>

## ✨ Dùng để làm gì

| | |
|---|---|
| 🔎 **Tìm như nói chuyện** | Gõ có dấu hay không dấu, viết tắt (`nđ`, `tncn`, `bhxh`) hay cách nói đời thường (`sổ đỏ`, `bán tải`, `đăng kiểm`). Máy tự tìm thêm theo cách văn bản thật sự viết và nói rõ đã hiểu thế nào. |
| 🎯 **Tới thẳng chỗ cần đọc** | Gõ `Điều 5 Luật Đất đai` hay đúng số hiệu `31/2024/QH15` là mở luôn văn bản, nhảy tới điều. Kết quả gom theo văn bản, bản mới nhất đứng đầu. |
| 📖 **Đọc dễ** | Khoản, điểm tách dòng; "khoản 2 Điều 5", "Điều này" và số hiệu văn bản khác bấm được. Thẻ Đọc nhanh, ô tìm trong văn bản (phím `/`), mục lục thu theo chương, chữ to nhỏ tùy ý. |
| 🧾 **Rõ nguồn gốc** | Mỗi văn bản có Phiếu nguồn: lấy từ đâu, đăng Công báo số nào, file gốc kèm SHA-256, ngày tải. Chép một điều, khoản hay điểm là có sẵn dòng trích dẫn. |
| 🗂️ **Sổ ghi cho AI** | Gom các điều cần dùng, thêm ghi chú, xuất Markdown hoặc thành prompt "chỉ dựa vào các điều này" để hỏi AI. |
| 🏷️ **Lọc và theo dõi** | Lọc theo loại, năm, lĩnh vực, tình trạng hiệu lực; trang chủ có văn bản sắp có hiệu lực, dòng thời gian ban hành, lối vào theo tình huống. |

## 📸 Ảnh màn hình

<table>
<tr>
<td width="50%"><img src="docs/anh/tim-kiem.jpg" alt="Kết quả tìm cho đăng kiểm bán tải"><br><sub><b>Tìm "đăng kiểm bán tải"</b>: máy hiểu thành kiểm định, ô tô tải, pickup và đưa thông tư đúng lên đầu.</sub></td>
<td width="50%"><img src="docs/anh/van-ban.jpg" alt="Trang văn bản Luật Đất đai"><br><sub><b>Trang văn bản</b>: mục lục, Đọc nhanh, tìm trong văn bản, Phiếu nguồn.</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/anh/tinh-huong.jpg" alt="Tra theo tình huống và tổng quan"><br><sub><b>Tra theo tình huống</b>: lối vào cho kế toán, nhân sự, người dân.</sub></td>
<td width="50%" align="center"><img src="docs/anh/dien-thoai.jpg" width="46%" alt="Đọc trên điện thoại"><br><sub><b>Trên điện thoại</b>: khoản, điểm tách dòng, bấm số để chép đúng chỗ.</sub></td>
</tr>
</table>

## 📊 Con số

| Văn bản | Điều đã tách | Loại văn bản | Nguồn |
|:---:|:---:|:---:|:---:|
| **hơn 26.000** | **hơn 369.000** | **18** | Công báo, vanban.chinhphu.vn, bản sao vbpl.vn, anle.toaan.gov.vn, treaty.mofa.gov.vn |

Ngày tổng hợp dữ liệu: xem [`kb/luat/van-ban/TONG-HOP.md`](kb/luat/van-ban/TONG-HOP.md) (dữ liệu đã đối chiếu với nguồn đến ngày nào, theo từng loại văn bản).

> [!NOTE]
> Đây là trang tra cứu cá nhân, không phải cổng thông tin nhà nước. Nội dung trích tự động; khi cần căn cứ pháp lý, hãy đối chiếu bản gốc ghi ở Phiếu nguồn.

---

## 🧱 Kỹ thuật

Kho này thu thập văn bản pháp luật từ nguồn chính thống của Nhà nước, lưu bản gốc kèm nguồn, tổng hợp thành bộ KB (Markdown) và dựng web tra cứu `luat-web` (Rust, axum + Tantivy). Các mục dưới đây dành cho người vận hành và phát triển.

## Phạm vi hiện tại

| Hạng mục | Trạng thái |
|---|---|
| Nguồn Công báo (congbao.chinhphu.vn) | Đang dùng. Đã thu Luật, Văn bản hợp nhất của Văn phòng Quốc hội (`vbhn-vpqh`) và Nghị định (2.759 văn bản, kèm khoảng 1.100 thông tư, quyết định... Công báo xếp chung mục). Các loại khác bật bằng `--loai`. Bản gốc trên R2 chỉ giữ luật, bộ luật, hiến pháp, pháp lệnh, văn bản hợp nhất (gói free); văn bản dưới luật dẫn về link nguồn, có sha256 để đối chiếu. |
| Nguồn CSDL quốc gia về pháp luật (vbpl.vn) | Chưa dùng được: trang có lớp kiểm tra chống bot, chặn truy cập tự động. Hướng xử lý ở [docs/NGUON.md](docs/NGUON.md). |
| Nguồn Bộ pháp điển (phapdien.moj.gov.vn) | Chưa dùng được: máy chủ ngắt kết nối từ môi trường thu thập. |
| Văn bản chỉ đạo điều hành (vanban.chinhphu.vn, `classid=2`) | Đang dùng từ năm 2025: công điện, thông báo, quyết định cá biệt, công văn của Chính phủ, Thủ tướng Chính phủ, Văn phòng Chính phủ. Không phải văn bản quy phạm nên không vào KB và chỉ mục toàn văn; `data/dieu-hanh/<năm>.json` chỉ giữ số hiệu, ngày, trích yếu và liên kết nguồn, không tải file. |
| Bộ KB | `kb/luat/van-ban/`, một trang cho mỗi văn bản, tách Phần / Chương / Mục / Điều. Thông tư, Thông tư liên tịch, Quyết định nằm trong gói `goi/` (xem dưới). |
| Trường suy ra | `linh_vuc` (12 nhóm gom từ chủ đề Bộ pháp điển, theo từ khóa trích yếu), `quan_he` / `bi_tac_dong` (sửa đổi, hướng dẫn, làm hết hiệu lực, bãi bỏ một phần; nhận từ trích yếu, điều "Hiệu lực thi hành" và điều khoản thi hành ở cuối văn bản), `tinh_trang` (còn / chưa có / hết hiệu lực theo dữ liệu trong kho, tính tới mốc tổng hợp; văn bản ghi rõ thời hạn áp dụng thì hết hiệu lực khi qua ngày đó; văn bản cấp dưới không làm văn bản cấp trên hết hiệu lực). Đều là phân loại tự động, phải đối chiếu văn bản gốc. |
| Web tra cứu | `luat-web` (Rust, axum + Tantivy): tìm tới từng điều, gõ có dấu hoặc không dấu, lọc theo loại / năm, trang văn bản có mục lục, khoản / điểm tách dòng và nguồn. Xem mục "Web tra cứu". |

## Cấu trúc thư mục

| Thư mục | Nội dung |
|---|---|
| `src/` | Mã Rust của công cụ `luat` (thu thập, trích docx, tách điều, dựng KB) |
| `raw/congbao/<mã>/` | `meta.json` (URL trang, URL file, thời điểm tải, sha256). File gốc `.docx` / `.doc` / `.pdf` nằm cùng thư mục trên máy thu thập, không đưa lên git |
| `data/van-ban/*.json` | Dữ liệu đã tách cấu trúc, dùng cho web sau này |
| `data/catalog.json` | Danh mục gọn (không kèm toàn văn) và mốc `tong_hop_den` |
| `data/manifest.json` | Trạng thái thu thập theo nguồn và loại văn bản |
| `kb/` | Bộ KB theo gói `kb` của ai-skills: `INDEX.md`, `TONG-HOP.md`, `_sources.md`, trang từng văn bản |
| `.qkb/`, `kb.config.json`, `.claude/` | Công cụ chỉ mục và skill tra KB (gói `kb` 2.3.1) |
| `deploy/` | Mẫu systemd để chạy cập nhật định kỳ trên máy nhà |
| `tools/icon/` | Script sinh logo, favicon, icon PWA của QLaw |
| `goi/` (không vào git) | Gói Thông tư, Thông tư liên tịch, Quyết định: `data/`, `kb/`, `docs/` cùng cấu trúc như gốc repo. `luat build` dựng khi máy có bản gốc; `deploy/dong-goi-du-lieu.sh` đóng gói `luat-du-lieu-goi.tar.gz` để đưa lên GitHub Releases. `meta.json` bản gốc của chúng vẫn ở `raw/` trong git |

File gốc không đưa lên git vì có file tới hàng trăm MB (bản .doc chứa ảnh scan) và tổng dung lượng lên tới hàng GB. Bản gốc lưu trên máy thu thập (máy nhà), git giữ `meta.json` có sha256 để đối chiếu, cùng phần đã trích trong `data/` và `kb/`. Clone mới chạy `luat build` vẫn ra cùng KB vì dùng lại `data/van-ban/*.json`.

Thứ tự lấy toàn văn: `.docx` gốc → `.doc` chuyển sang `.docx` bằng LibreOffice → PDF trích bằng `pdftotext`. PDF chỉ tải khi nguồn không có bản Word (hoặc chạy với `--pdf`). Bản PDF scan ảnh không có lớp chữ thì trang KB ghi chú "chưa có toàn văn".

## Cách chạy

Yêu cầu: Rust 1.87 trở lên (cài qua <https://rustup.rs>). Để trích bản cũ: LibreOffice (`soffice`) cho `.doc`, `pdftotext` (gói poppler-utils) cho PDF.

```bash
cargo build --release

# Thu văn bản mới (mặc định: Luật), rồi dựng lại KB
./target/release/luat crawl

# Luật, pháp lệnh hợp nhất của Văn phòng Quốc hội
./target/release/luat crawl --loai van-ban-hop-nhat --chi-gom vbhn-vpqh

# Chỉ lấy văn bản quy phạm (số hiệu có năm, vd. 37/2026/QĐ-TTg), bỏ quyết định cá biệt (1273/QĐ-TTg)
./target/release/luat crawl --loai quyet-dinh --chi-qppl --full
# Chạy bù theo từng đoạn: đọc 50 trang danh sách bắt đầu từ trang 101 (không ghi mốc "đã thu đủ")
./target/release/luat crawl --loai quyet-dinh --chi-qppl --tu-trang 101 --max-pages 50

# Thêm loại khác: xem danh sách
./target/release/luat loai
./target/release/luat crawl --loai nghi-dinh,thong-tu

# Bổ sung cho văn bản thu trước: chuyển .doc, tải PDF khi nguồn không có bản Word
./target/release/luat chuyen-doc
./target/release/luat bo-sung-pdf

# Chỉ dựng lại data/ và kb/ từ raw/ (không cần mạng)
./target/release/luat build
```

Nguồn chính thống thứ hai, Hệ thống văn bản Chính phủ (vanban.chinhphu.vn), để lấp các luật Công báo không có:

```bash
./target/release/luat vanban                 # luật của Quốc hội 1992 đến nay, bỏ qua số hiệu đã có
./target/release/luat vanban --co-quan ubtvqh --tat-ca   # thêm pháp lệnh, nghị quyết của UBTVQH
./target/release/luat vanban --co-quan chinh-phu --loai nghi-dinh   # Nghị định cũ của Chính phủ (cả hoi-dong-chinh-phu)
./target/release/luat vanban --co-quan moi-co-quan --tu-nam 2026 --tat-ca   # mọi cơ quan trung ương (cả bộ, ngành), bỏ văn bản UBND, HĐND
./target/release/luat vanban-bu --limit 20   # tra theo số hiệu các văn bản thiếu toàn văn (--nam 2026 để lọc năm), chỉ tải raw, không dựng KB
./target/release/luat dieu-hanh --tu-nam 2025   # danh sách văn bản chỉ đạo điều hành (--moi-nhat: chỉ 500 văn bản mới nhất mỗi năm)
./target/release/luat an-le                  # án lệ của Tòa án nhân dân tối cao, cập nhật trạng thái áp dụng
./target/release/luat dieu-uoc               # danh mục điều ước quốc tế (Bộ Ngoại giao): thuộc tính và liên kết
./target/release/luat dieu-uoc --tai --limit 40   # thêm toàn văn nhóm ưu tiên (--tat-ca: cả nhóm vay, viện trợ, hợp tác ngành)
./target/release/luat ocr --nguon dieuuoc    # nhận dạng chữ riêng điều ước (cần thêm tesseract-ocr-eng cho bản tiếng Anh)
./target/release/luat nhat                   # nguyên văn luật Nhật Bản từ e-Gov (docs/LUAT_NHAT.md)
./target/release/luat nhat --soat            # soát bản dịch tiếng Việt với nguyên văn đang có
python3 tools/vbpl_nap.py                    # tình trạng hiệu lực và văn bản thiếu, từ bản sao công khai của vbpl.vn (pip install duckdb)
./target/release/luat ocr                    # nhận dạng chữ cho PDF scan, trang scan lẫn trong PDF, ảnh scan (cần tesseract-ocr, tesseract-ocr-vie)
./target/release/luat nhung --mo-hinh mo-hinh   # kho vectơ cho tìm theo nghĩa (cần mô hình, xem mục Web tra cứu)
```

Máy mới clone không có file gốc, nên văn bản còn ghi chú "chưa nhận dạng chữ" hoặc "chưa chuyển đổi" phải tải lại file trước khi xử lý:

```bash
./target/release/luat tai-goc                # tải lại đúng các file đang chờ OCR / chờ chuyển, đối chiếu sha256
./target/release/luat chuyen-doc --no-build
./target/release/luat ocr                    # OCR xong thì dựng lại KB
```

`deploy/luat-cap-nhat.sh` làm đủ chuỗi: Công báo mọi loại, vanban.chinhphu.vn năm hiện tại, chuyển .doc, OCR, rồi dựng KB một lần. Biến `LUAT_DOT` chọn đợt chạy:

| `LUAT_DOT` | Làm gì |
|---|---|
| `ngay` (mặc định) | Công báo, vanban.chinhphu.vn, chỉ đạo điều hành, chuyển .doc, OCR bản mới |
| `tuan` | Như `ngay`, thêm án lệ, điều ước quốc tế, bản sao vbpl.vn, tra lại văn bản chưa có toàn văn, OCR phần tồn |
| `an-le`, `dieu-uoc`, `vbpl`, `ocr` | Chỉ một việc đó |
| `tu-dong` | `tuan` vào Chủ nhật, các ngày khác `ngay` |

OCR ghi độ tin cậy vào ghi chú của văn bản. Trang có độ tin cậy dưới 80% được nhận dạng lại ở 400 dpi, dưới 60% thì dò thêm hướng trang. Danh sách nguồn đã thử nằm ở [docs/NGUON.md](docs/NGUON.md).

Có hai cách chạy hằng ngày, chọn một:

- GitHub Actions (workflow `cap-nhat`, đặt lịch 01:47 giờ Việt Nam, GitHub có thể trễ vài giờ; hoặc bấm "Run workflow" rồi chọn đợt): chạy script trên máy của GitHub, đẩy lên nhánh `du-lieu/cap-nhat-<ngày>` và mở một PR dữ liệu; PR còn mở thì các ngày sau cộng dồn vào PR đó. Gói Thông tư, Quyết định đưa lên bản phát hành `du-lieu`. Lần chạy đầu lấy gói nền `luat-du-lieu-goi.tar.gz` ở bản phát hành chính thức mới nhất, nên bản đó phải có gói của đúng bản đang dùng; gói nền ít văn bản hơn `GOI_TOI_THIEU` trong workflow thì workflow dừng. Máy nhà chỉ cần `deploy/luat-keo-du-lieu.timer` (05:30) để kéo `main` và gói về rồi khởi động lại `luat-web`. Để workflow tự mở PR, bật "Allow GitHub Actions to create and approve pull requests" trong Settings, Actions, General; chưa bật thì nhánh vẫn được đẩy, các ngày sau cộng dồn vào nhánh đó, và mở PR bằng tay. Muốn PR dữ liệu tự gộp thì đặt biến `LUAT_TU_GOP` = `1` (Settings, Secrets and variables, Actions, Variables): workflow chỉ gộp khi thu thập không lỗi, thay đổi chỉ nằm ở phần dữ liệu và số văn bản không giảm. CI không tự chạy trên PR do Actions mở, nên workflow tự chạy `luat build` và `luat kiem-tra` trước khi đẩy.
- Máy nhà (`deploy/luat-cap-nhat.timer`): thu thập và OCR tại chỗ, cần tesseract, LibreOffice và quyền push.

File của nguồn này là PDF, .doc hoặc .rtf; bản .doc / .rtf chuyển bằng `luat chuyen-doc`, bản PDF scan nhận dạng bằng OCR và trang KB ghi rõ "có thể sai chữ, số, đối chiếu bản PDF gốc". Khi một số hiệu có ở nhiều nguồn, kho giữ một bản theo thứ tự Công báo, vanban.chinhphu.vn, rồi các nguồn còn lại.

Văn bản được viện dẫn mà kho chưa có:

```bash
./target/release/luat thieu   # ghi docs/CAN_BO_SUNG.md và data/can-bo-sung.json
```

Nhập file anh tự tải về (Word, PDF):

```bash
./target/release/luat nhap nhap/                      # cả thư mục, nguồn mặc định "thuvienphapluat.vn (nhập tay)"
./target/release/luat nhap nhap/a.docx --url "<link trang đã tải>" --so 35/2018/QH14
```

Công cụ tự nhận số hiệu, loại, ngày, trích yếu, cơ quan từ phần đầu và khối ký cuối văn bản; không nhận ra số hiệu thì báo và yêu cầu `--so`. Số hiệu đã có trong kho thì bỏ qua. File lưu ở `raw/nhap/<12 ký tự đầu SHA-256>/`, trang web và KB ghi tên nguồn này; `deploy/r2-dong-bo.sh` không đưa `raw/nhap/` lên R2 công khai.

Bảng trong `docs/CAN_BO_SUNG.md` xếp theo số văn bản trong kho nhắc tới. Dòng thuộc loại có trên Công báo mà kho chưa thu thập ghi sẵn lệnh `luat crawl --loai ...`. Các dòng khác có link tìm trên Công báo, vbpl.vn và thuvienphapluat để người dùng tự mở và tự tải; công cụ không tải tự động từ trang thương mại.

Quy tắc thu thập:

- Tối đa 1 yêu cầu mỗi giây (`--delay-ms`, không cho đặt dưới 1000).
- Lỗi mạng, HTTP 429 / 5xx: thử lại 4 lần, giãn cách 2, 4, 8, 16 giây. HTTP 4xx khác: bỏ qua văn bản đó, ghi vào nhật ký lỗi, không tìm cách vượt chặn.
- Chạy tăng dần: một loại đã thu đủ một lần thì lần sau dừng ở trang danh sách đầu tiên không còn văn bản mới. `--full` để đi lại toàn bộ.
- Văn bản chỉ được coi là đã tải khi có `meta.json`; lần chạy bị ngắt giữa chừng sẽ tải lại văn bản dở.

## Văn bản dài, phông cũ và kiểm tra độ đầy đủ

- Văn bản dài bị Công báo chia qua nhiều số ("Xem tiếp Công báo số ..."), mỗi số một file. `luat` tải và ghép mọi phần theo thứ tự trên trang nguồn, bỏ đoạn nối giữa hai số (chữ ký số, đầu trang). Kho cũ thiếu phần thì chạy `luat bo-sung-pdf`.
- Văn bản cũ gõ phông TCVN3 (.VnTime) được chuyển sang Unicode khi dựng (`src/tcvn3.rs`). File .rtf của nguồn thiếu ngoặc đóng được sửa trên bản sao trước khi LibreOffice chuyển.
- Mỗi lần `luat build` sinh `docs/KIEM_TRA.md` và `data/kiem-tra.json`: văn bản thiếu phần, còn dòng "Xem tiếp", luật không tách được điều là **lỗi**; điều nhảy cóc, không bắt đầu từ Điều 1, thiếu câu "... thông qua", nguồn chỉ có trang bìa là **cảnh báo** để rà tay (phần lớn đến từ bản PDF scan đọc bằng OCR).
- `luat kiem-tra` thoát mã 1 khi còn lỗi; CI chạy lệnh này.

## "Tổng hợp đến ngày" được tính thế nào

Mỗi loại văn bản ghi `checked_at` vào `data/manifest.json` khi lần chạy đi tới phần dữ liệu đã có (hoặc hết danh sách) mà không có lỗi. Mốc "tổng hợp đến ngày" của cả kho là `checked_at` sớm nhất trong các loại đã thu. Lần chạy dừng sớm vì `--limit`, `--max-pages` hay lỗi chỉ cập nhật "lần chạy gần nhất", không đẩy mốc này lên. Với vanban.chinhphu.vn, lần chạy từ một năm gần đây (cập nhật hằng ngày, `--tu-nam <năm> --tat-ca --moi-nhat`) chỉ dời mốc của những mục từng thu đủ mà nó phủ được: không lỗi, và danh sách 500 văn bản mới nhất có gặp văn bản đã có trong kho. Kho không theo dõi lệnh công bố luật của Chủ tịch nước (`.../L-CTN`).

## Web tra cứu

```bash
cargo build --release
./target/release/luat-web --data . --listen 127.0.0.1:8090            # http://127.0.0.1:8090/
./target/release/luat-web --data . --base /luat \
  --goc-base https://goc.example.com                                    # chạy sau reverse proxy, link bản gốc về R2
```

- Trang chủ là trang tổng quan: văn bản sắp có hiệu lực kèm số ngày còn lại, sáu lối vào, thang văn bản pháp luật (Điều 4 Luật Ban hành văn bản quy phạm pháp luật), dòng thời gian ban hành theo năm, danh sách văn bản theo nhóm và số văn bản theo từng nguồn. Số liệu tính từ `data/catalog.json` mỗi lần dựng trang.
- Danh mục (`/danh-muc`): hiện rõ số văn bản đang có và số khớp bộ lọc; tìm theo tên hoặc số hiệu (có dấu, không dấu), lọc theo loại (kèm số đếm) và năm, sắp xếp, xem dạng thẻ hoặc bảng, 20 / 50 / 100 văn bản mỗi trang; phân trang đánh số và ô nhảy tới trang. Mọi lựa chọn nằm trên URL nên gửi liên kết cho người khác được.
- Lần đầu chạy dựng chỉ mục vào `<data>/.index` (khoảng 10 giây, ~100 MB đĩa); dữ liệu đổi thì tự dựng lại.
- Đo trên 1.047 văn bản / 62.502 điều: RAM khi chạy ~60-75 MB (đỉnh ~110 MB lúc dựng chỉ mục), trang tìm kiếm 3-5 ms, 600 yêu cầu song song 32 luồng trong ~1 giây.
- Trang: `/` (tìm kiếm, thống kê), `/tim?q=&loai=&nam=&lv=&tt=&cq=&sx=&td=` (`cq` cơ quan ban hành; `sx=moi|cu` sắp theo ngày ban hành trong các kết quả khớp tốt; `td=1` chỉ tìm trong tên văn bản), `/danh-muc`, `/tong-hop`, `/thay-doi`, `/thay-doi/<mã>`, `/thay-doi/<mã luật mới>/<mã luật cũ>`, `/van-ban/<mã>#dieu-<số>` (khoản, điểm: `#dieu-5-k2`, `#dieu-5-k2-a`), `/goi-y?q=` (gợi ý khi gõ, JSON), `/healthz`. Gõ đúng số hiệu (vd. `45/2013/QH13`) mở thẳng văn bản.
- Câu hỏi ("cách tính lương hưu", "điều kiện hưởng trợ cấp thất nghiệp"): trang đầu có thẻ "Điều khớp nhất", trích nguyên văn phần đầu của điều đứng đầu (khoảng 900 ký tự, dừng trước bảng) kèm tên văn bản, tình trạng hiệu lực và liên kết đọc cả điều. Trong họ văn bản đứng đầu, thẻ lấy bản còn hiệu lực trước; văn bản hết hiệu lực thì không có thẻ. Thẻ chỉ trích, không diễn giải.
- Tìm theo nghĩa (tùy chọn): câu hỏi từ hai từ trở lên còn được so nghĩa với từng điều của mọi văn bản trong kho (khoảng 341.000 điều), nên câu nói đời thường ("bị công ty đuổi việc vô cớ", "hàng xóm lấn đất") vẫn ra điều luật viết bằng chữ khác. Mô hình là multilingual-e5-small bản ONNX 8 bit (118 MB), chạy CPU ngay trong `luat-web` bằng ONNX Runtime nạp lúc chạy; không gọi dịch vụ ngoài. `deploy/tai-mo-hinh.sh` tải mô hình, `luat nhung` tính vectơ vào `<chỉ mục>/nghia/` (144 MB; lần đầu khoảng hai giờ với 2 luồng, các lần sau chỉ tính điều mới hoặc đổi nội dung; `--chi-goc` bỏ thông tư, quyết định để kho còn khoảng 80 MB), `luat-web` đọc `LUAT_MO_HINH` (mặc định `<data>/mo-hinh`). Hạng theo nghĩa trộn với hạng theo từ bằng RRF ở mức họ văn bản; điều của văn bản hết hiệu lực hoặc nghị định, văn bản hợp nhất ban hành lâu bị lùi. Văn bản chỉ có mặt nhờ nghĩa ghi "gần nghĩa câu hỏi, không chứa đủ từ đã gõ". Không dùng khi tìm đúng từ đã gõ, tìm trong ngoặc kép, chỉ tìm tên văn bản, xem từng điều hoặc sắp theo ngày. Thiếu mô hình hoặc kho vectơ thì máy chủ chạy như trước; `LUAT_NGHIA=0` để tắt. Đo trên 87 câu hỏi mẫu (kho 20.105 văn bản): văn bản đúng nằm trong 3 kết quả đầu ở 77 câu, so với 59 câu khi chỉ tìm theo từ; riêng 32 câu nói đời thường là 24 so với 12. Thêm khoảng 0,55 GB RAM và 60 đến 70 ms mỗi lượt tìm. Từ bản 0.1.8, câu hỏi có thể nhúng ở dịch vụ embedding dùng chung của QHome (`qai-embed`, hợp đồng `contracts/ai-api.md` của repo `qhome-network`) thay cho mô hình trong tiến trình: `luat-web` gọi dịch vụ khi có cả địa chỉ (`QHOME_AI_EMBED_URL` trong `/etc/qhome/sites.env`, hoặc `LUAT_NHUNG_URL`) và token (`QHOME_AI_TOKEN`); thiếu một trong hai thì chạy như bản 0.1.7. Lúc khởi động và ở mỗi câu trả lời, `luat-web` so tên mô hình, revision, cách gộp, số chiều và số token tối đa với hằng số trong `src/nghia.rs`; lệch thì không dùng dịch vụ và ghi một dòng log. Hạn chờ mỗi lần gọi là 300 ms; lỗi 3 lần liền thì nghỉ 30 giây. Khi dịch vụ lỗi, lượt tìm đó chỉ tìm theo từ, mô hình tại chỗ (nếu có ở `LUAT_MO_HINH`) được nạp ở nền làm dự phòng và ở lại trong bộ nhớ đến khi khởi động lại; dịch vụ trả lời lại thì `luat-web` tự quay về dịch vụ. Trang kết quả có một dòng nhãn cho biết lượt tìm đó đi đường nào: "AI" (câu hỏi nhúng ở dịch vụ dùng chung hoặc ở mô hình trên máy chủ, kèm tên mô hình, số mili giây để hiểu câu hỏi và số điều so nghĩa, vd. "Sử dụng mô hình multilingual-e5-small để hiểu câu hỏi trong 65 ms. So nghĩa với 341.330 điều trong bộ dữ liệu."; từ bản 0.1.9 trang không nêu tên máy của dịch vụ, tên máy chỉ có trong log), "AI dự phòng" (dịch vụ không trả lời, mô hình tại chỗ làm thay), "Chỉ theo từ" (không nhúng được) hoặc "Theo từ" (kiểu tìm không dùng AI); văn bản và điều do so nghĩa đưa lên có nhãn "AI" cạnh tên. Log không ghi câu hỏi. `LUAT_NHUNG_XA=0` để luôn nhúng tại chỗ. Kho vectơ (`luat nhung`, `luat-web --nhung`) vẫn tính bằng mô hình tại chỗ. Đo tại máy thử với `qai-embed` cùng máy: 87 câu hỏi mẫu cho kết quả giống hệt nhúng tại chỗ, bộ nhớ riêng của `luat-web` còn khoảng 0,25 GB so với 0,64 GB, độ trễ không đổi.
- Tên chương, mục chứa điều được nạp cùng tên điều (Điều 38 "Điều kiện hưởng" nằm trong mục "Trợ cấp thất nghiệp"). Tên điều cùng tên chương, mục có đủ mọi từ của câu tìm thì điều đó được cộng điểm; từ chỉ ý hỏi ("điều kiện", "thủ tục", "mức") nằm trong tên điều cũng được cộng điểm. "Cách tính X" tìm như "X", ưu tiên điều có "mức", "tính".
- Chỉ mục nạp từng điều, tên văn bản và cả phần ngoài điều (phụ lục, phần mở đầu, nội dung dưới chương, mục, văn bản không chia điều) cắt thành đoạn khoảng 1.500 ký tự; đoạn ngoài điều xếp dưới điều khớp ngang nhau (hệ số 0,6), neo `#m<số>` trên trang văn bản. Dòng căn cứ ban hành và phần "Nơi nhận" không nạp.
- Văn bản chỉ đạo điều hành (`/dieu-hanh?q=&nam=&loai=`): bảng số hiệu, ngày, trích yếu, liên kết về trang nguồn và file PDF ở nguồn; lọc theo từ khóa (gõ có dấu thì so đúng dấu, theo cả từ), năm và loại suy từ ký hiệu số hiệu. Trang kết quả tìm có một dòng báo số văn bản điều hành có số hiệu hoặc trích yếu khớp câu tìm.
- Luật Nhật cho người Việt (`/luat-nhat`): kho và ô tìm riêng, bản dịch tham khảo cạnh nguyên văn, xem [docs/LUAT_NHAT.md](docs/LUAT_NHAT.md).
- HTML dựng ở máy chủ, nén gzip, in được. Tắt JavaScript trang vẫn tìm, lọc, đọc và mở nguồn bình thường; `src/web/app.js` chỉ thêm phần tăng cường (sáng / tối theo giờ, chép trích dẫn kèm nguồn, vạch mục lục, hiệu ứng).
- Giao diện "Sơn mài, ấn son" (`src/web/style.css`): đỏ son và vàng, sáng từ 06:00, tối từ 18:00 theo giờ máy người xem, nút trên thanh đầu trang đổi vòng Theo giờ / Sáng / Tối. Chữ Be Vietnam Pro và Source Serif 4 nhúng sẵn trong file chạy (`src/web/fonts/`, giấy phép OFL), không gọi máy chủ ngoài.
- Kính lỏng (liquid glass, theo skill `q-design:liquid-glass` của Q Kit 3.1.0) chỉ dùng cho ba lớp nổi: thanh "Tìm trong văn bản này", nút lên đầu trang và thanh tác vụ ở đáy màn điện thoại (Tìm, Bộ lọc hoặc Mục lục, Sổ ghi, Đầu trang). Chrome, Edge, Cốc Cốc bẻ cong viền kính; trình duyệt khác thấy kính mờ; giảm trong suốt, tương phản cao hoặc ô "Tắt hiệu ứng kính" trong hộp Hướng dẫn thì dùng nền đặc. Chữ luật, Phiếu nguồn, bảng không phủ kính.
- Nguồn: mỗi kết quả tìm và mỗi dòng danh mục có dòng nguồn; trang văn bản có Phiếu nguồn (tên nguồn theo `nguon.ten`, số Công báo nếu có, file gốc kèm SHA-256, ngày tải). Ấn "Đã đối chiếu nguồn" chỉ hiện khi nội dung trích thẳng từ file gốc có SHA-256 và không có `ghi_chu`. Văn bản có `ghi_chu` chứa "OCR" hiện cảnh báo nổi bật ở đầu trang.
- Logo QLaw theo nét logo QHome: chữ Q là kính lúp vàng nét mảnh (cán kính là đuôi Q) soi cán cân bạc bên trong, trên ô đỏ son sẫm. Logo động `src/web/logo.svg` (ấn nện, cán cân lắc rồi tự cân bằng) phát ở `/static/logo.svg`, dùng cho thẻ chia sẻ; nhúng bằng thẻ ảnh là chạy, tự đứng yên khi máy bật "giảm chuyển động". Mọi file logo, favicon, icon PWA sinh bằng script: `python3 tools/icon/logo_qlaw.py` (SVG, thông số ở đầu file) rồi `node tools/icon/chup_icon.js` (PNG, `favicon.ico`, ảnh so sánh `docs/anh/icon-qlaw-xem-truoc.png`; cần Playwright).
- Máy tìm kiếm: mỗi trang có `meta description`, thẻ Open Graph và `canonical`; trang kết quả tìm, danh mục có lọc và trang 404 mang `noindex, follow`. Đặt `LUAT_SITE_URL` (vd. `https://<tên miền>/luat`) để có URL tuyệt đối và `/luat/sitemap.xml` (mọi văn bản, một file). Máy tìm kiếm chỉ đọc `robots.txt` ở gốc tên miền, nên khi chạy dưới `/luat` cần thêm vào `robots.txt` của trang nhà hai dòng `Disallow: /luat/tim` và `Sitemap: <LUAT_SITE_URL>/sitemap.xml` (`/luat/robots.txt` in sẵn nội dung này).
- Bảo mật: mọi phản hồi có `Content-Security-Policy` (chỉ tải tài nguyên cùng nguồn; script đầu trang được phép theo mã băm), `X-Content-Type-Options: nosniff`, `Referrer-Policy`, `X-Frame-Options: SAMEORIGIN`. Lỗi máy chủ hiện trang lỗi chung, chi tiết ghi ra log.
- Triển khai: `deploy/luat-web.service` (systemd, giới hạn 1.536 MB). File chạy build sẵn: xem mục "Phát hành và cài trên máy nhà". Bản gốc trên Cloudflare R2: `deploy/r2-dong-bo.sh`, rồi đặt `LUAT_GOC_BASE`.

## Phát hành và cài trên máy nhà

File chạy (`luat`, `luat-web`) do GitHub Actions build, máy nhà chỉ tải về nên không cần cài Rust.

1. Gắn tag phát hành trên `main`: `git tag v0.3.0 && git push origin v0.3.0`, tạo tag trong trang Releases của GitHub, hoặc mở Actions, chọn workflow `release`, bấm "Run workflow" trên nhánh `main` và gõ tên tag (workflow tự tạo tag). Workflow `release` build bản release cho Linux x86_64 và đưa `luat-x86_64-linux.tar.gz` kèm file `.sha256` lên GitHub Releases, rồi chạy `deploy/phat-hanh-du-lieu.sh` để bản phát hành có thêm `luat-du-lieu-goi.tar.gz` (gói Thông tư, Quyết định) và `luat-kho-vecto.tar` (kho vectơ tìm theo nghĩa). Với bản ghi ở dòng `ban` của `deploy/goi-nen.txt`, hai file này được ghim bằng SHA-256 và nằm ở kho Cloudflare R2 dùng chung (bucket `qplat-releases`, thư mục ở dòng `r2`): job `du-lieu-r2` lấy về bằng bốn secret `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_BUCKET` của Environment `release` (chỉ mở cho tag `v*`), nên bản đó phải phát hành bằng cách đẩy tag, không bấm "Run workflow". Với các tag khác, hai file chép từ bản phát hành `du-lieu` hoặc bản phát hành trước.
2. Trên máy nhà: `sudo deploy/cai-ban-phat-hanh.sh` (bản mới nhất) hoặc `sudo deploy/cai-ban-phat-hanh.sh v0.3.0`. Script so SHA-256, giải nén vào `/opt/qlaw/releases/<tag>/`, trỏ `/opt/qlaw/current` sang bản mới rồi khởi động lại `luat-web`. Máy mới: tải `deploy/cai-lan-dau.sh` của đúng tag về (`https://raw.githubusercontent.com/mquan1192/luat-Vietnam/<tag>/deploy/cai-lan-dau.sh`), chạy `sudo bash cai-lan-dau.sh` (tạo user, thư mục, clone repo dữ liệu, cài unit), rồi `sudo /var/lib/qlaw/repo/deploy/cai-ban-phat-hanh.sh <tag>`: script tải cả gói Thông tư, Quyết định và, khi máy chưa có kho vectơ, `luat-kho-vecto.tar` của bản đó (tắt bằng `LUAT_KHONG_TAI_KHO=1`). Bản phát hành không kèm hai file này thì script thử địa chỉ công khai ở dòng `url` của `deploy/goi-nen.txt` hoặc ở `LUAT_DU_LIEU_BASE`, nếu có. File tải về nằm tạm trong `$TMPDIR` (khoảng 550 MB); máy có `/tmp` nằm trong RAM thì đặt `TMPDIR=/var/tmp`.
3. Quay về bản trước: `sudo deploy/cai-ban-phat-hanh.sh --ve v0.2.0`.

- Câu gõ không dấu được thêm dấu trước khi tìm, theo thống kê cặp âm tiết của chính kho (`<LUAT_INDEX>/them-dau.tsv`, 15 MB, tự dựng ở nền khoảng 2 phút khi chưa có). Trang ghi "Đã thêm dấu: ...". Đo trên 111 câu mẫu bỏ dấu: điều đúng nằm trong 3 điều đầu ở 55 câu, trước đó 6 câu.
- Khối "AI chọn" đầu trang kết quả: mô hình AI đọc các điều rồi chọn 3 điều hợp câu hỏi nhất. Trang hiện kết quả nhanh trước, trình duyệt gọi `/tim/ai` để điền khối này; danh sách bên dưới giữ nguyên thứ tự. Có hai mức:
  - Đọc kỹ: Vietnamese_Reranker (AITeamVN, Apache-2.0, ONNX 8 bit, 571 MB, khoảng 1,1 GB RAM) đọc 20 điều đầu trang cùng các điều trong 40 điều gần nghĩa nhất của kho, trung bình khoảng 30 điều, 2 đến 4 giây với 4 luồng. Mô hình này chạy ở máy AI: `luat-web --dich-vu-xep-lai 127.0.0.1:8102`, cài bằng `deploy/cai-doc-ky.sh` (đơn vị `deploy/luat-doc-ky.service`). Trang gọi dịch vụ khi có `QHOME_AI_RERANK_URL` (hoặc `LUAT_DOC_KY_URL`) và `QHOME_AI_TOKEN`; `LUAT_DOC_KY_XA=0` để không gọi. Máy đủ RAM thì đặt mô hình ở `<LUAT_MO_HINH>/doc-ky/` để trang tự chạy tại chỗ.
  - Đọc nhanh: mmarco-mMiniLMv2-L12 (119 MB, `<LUAT_MO_HINH>/xep-lai/`) đọc 20 điều đầu trang, khoảng 1 giây. Dùng khi không có mô hình lớn, khi dịch vụ đọc kỹ lỗi (lỗi 3 lần liền thì nghỉ 30 giây) hoặc khi còn hơn 8 câu đứng chờ; khối ghi rõ và kết quả đó chỉ nhớ 30 giây.
  - Đo trên 115 câu có đáp án: điều đúng trong 3 điều được chọn ở 73 câu khi đọc nhanh, 87 câu khi đọc kỹ. Nhãn "Khớp cao" (điểm từ 0,95): 61 trên 72 câu đúng; "AI chưa chắc" (dưới 0,2): 3 trên 12 câu đúng, câu tìm được ghi vào nhật ký loại `kem`.
  - Các câu được làm lần lượt trong một hàng chờ riêng nên không làm chậm trang tìm và trang văn bản: khung chờ ghi còn bao nhiêu câu phía trước, tải lại trang vẫn giữ chỗ, nhiều người hỏi cùng câu và bộ lọc thì chỉ tính một lần (nhớ 2.000 câu gần nhất tới khi máy chủ chạy lại). Hàng tối đa 30 câu; đầy thì trình duyệt tự thử lại. `LUAT_AI_CHON_LUONG` là số luồng CPU cho mô hình chạy tại chỗ (mặc định 2, `0` để tắt cả khối). Không có mô hình nào thì trang không có khối này.
- Câu hỏi tiếng Anh, tiếng Nhật: máy tìm nhận ra thứ tiếng (`src/web/ngon_ngu.rs`), bỏ phần khớp từ và so thẳng theo nghĩa, "AI chọn" đọc thêm 60 điều gần nghĩa. Đo trên 30 câu mỗi thứ tiếng: điều đúng trong 3 điều được chọn ở 18 câu tiếng Anh, 17 câu tiếng Nhật. Kết quả vẫn là nguyên văn tiếng Việt.
- Nhiều người dùng cùng lúc: trang tìm chạy tối đa 2 × `LUAT_THREADS` lượt, trang văn bản tối đa 2 lượt; lượt sau đứng chờ (tối đa 50 và 100 lượt, 15 giây), quá mức thì trang báo đang đông (mã 503, `Retry-After`). Khi nhận Ctrl+C hoặc SIGTERM (`systemctl restart`), máy chủ trả lời nốt các lượt đang chạy, tối đa khoảng 20 giây, rồi mới dừng; trang đang chờ AI tự nối lại khi máy chủ chạy lại.
- Bố trí theo hợp đồng trang của QHome (repo `qhome-network`, `contracts/site.md`): file chạy ở `/opt/qlaw/releases/<tag>/` và `/opt/qlaw/current` (chỉ đọc lúc chạy); dữ liệu ở `/var/lib/qlaw/` gồm `repo/` (repo dữ liệu và `goi/`), `index/` (chỉ mục, kho vectơ, nhật ký câu tìm) và `mo-hinh/`. Dịch vụ chạy bằng user `luat` và chỉ ghi được vào `/var/lib/qlaw/index`. `deploy/cai-lan-dau.sh` tạo user, thư mục, clone repo dữ liệu và cài unit trên máy mới. Các script đọc `LUAT_HOME` (mặc định `/opt/qlaw`) và `LUAT_VAR` (mặc định `/var/lib/qlaw`); máy cài kiểu cũ đặt cả hai là `/opt/luat`.
- `deploy/luat-web.service` chỉ nghe `127.0.0.1:8092` (`LUAT_LISTEN`), sau Caddy cùng máy, và chạy ở gốc `/` của subdomain riêng (`LUAT_BASE` trống). Kiểm sống: `http://127.0.0.1:8092/healthz`, trả 200 khi chỉ mục đã dựng xong; trước đó cổng chưa mở. Địa chỉ công khai lấy từ `LUAT_SITE_URL`, không đặt thì lấy `QHOME_URL_QLAW` trong `/etc/qhome/sites.env` (drop-in `qhome.conf` của `qhome-network` nạp file này và đặt `MemoryMax`, `CPUWeight`). Chạy dưới tiền tố thì đặt `LUAT_BASE=/luat` và `LUAT_SITE_URL` có cả tiền tố.
- Logo: `/static/logo.svg` (`image/svg+xml`, cache 1 ngày, URL cố định không kèm mã phiên bản) để trang nhà nhúng bằng thẻ ảnh.
- Chỉ mục ở `/var/lib/qlaw/index` (`LUAT_INDEX`, nằm trong `ReadWritePaths`). Khi dữ liệu đổi, `luat-web` chỉ dọn nội dung bên trong thư mục này rồi dựng lại, không xóa chính thư mục, nên chạy được với `ProtectSystem=strict`.
- Trả lời soạn sẵn: `data/tra-loi/<mã>.md`, mỗi file một thẻ (công thức, bảng tổng hợp) hiện trên cùng trang kết quả khi câu tìm khớp dòng `khop`. Mỗi thẻ ghi điều luật làm căn cứ kèm băm nội dung điều; điều đổi, văn bản hết hiệu lực hoặc có văn bản mới sửa đổi thì thẻ tự ẩn. `luat tra-loi` liệt kê thẻ cần soát (mã thoát 2 khi có); đọc lại căn cứ xong thì `luat tra-loi --ghi` để ghi băm mới. Thẻ `trang_thai: ban-nhap` không hiện, trừ khi đặt `LUAT_TRA_LOI_NHAP=1` để duyệt; xem mọi thẻ ở `/tra-loi`.
- Mức phạt giao thông: `/giao-thong/muc-phat` và thẻ trên trang kết quả đọc `data/giao-thong/muc-phat.json`, do `luat muc-phat` tách từ Nghị định 168/2024/NĐ-CP đã gộp Nghị định 238/2026/NĐ-CP. Khoản hoặc câu sửa đổi nào không đọc được thì lệnh báo lỗi và không ghi. Nghị định trong kho đổi chữ, hết hiệu lực hoặc có văn bản sửa đổi chưa gộp thì trang cảnh báo và thẻ tự ẩn; khi có nghị định sửa đổi mới, thêm mã văn bản vào `SUA` trong `src/muc_phat.rs`. Nhóm lỗi và cách gọi đời thường nằm ở `src/web/loi-giao-thong.txt`.
- Biển báo và vạch kẻ đường: `/giao-thong/bien-bao` và thẻ trên trang kết quả đọc `data/giao-thong/bien-bao.json` cùng hình ở `data/giao-thong/hinh/`, do `tools/bien_bao.py` tách từ bản Word của QCVN 41:2024/BGTVT đăng Công báo (chạy `python3 -I tools/bien_bao.py <thư mục chứa 5 file .doc>`, cần LibreOffice, pdftoppm, Pillow). Hình không ghép được với mã thì lệnh báo lỗi và không ghi. Quy chuẩn hết hiệu lực trong kho thì trang cảnh báo và thẻ tự ẩn. Cách gọi đời thường nằm ở `src/web/goi-bien-bao.txt`.
- Bảng trong văn bản (`src/web/bang.rs`): hàng tiêu đề, cột số, ô gộp dựng lại theo số ô của từng dòng. Văn bản có từ 20 dòng bảng thì có ô "Tra trong bảng", dẫn tới `/van-ban/<mã>/bang?q=` liệt kê từng dòng khớp kèm các dòng cấp trên. Khi dựng dữ liệu, ký hiệu chèn bằng phông Symbol (≤, ≥, ±, °) và phân số trong công thức Word được giữ lại; văn bản đã dựng trước thay đổi này chỉ có ký hiệu sau khi dựng lại từ bản gốc.
- Tra bảng: `/tra-bang` gom các bảng hay tra. `/tra-bang/luong-toi-thieu` (`src/web/luong_vung.rs`) đọc bảng mức và Phụ lục địa bàn của mọi nghị định lương tối thiểu còn dùng trong kho, nghị định mới vào kho là tự có. Các nhóm còn lại (thuế, hóa chất, phòng cháy) khai ở `NHOM` trong `src/web/tra_bang.rs`: ghi mã văn bản gốc, văn bản sửa đổi lấy theo quan hệ. Khi văn bản gốc bị thay thế, trang báo hết hiệu lực và cần đổi mã ở `NHOM`.
- Bảng trong bản scan (`src/web/anh_bang.rs`): chữ OCR của bảng hay sai số nên không dựng thành bảng; chỗ bảng vỡ thu gọn lại và cuối trang có ảnh các trang gốc có bảng (`data/anh-bang/`, danh sách ở `data/anh-bang.json`). Có văn bản scan mới thì chạy `python3 -I tools/anh_bang.py --tam <thư mục tạm> <mã>` rồi xem lại chiều ảnh.
- Văn bản mới 3 tháng ở trang tổng quan (`src/web/moi.rs`): tám nhóm, xếp theo trích yếu, không gợi ra nhóm nào thì theo bộ ban hành; `/danh-muc?gan=3t&nhom=<khóa>` là danh sách đầy đủ. Dấu "Mới thêm" so với danh sách mã lưu trong `localStorage` (`luat-da-xem`) của trình duyệt, máy chủ không ghi gì.
- "Thay đổi gì?" (`/thay-doi`, `/thay-doi/<mã>`; `src/sua_doi.rs`, `src/thay_doi.rs`, `src/web/doi.rs`): đọc câu lệnh trong luật sửa đổi, áp lần lượt các lần sửa lên bản gốc rồi đặt chữ cũ cạnh chữ mới. Kho lần sửa đọc ở luồng nền lúc mở máy chủ (khoảng 8 giây), không ghi file nào. Web chỉ hiện luật, bộ luật, pháp lệnh. Soát bằng `luat thay-doi --loi` (lệnh chưa ghép được) và `luat thay-doi --doi-chieu` (so bản tự gộp với văn bản hợp nhất của Văn phòng Quốc hội). Luật mới thay cả luật cũ (`src/thay_the.rs`): ghép từng điều theo tên và độ giống nội dung, mỗi điều nhiều nhất một cặp; cặp luật mà bản trong kho thiếu nhiều điều thì không hiện. Soát bằng `luat thay-doi --thay-the [số hiệu luật mới]`.
- Sơ đồ quan hệ: câu tìm gọi đúng tên một văn bản có từ hai quan hệ trở lên thì trang kết quả có sơ đồ văn bản có trước, văn bản đó, văn bản ra sau; trang văn bản có cùng sơ đồ, thu gọn. Vẽ ngay phía máy chủ bằng HTML và CSS, không cần JavaScript.
- Câu tìm không có kết quả (hoặc phải bỏ bớt một từ mới có kết quả) ghi vào `<LUAT_INDEX>/nhat-ky/tim-khong-ra.tsv`, ba cột: ngày, loại, câu tìm. Loại là `khong` (không có kết quả), `noi` (phải bỏ bớt từ), `kem` (AI chọn cho điểm thấp mọi điều đầu) hoặc `sai` (người dùng bấm "Kết quả này sai?"). Không ghi địa chỉ IP, giờ hay trình duyệt; câu có thư điện tử hoặc dãy 9 chữ số trở lên thì bỏ qua. File quá 1 MB thì đổi tên thành `.tsv.cu` (đè bản cũ) và ghi file mới; thư mục này được giữ khi dựng lại chỉ mục. Xem câu hay gặp: `cut -f3 /opt/luat/index/nhat-ky/tim-khong-ra.tsv | sort | uniq -c | sort -rn | head -30`. Tắt bằng `LUAT_NHAT_KY=0`.
- Nếu bản phát hành đã được tạo tay trên trang Releases trước khi workflow chạy, workflow chỉ đưa file lên (`gh release upload --clobber`).

- Dữ liệu (`data/`, `kb/`) vẫn lấy bằng `git pull` trong `/var/lib/qlaw/repo`; script cài tự kéo `main` (tắt bằng `LUAT_KHONG_KEO_DU_LIEU=1`).
- Gói Thông tư, Quyết định (`goi/`, ~2 GB giải nén) không nằm trong git: máy thu thập chạy `deploy/dong-goi-du-lieu.sh <tag>` để đưa `luat-du-lieu-goi.tar.gz` lên bản phát hành; script cài tải gói của bản đó (nếu có) vào `/var/lib/qlaw/repo/goi` (tắt bằng `LUAT_KHONG_TAI_GOI=1`). Web tự gộp danh mục gói; chỉ mục tìm kiếm cho ~20.000 văn bản (điều, cùng phụ lục và nội dung ngoài điều) cần ~1,3 GB đĩa, dựng lần đầu khoảng 2 đến 3 phút, RAM đỉnh khoảng 550 MB; bật tìm theo nghĩa thêm khoảng 0,55 GB (`MemoryMax=1536M`).
- Bật tìm theo nghĩa trên máy nhà: `sudo deploy/tai-mo-hinh.sh` (tải mô hình và ONNX Runtime và mô hình xếp lại vào `/var/lib/qlaw/mo-hinh`, khoảng 275 MB, có so SHA-256), rồi `sudo deploy/luat-keo-du-lieu.sh` (thấy thư mục mô hình thì chạy `luat-web --nhung`, tương đương `luat nhung`, rồi khởi động lại `luat-web`). Log của `luat-web` ghi "Tìm theo nghĩa: bật, … điều" khi đã nạp. Để nhúng câu hỏi qua `qai-embed` trên LXC `ai`: đặt `QHOME_AI_TOKEN=<token của qlaw>` trong `/etc/qhome/qlaw.env` (quyền 600, không commit) rồi khởi động lại; log ghi thêm "câu hỏi nhúng qua qai-embed (…)". Vẫn nên giữ thư mục mô hình để có dự phòng. `libonnxruntime.so` lấy từ gói wheel onnxruntime 1.29.0 trên PyPI, cần glibc từ 2.28.
- Yêu cầu máy nhà: Linux x86_64, glibc từ 2.35 (Ubuntu 22.04, Debian 12 trở lên), có `git`, `curl`, `tar`. Máy khác thì build tại chỗ bằng `cargo build --release`.
- Tiết kiệm phút Actions: `release` chỉ chạy theo tag, `ci` chỉ chạy khi có pull request, `cap-nhat` mỗi ngày một lần. Repo public nên Actions hiện không tính phút; nếu sau này chuyển private và hết phút free thì build ở máy nhà như cũ, `deploy/luat-cap-nhat.sh` tự dùng `cargo` khi không thấy `/opt/qlaw/current/luat`.

## Tra cứu KB

Trong Claude Code: `/kb-search <câu hỏi>`. Bằng dòng lệnh:

```bash
python -E -s -B .qkb/engine/scripts/qkb.py build      # lần đầu
python -E -s -B .qkb/engine/scripts/qkb.py update     # sau mỗi lần luat build
python -E -s -B .qkb/engine/scripts/qkb.py search "chuyển tiếp hợp đồng" --top 5
```

Chỉ mục ở `.qkb/cache/`, không commit.

## Lưu ý pháp lý

Nội dung trong `kb/` và `data/` trích tự động từ file của nguồn, có thể sai ở chỗ trình bày (bảng, chú thích). Khi cần căn cứ pháp lý, đối chiếu bản gốc trong `raw/` hoặc theo URL nguồn ghi ở mỗi trang.

## Kiểm tra trước khi merge

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
./target/release/luat build && git diff --exit-code kb data docs/KIEM_TRA.md   # KB khớp với dữ liệu
./target/release/luat kiem-tra   # không còn văn bản bị cắt, thiếu điều
```
