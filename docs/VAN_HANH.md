# Phát hành và vận hành

Bản build sẵn, cách cài, quay về bản cũ, bố trí thư mục trên máy chủ.

File chạy (`luat`, `luat-web`) do GitHub Actions build, máy nhà chỉ tải về nên không cần cài Rust.

1. Gắn tag phát hành trên `main`: `git tag v0.3.0 && git push origin v0.3.0`, tạo tag trong trang Releases của GitHub, hoặc mở Actions, chọn workflow `release`, bấm "Run workflow" trên nhánh `main` và gõ tên tag (workflow tự tạo tag). Workflow `release` build bản release cho Linux x86_64 và đưa `luat-x86_64-linux.tar.gz` kèm file `.sha256` lên GitHub Releases, rồi chạy `deploy/phat-hanh-du-lieu.sh` để bản phát hành có thêm `luat-du-lieu-goi.tar.gz` (gói Thông tư, Quyết định), `luat-kho-vecto.tar` (kho vectơ tìm theo nghĩa) và `luat-doc-ky.tar` (mô hình đọc kỹ cho máy AI). Với bản ghi ở dòng `ban` của `deploy/goi-nen.txt`, các file này được ghim bằng SHA-256. Cách gọn nhất là tạo bản phát hành kèm sẵn chúng: `gh release create <tag> --target <commit> --title <tag> --generate-notes <file>...` (mỗi file kèm `.sha256`), workflow thấy đúng mã thì giữ nguyên. Chưa kèm thì chúng phải nằm ở kho Cloudflare R2 dùng chung (bucket `qplat-releases`, thư mục ở dòng `r2`): job `du-lieu-r2` lấy về bằng bốn secret `R2_ACCOUNT_ID`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_BUCKET` của Environment `release` (chỉ mở cho tag `v*`), nên bản đó phải phát hành bằng cách đẩy tag, không bấm "Run workflow". Với các tag khác, file chép từ bản phát hành `du-lieu` hoặc bản phát hành trước. Khi gói ghim mới hơn gói ở bản `du-lieu`, script chép luôn gói sang đó, để lượt kéo dữ liệu hằng ngày và workflow `cap-nhat` không quay về gói cũ.
2. Trên máy nhà: `sudo deploy/cai-ban-phat-hanh.sh` (bản mới nhất) hoặc `sudo deploy/cai-ban-phat-hanh.sh v0.3.0`. Script so SHA-256, giải nén vào `/opt/qlaw/releases/<tag>/`, trỏ `/opt/qlaw/current` sang bản mới rồi khởi động lại `luat-web`. Máy mới: tải `deploy/cai-lan-dau.sh` của đúng tag về (`https://raw.githubusercontent.com/mquan1192/luat-Vietnam/<tag>/deploy/cai-lan-dau.sh`), chạy `sudo bash cai-lan-dau.sh` (tạo user, thư mục, clone repo dữ liệu, cài unit), rồi `sudo /var/lib/qlaw/repo/deploy/cai-ban-phat-hanh.sh <tag>`: script tải cả gói Thông tư, Quyết định và, khi máy chưa có kho vectơ, `luat-kho-vecto.tar` của bản đó (tắt bằng `LUAT_KHONG_TAI_KHO=1`). Máy đã có kho vectơ thì script giữ nguyên; bản mới đổi nhiều điều thì chuyển `/var/lib/qlaw/index/nghia` sang chỗ khác trước khi chạy, để script tải kho mới thay vì phải tính lại. Bản phát hành không kèm hai file này thì script thử địa chỉ công khai ở dòng `url` của `deploy/goi-nen.txt` hoặc ở `LUAT_DU_LIEU_BASE`, nếu có. File tải về nằm tạm trong `$TMPDIR` (khoảng 650 MB); máy có `/tmp` nằm trong RAM thì đặt `TMPDIR=/var/tmp`.
3. Quay về bản trước: `sudo deploy/cai-ban-phat-hanh.sh --ve v0.2.0`.

