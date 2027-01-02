# Thu thập và dựng kho

Cách lấy văn bản từ nguồn nhà nước, trích chữ, tách điều và kiểm độ đầy đủ. Danh sách nguồn đã thử nằm ở [NGUON.md](NGUON.md).

## Phạm vi hiện tại

| Hạng mục | Trạng thái |
|---|---|
| Nguồn Công báo (congbao.chinhphu.vn) | Đang dùng. Số văn bản theo từng loại xem [TONG-HOP.md](../kb/luat/van-ban/TONG-HOP.md). Loại khác bật bằng `--loai`. Bản gốc trên R2 chỉ giữ luật, bộ luật, hiến pháp, pháp lệnh, văn bản hợp nhất (gói free); văn bản dưới luật dẫn về link nguồn, có sha256 để đối chiếu. |
| Nguồn CSDL quốc gia về pháp luật (vbpl.vn) | Trang chặn truy cập tự động nên kho không đọc trực tiếp. Tình trạng hiệu lực và văn bản còn thiếu lấy từ bản sao công khai, xem [NGUON.md](NGUON.md#bản-sao-vbplvn). |
| Nguồn Bộ pháp điển (phapdien.moj.gov.vn) | Chưa dùng được: máy chủ ngắt kết nối từ môi trường thu thập. |
| Văn bản chỉ đạo điều hành (vanban.chinhphu.vn, `classid=2`) | Đang dùng từ năm 2025: công điện, thông báo, quyết định cá biệt, công văn của Chính phủ, Thủ tướng Chính phủ, Văn phòng Chính phủ. Không phải văn bản quy phạm nên không vào KB và chỉ mục toàn văn; `data/dieu-hanh/<năm>.json` chỉ giữ số hiệu, ngày, trích yếu và liên kết nguồn, không tải file. |
| Bộ KB | `kb/luat/van-ban/`, một trang cho mỗi văn bản, tách Phần / Chương / Mục / Điều. Thông tư, Thông tư liên tịch, Quyết định nằm trong gói `goi/` (xem dưới). |
| Trường suy ra | `linh_vuc` (12 nhóm gom từ chủ đề Bộ pháp điển, theo từ khóa trích yếu), `quan_he` / `bi_tac_dong` (sửa đổi, hướng dẫn, làm hết hiệu lực, bãi bỏ một phần; nhận từ trích yếu, tên điều và câu lệnh sửa đổi, bãi bỏ trong điều (`src/dich_sua.rs`), điều "Hiệu lực thi hành" và điều khoản thi hành ở cuối văn bản), `tinh_trang` (còn / chưa có / hết hiệu lực theo dữ liệu trong kho, tính tới mốc tổng hợp; văn bản ghi rõ thời hạn áp dụng thì hết hiệu lực khi qua ngày đó; văn bản cấp dưới không làm văn bản cấp trên hết hiệu lực). Đều là phân loại tự động, phải đối chiếu văn bản gốc. |

## Bản gốc và thứ tự trích chữ

File gốc không đưa lên git vì có file tới hàng trăm MB (bản .doc chứa ảnh scan) và tổng dung lượng lên tới hàng GB. Bản gốc lưu trên máy thu thập (máy nhà), git giữ `meta.json` có sha256 để đối chiếu, cùng phần đã trích trong `data/` và `kb/`. Clone mới chạy `luat build` vẫn ra cùng KB vì dùng lại `data/van-ban/*.json`.

Thứ tự lấy toàn văn: `.docx` gốc → `.doc` chuyển sang `.docx` bằng LibreOffice → PDF trích bằng `pdftotext`. PDF chỉ tải khi nguồn không có bản Word (hoặc chạy với `--pdf`). Bản PDF scan ảnh không có lớp chữ thì trang KB ghi chú "chưa có toàn văn". File Word chỉ có trang bìa hoặc lệnh công bố thì lấy chữ từ PDF. Trang PDF có lớp chữ hỏng (máy scan nhận dạng bằng tiếng Anh nên mất dấu, hoặc phông không có bảng mã) cũng được `luat ocr` đọc lại.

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
./target/release/luat vbpl                   # tình trạng hiệu lực và văn bản thiếu, từ bản sao công khai của vbpl.vn
./target/release/luat ocr                    # nhận dạng chữ cho PDF scan, trang scan lẫn trong PDF, ảnh scan (cần tesseract-ocr, tesseract-ocr-vie)
./target/release/luat nhung --mo-hinh mo-hinh   # kho vectơ cho tìm theo nghĩa (cần mô hình, xem mục Web tra cứu)
```

Máy mới clone không có file gốc, nên văn bản còn ghi chú "chưa nhận dạng chữ" hoặc "chưa chuyển đổi" phải tải lại file trước khi xử lý:

```bash
./target/release/luat tai-goc                # tải lại đúng các file đang chờ OCR / chờ chuyển, đối chiếu sha256
./target/release/luat tai-goc --ma congbao-30258   # tải mọi file của vài mã (cách nhau dấu phẩy) để dựng lại từ bản gốc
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

OCR ghi độ tin cậy vào ghi chú của văn bản. Trang có độ tin cậy dưới 80% được nhận dạng lại ở 400 dpi, dưới 60% thì dò thêm hướng trang. Danh sách nguồn đã thử nằm ở [docs/NGUON.md](NGUON.md).

Có hai cách chạy hằng ngày, chọn một:

- GitHub Actions (workflow `cap-nhat`, đặt lịch 21:47 giờ Việt Nam, GitHub có thể trễ 4 đến 7 giờ; hoặc bấm "Run workflow" rồi chọn đợt): chạy script trên máy của GitHub, đẩy lên nhánh `du-lieu/cap-nhat-<ngày>` và mở một PR dữ liệu; PR còn mở thì các ngày sau cộng dồn vào PR đó. Gói Thông tư, Quyết định đưa lên bản phát hành `du-lieu`. Lần chạy đầu lấy gói nền `luat-du-lieu-goi.tar.gz` ở bản phát hành chính thức mới nhất, nên bản đó phải có gói của đúng bản đang dùng; gói nền ít văn bản hơn `GOI_TOI_THIEU` trong workflow thì workflow dừng. Máy nhà chỉ cần `deploy/luat-keo-du-lieu.timer` (05:30) để kéo `main` và gói về rồi khởi động lại `luat-web`. Để workflow tự mở PR, bật "Allow GitHub Actions to create and approve pull requests" trong Settings, Actions, General; chưa bật thì nhánh vẫn được đẩy, các ngày sau cộng dồn vào nhánh đó, và mở PR bằng tay. Muốn PR dữ liệu tự gộp thì đặt biến `LUAT_TU_GOP` = `1` (Settings, Secrets and variables, Actions, Variables): workflow chỉ gộp khi thu thập không lỗi, test đạt trên dữ liệu mới, thay đổi chỉ nằm ở phần dữ liệu và số văn bản không giảm. CI không tự chạy trên PR do Actions mở, nên workflow tự chạy `luat build` và `luat kiem-tra` trước khi đẩy, và `cargo test` trước khi gộp. Test hỏng thì PR để mở và lượt chạy báo đỏ. Ca `can_cu_cong_cu_tinh_con_dung` không chạy ở bước này: luật làm căn cứ cho công cụ tính đổi thì trang tự cảnh báo, dữ liệu mới vẫn phải lên. Bấm "Run workflow" trên nhánh khác `main` là chạy thử mã của nhánh đó: đủ các bước thu và dựng, nhưng không lưu, không mở PR.
Công báo đổi máy chủ file nên địa chỉ cũ trong `meta.json` không tải được. `tai-goc` đọc lại trang của văn bản để lấy địa chỉ mới rồi mới tải.

Tải file gốc về mà chưa chạy `chuyen-doc` và `ocr` thì `luat build` ghi đè bản trích đang có bằng bản thiếu chữ. File gốc không dùng tới thì xóa khỏi `raw/` (giữ `meta.json`) trước khi dựng.

- Máy nhà (`deploy/luat-cap-nhat.timer`): thu thập và OCR tại chỗ, cần tesseract, LibreOffice và quyền push.

File của nguồn này là PDF, .doc hoặc .rtf; bản .doc / .rtf chuyển bằng `luat chuyen-doc`, bản PDF scan nhận dạng bằng OCR và trang KB ghi rõ "có thể sai chữ, số, đối chiếu bản PDF gốc". Khi một số hiệu có ở nhiều nguồn, kho giữ một bản theo thứ tự Công báo, vanban.chinhphu.vn, rồi các nguồn còn lại. Số hiệu của nguồn được bỏ phần gõ thừa ("Luật số: 118/2025/QH15" thành "118/2025/QH15"). Bản sao vbpl.vn cùng loại, cùng ngày, số hiệu chỉ khác dấu câu và trích yếu gần giống một văn bản đã có thì được coi là trùng và bỏ.

Luật và nghị quyết của Quốc hội có thể trùng số (34/2026/QH16, 57/2026/QH16 là cả hai, có khi thông qua cùng ngày), nên kho giữ riêng từng bản. Chỗ nguồn gõ nhầm số hiệu hoặc gắn nhầm file thì ghi vào `data/dinh-chinh.tsv` kèm lý do (sửa được số hiệu, loại văn bản, trích yếu, ngày ban hành, người ký, tình trạng và văn bản gốc của bản hợp nhất). File duy nhất của nguồn lại chứa chữ của văn bản khác thì ghi `nham-noi-dung`: kho giữ số hiệu, trích yếu, bỏ phần chữ sai; `raw/` vẫn giữ đúng những gì nguồn ghi.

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
- Điều in lẫn trong điều trước, hoặc nguồn quên in chữ "Điều N." thì `structure::va_khoang` tách lại khi số điều bị nhảy và chỗ tách khớp với điều liền sau. Nguồn tự đánh số nhảy thì để nguyên, `docs/KIEM_TRA.md` vẫn cảnh báo.
- Văn bản cũ gõ phông TCVN3 (.VnTime) được chuyển sang Unicode khi dựng (`src/tcvn3.rs`). File .rtf của nguồn thiếu ngoặc đóng được sửa trên bản sao trước khi LibreOffice chuyển.
- Bản chuyển phông trước 22/12/2026 làm hỏng dấu ở đoạn có chữ hoa Unicode ("không" thành "khụng"). Lỗi đã sửa trong `src/tcvn3.rs`; văn bản đã dựng mà không còn file gốc thì `cargo run --release -p cong-cu -- sua-dau` khôi phục dấu theo tần suất từ trong kho (`--do` để đo, `--ghi` để ghi) và ghi chú ở văn bản. Đoạn không đủ chứng cứ là hỏng thì để nguyên, nên vài bảng danh mục thiết bị vẫn còn chữ như "Dựng cho" (đúng là "Dùng cho"). Sau khi chạy phải chạy lại `luat muc-phat`, `luat ban-dich`, `luat tra-loi`.
- Văn bản nhận dạng bằng OCR hay mất dấu ("người su dụng dat"). `src/sua_ocr.rs` thay theo bảng `src/sua-ocr.txt`, mỗi dòng gồm từ sai, từ đúng, từ đứng trước, từ đứng sau: chỉ sửa khi từ đứng ngay cạnh có trong bảng. Văn bản được sửa có thêm ghi chú nhắc đối chiếu bản gốc. Chữ của điều luật đổi thì vectơ của điều đó phải tính lại bằng `luat nhung`.
- Mỗi lần `luat build` sinh `docs/KIEM_TRA.md` và `data/kiem-tra.json`: văn bản thiếu phần, còn dòng "Xem tiếp", luật không tách được điều là **lỗi**; điều nhảy cóc, không bắt đầu từ Điều 1, thiếu câu "... thông qua", nguồn chỉ có trang bìa là **cảnh báo** để rà tay (phần lớn đến từ bản PDF scan đọc bằng OCR).
- `luat kiem-tra` thoát mã 1 khi còn lỗi; CI chạy lệnh này.

## "Tổng hợp đến ngày" được tính thế nào

Mỗi loại văn bản ghi `checked_at` vào `data/manifest.json` khi lần chạy đi tới phần dữ liệu đã có (hoặc hết danh sách) mà không có lỗi. Mốc "tổng hợp đến ngày" của cả kho là `checked_at` sớm nhất trong các loại đã thu. Lần chạy dừng sớm vì `--limit`, `--max-pages` hay lỗi chỉ cập nhật "lần chạy gần nhất", không đẩy mốc này lên. Với vanban.chinhphu.vn, lần chạy từ một năm gần đây (cập nhật hằng ngày, `--tu-nam <năm> --tat-ca --moi-nhat`) chỉ dời mốc của những mục từng thu đủ mà nó phủ được: không lỗi, và danh sách 500 văn bản mới nhất có gặp văn bản đã có trong kho. Kho không theo dõi lệnh công bố luật của Chủ tịch nước (`.../L-CTN`).