- Bố trí theo hợp đồng trang của QHome (repo `qhome-network`, `contracts/site.md`): file chạy ở `/opt/qlaw/releases/<tag>/` và `/opt/qlaw/current` (chỉ đọc lúc chạy); dữ liệu ở `/var/lib/qlaw/` gồm `repo/` (repo dữ liệu và `goi/`), `index/` (chỉ mục, kho vectơ, nhật ký câu tìm) và `mo-hinh/`. Dịch vụ chạy bằng user `luat` và chỉ ghi được vào `/var/lib/qlaw/index`. `deploy/cai-lan-dau.sh` tạo user, thư mục, clone repo dữ liệu và cài unit trên máy mới. Các script đọc `LUAT_HOME` (mặc định `/opt/qlaw`) và `LUAT_VAR` (mặc định `/var/lib/qlaw`); máy cài kiểu cũ đặt cả hai là `/opt/luat`.
- `deploy/luat-web.service` chỉ nghe `127.0.0.1:8092` (`LUAT_LISTEN`), sau Caddy cùng máy, và chạy ở gốc `/` của subdomain riêng (`LUAT_BASE` trống). Kiểm sống: `http://127.0.0.1:8092/healthz`, trả 200 khi chỉ mục đã dựng xong; trước đó cổng chưa mở. Địa chỉ công khai lấy từ `LUAT_SITE_URL`, không đặt thì lấy `QHOME_URL_QLAW` trong `/etc/qhome/sites.env` (drop-in `qhome.conf` của `qhome-network` nạp file này và đặt `MemoryMax`, `CPUWeight`). Chạy dưới tiền tố thì đặt `LUAT_BASE=/luat` và `LUAT_SITE_URL` có cả tiền tố.
- Logo: `/static/logo.svg` (`image/svg+xml`, cache 1 ngày, URL cố định không kèm mã phiên bản) để trang nhà nhúng bằng thẻ ảnh.
- Chỉ mục ở `/var/lib/qlaw/index` (`LUAT_INDEX`, nằm trong `ReadWritePaths`). Khi dữ liệu đổi, `luat-web` chỉ dọn nội dung bên trong thư mục này rồi dựng lại, không xóa chính thư mục, nên chạy được với `ProtectSystem=strict`.
- Nếu bản phát hành đã được tạo tay trên trang Releases trước khi workflow chạy, workflow chỉ đưa file lên (`gh release upload --clobber`).

- Dữ liệu (`data/`, `kb/`) vẫn lấy bằng `git pull` trong `/var/lib/qlaw/repo`; script cài tự kéo `main` (tắt bằng `LUAT_KHONG_KEO_DU_LIEU=1`).
- Gói Thông tư, Quyết định (`goi/`, ~2 GB giải nén) không nằm trong git: máy thu thập chạy `deploy/dong-goi-du-lieu.sh <tag>` để đưa `luat-du-lieu-goi.tar.gz` lên bản phát hành; script cài tải gói của bản đó (nếu có) vào `/var/lib/qlaw/repo/goi` (tắt bằng `LUAT_KHONG_TAI_GOI=1`). Web tự gộp danh mục gói; chỉ mục tìm kiếm cho ~20.000 văn bản (điều, cùng phụ lục và nội dung ngoài điều) cần ~1,3 GB đĩa, dựng lần đầu khoảng 2 đến 3 phút, RAM đỉnh khoảng 550 MB; bật tìm theo nghĩa thêm khoảng 0,55 GB (`MemoryMax=1536M`).
- Bật tìm theo nghĩa trên máy nhà: `sudo deploy/tai-mo-hinh.sh` (tải mô hình và ONNX Runtime và mô hình xếp lại vào `/var/lib/qlaw/mo-hinh`, khoảng 275 MB, có so SHA-256), rồi `sudo deploy/luat-keo-du-lieu.sh` (thấy thư mục mô hình thì chạy `luat-web --nhung`, tương đương `luat nhung`, rồi khởi động lại `luat-web`). Log của `luat-web` ghi "Tìm theo nghĩa: bật, … điều" khi đã nạp. Để nhúng câu hỏi qua dịch vụ embedding dùng chung (`qai-embed`): đặt `QHOME_AI_TOKEN=<token của qlaw>` trong `/etc/qhome/qlaw.env` (quyền 600, không commit) rồi khởi động lại; log ghi thêm "câu hỏi nhúng qua qai-embed (…)". Vẫn nên giữ thư mục mô hình để có dự phòng. `libonnxruntime.so` lấy từ gói wheel onnxruntime 1.29.0 trên PyPI, cần glibc từ 2.28.
- Yêu cầu máy nhà: Linux x86_64, glibc từ 2.39 (Debian 13, Ubuntu 24.04 trở lên), có `git`, `curl`, `tar`. File chạy được build trong container `debian:13`, cùng hệ điều hành với máy nhà; script cài thử chạy file trước, máy quá cũ thì dừng và giữ nguyên bản đang dùng. Máy khác thì build tại chỗ bằng `cargo build --release`.
- Tiết kiệm phút Actions: `release` chỉ chạy theo tag, `ci` chỉ chạy khi có pull request, `cap-nhat` mỗi ngày một lần. Repo public nên Actions hiện không tính phút; nếu sau này chuyển private và hết phút free thì build ở máy nhà như cũ, `deploy/luat-cap-nhat.sh` tự dùng `cargo` khi không thấy `/opt/qlaw/current/luat`.
- Triển khai: `deploy/luat-web.service` (systemd, giới hạn 1.536 MB). File chạy build sẵn: xem mục "Phát hành và cài trên máy nhà". Bản gốc trên Cloudflare R2: `deploy/r2-dong-bo.sh`, rồi đặt `LUAT_GOC_BASE`.

## Cảnh báo khi hỏng

Workflow `canh-bao` chạy 4 lần một ngày và ngay sau mỗi lượt `cap-nhat`. Có vấn đề thì nó mở một issue nhãn `canh-bao` giao cho chủ repo, nên GitHub tự gửi email và thông báo trên app GitHub. Vấn đề hết thì issue tự đóng. Mỗi mục chỉ có một issue đang mở.

| Mục | Báo khi |
|---|---|
| Lượt thu ban đêm | Lượt `cap-nhat` gần nhất không thành công, hoặc quá 36 giờ không có lượt theo lịch |
| Dữ liệu cũ | Ngày "tổng hợp đến" trên `main` hoặc trên trang cũ hơn 4 ngày |
| Trang | Ba lần gọi `/trang-thai` liền đều không được |
| AI | Một phần AI không trả lời, hoặc phần bắt buộc đang tắt |

Riêng thẻ trả lời soạn sẵn do workflow `cap-nhat` soát sau mỗi lượt thu. Kết quả nằm ở một issue tên "Thẻ trả lời cần soát", giao cho chủ repo, gồm thẻ đang tự ẩn vì căn cứ đổi, mốc luật trong 30 ngày tới và thẻ quá một quý chưa kiểm. Hết việc thì issue tự đóng. Cách soát: `docs/WEB.md`.

Trang tự nêu tình trạng ở `/trang-thai` (công khai): ngày dữ liệu, số văn bản, và `tim_nghia`, `nhung`, `doc_ky` là `ok`, `loi`, `tat` hoặc `chua-kiem`. Trang không nêu địa chỉ, tên máy hay nội dung lỗi.

Đặt ở Settings, Secrets and variables, Actions, Variables:

| Biến | Ý nghĩa | Mặc định |
|---|---|---|
| `LUAT_SITE_URL` | Địa chỉ công khai của trang. Chưa đặt thì không kiểm trang và AI | trống |
| `LUAT_CANH_BAO_NGAY` | Số ngày thì coi dữ liệu là cũ | `4` |
| `LUAT_AI_CAN` | Phần AI bắt buộc phải bật | `tim_nghia,doc_ky` |

Sau khi deploy:

1. Mở `<địa chỉ trang>/trang-thai`, thấy `tim_nghia` và `doc_ky` là `ok`.
2. Đặt biến `LUAT_SITE_URL`. Máy chủ chưa bật `luat-keo-du-lieu.timer` thì bật, nếu không dữ liệu trên trang sẽ đứng yên và bị báo.
3. Actions, workflow `canh-bao`, "Run workflow", chọn "thu" để nhận một tin thử.

Máy nhà tắt hay mất mạng cũng được báo ở mục "Trang". Lịch của GitHub có thể trễ vài giờ, nên đây không phải cảnh báo tức thì.
