//! Dựng dữ liệu và KB từ `raw/` (không cần mạng, chạy lại bao nhiêu lần cũng ra cùng kết quả).

use crate::docx;
use crate::store::{write_if_changed, write_json, FileRef, Manifest, RawMeta, Store};
use crate::structure::{self, Kind, Node};
use anyhow::{Context, Result};
use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use unicode_normalization::UnicodeNormalization;

pub const KB_PART: &str = "kb/luat/van-ban";
pub const CONVERTED_SUFFIX: &str = ".chuyen-doi.docx";

/// Chuyển các file .doc trong raw/ sang .docx bằng LibreOffice (nếu có). Trả về số file đã chuyển.
pub fn convert_docs(store: &Store) -> Result<usize> {
    use std::process::Command;
    let soffice = ["soffice", "libreoffice"].into_iter().find(|b| {
        Command::new(b)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    });
    let Some(soffice) = soffice else {
        anyhow::bail!("không tìm thấy LibreOffice (soffice) để chuyển .doc sang .docx");
    };
    let tmp = std::env::temp_dir().join(format!("luat-doc-{}", std::process::id()));
    let mut n = 0;
    for m in store.all_raw()? {
        for f in &m.files {
            let Some(p) = &f.path else { continue };
            let low = f.name.to_lowercase();
            if !(low.ends_with(".doc") || low.ends_with(".rtf")) {
                continue;
            }
            let src = store.root.join(p);
            let dst = store.root.join(format!("{p}{CONVERTED_SUFFIX}"));
            // File gốc không có trên máy này (kho chỉ commit meta.json): bỏ qua, không gọi LibreOffice.
            let chu = store.root.join(format!("{p}{CHU_SUFFIX}"));
            if dst.exists() || chu.exists() || !src.exists() {
                continue;
            }
            fs::create_dir_all(&tmp)?;
            // Một số file .rtf của nguồn thiếu dấu "}" đóng nhóm gốc nên LibreOffice không mở được:
            // chuyển từ bản sao đã đóng đủ ngoặc (file gốc giữ nguyên).
            let input = match repair_rtf(&src)? {
                Some(fixed) => {
                    let t = tmp.join(src.file_name().unwrap());
                    fs::write(&t, fixed)?;
                    t
                }
                None => src.clone(),
            };
            let st = chay_co_han(
                Command::new(soffice)
                    // Hồ sơ riêng cho mỗi lần chạy: LibreOffice khác đang mở hay bị treo thì lệnh
                    // dùng chung hồ sơ sẽ thoát ngay mà không chuyển gì.
                    .arg(format!(
                        "-env:UserInstallation=file://{}",
                        tmp.join("ho-so").display()
                    ))
                    .args(["--headless", "--convert-to", "docx", "--outdir"])
                    .arg(&tmp)
                    .arg(&input),
                HAN_CHUYEN_DOC,
            )
            .context("chạy LibreOffice")?;
            let produced = tmp.join(src.with_extension("docx").file_name().unwrap());
            let Some(st) = st else {
                eprintln!("  x LibreOffice quá {} giây: {p}", HAN_CHUYEN_DOC.as_secs());
                let _ = fs::remove_file(&produced);
                n += usize::from(doc_bang_antiword(&src, &chu)?);
                continue;
            };
            if !st.success() || !produced.exists() {
                eprintln!("  x LibreOffice không chuyển được {p}");
                n += usize::from(doc_bang_antiword(&src, &chu)?);
                continue;
            }
            fs::copy(&produced, &dst)?;
            let _ = fs::remove_file(&produced);
            n += 1;
            eprintln!("  ~ {p} -> {}", store.rel(&dst));
        }
    }
    let _ = fs::remove_dir_all(&tmp);
    Ok(n)
}

/// Chữ trích bằng antiword khi LibreOffice chịu thua, mỗi dòng một đoạn.
const CHU_SUFFIX: &str = ".chu.txt";

/// Đường lui cho .doc làm LibreOffice treo: antiword chỉ lấy chữ và bảng đơn giản, không dựng trang nên
/// không treo. Máy không có antiword, hoặc file không ra đủ chữ, thì trả về false.
fn doc_bang_antiword(src: &std::path::Path, dst: &std::path::Path) -> Result<bool> {
    let Ok(out) = std::process::Command::new("antiword")
        .args(["-m", "UTF-8.txt", "-w", "0"])
        .arg(src)
        .output()
    else {
        return Ok(false);
    };
    let s = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() || s.split_whitespace().count() < 200 {
        return Ok(false);
    }
    fs::write(dst, s.as_bytes())?;
    eprintln!("  ~ đọc bằng antiword: {}", src.display());
    Ok(true)
}

/// Thời hạn cho một lần LibreOffice chuyển file: có file .doc hỏng làm LibreOffice treo vô hạn.
const HAN_CHUYEN_DOC: std::time::Duration = std::time::Duration::from_secs(90);

/// Chạy lệnh với thời hạn. Quá hạn thì dừng cả nhóm tiến trình (LibreOffice chạy qua tiến trình
/// con) và trả về None.
fn chay_co_han(
    cmd: &mut std::process::Command,
    han: std::time::Duration,
) -> Result<Option<std::process::ExitStatus>> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut con = cmd
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    let t0 = std::time::Instant::now();
    loop {
        if let Some(st) = con.try_wait()? {
            return Ok(Some(st));
        }
        if t0.elapsed() >= han {
            #[cfg(unix)]
            {
                let _ = std::process::Command::new("kill")
                    .args(["-KILL", "--", &format!("-{}", con.id())])
                    .status();
            }
            let _ = con.kill();
            let _ = con.wait();
            return Ok(None);
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// RTF thiếu ngoặc đóng: trả về nội dung đã thêm đủ "}" (None nếu không cần sửa).
fn repair_rtf(p: &std::path::Path) -> Result<Option<Vec<u8>>> {
    if !p.to_string_lossy().to_lowercase().ends_with(".rtf") {
        return Ok(None);
    }
    let b = fs::read(p)?;
    let mut depth: i64 = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1, // bỏ qua ký tự được thoát (\{ \} \\)
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    if depth <= 0 {
        return Ok(None);
    }
    let mut out = b;
    out.extend(std::iter::repeat_n(b'}', depth as usize));
    Ok(Some(out))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nguon {
    pub ten: String,
    pub url: String,
    pub fetched_at: DateTime<Utc>,
    pub page_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cong_bao: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cong_bao_url: Option<String>,
    pub files: Vec<FileRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VanBan {
    pub id: String,
    pub so_ky_hieu: String,
    pub loai: String,
    pub co_quan: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ngay_ban_hanh: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ngay_hieu_luc: Option<NaiveDate>,
    pub trich_yeu: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub nguoi_ky: String,
    pub nguon: Nguon,
    /// Đường dẫn trang KB (tương đối từ gốc repo).
    pub kb_path: String,
    pub so_dieu: usize,
    pub cau_truc: Vec<Node>,
    /// Ghi chú khi không tách được nội dung (vd. chỉ có PDF scan).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghi_chu: Option<String>,
    /// Lĩnh vực (phân loại tự động theo trích yếu, khung 12 nhóm từ Bộ pháp điển).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linh_vuc: Vec<String>,
    /// Văn bản này sửa đổi / hướng dẫn / làm hết hiệu lực văn bản nào (tự nhận từ trích yếu và điều hiệu lực).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quan_he: Vec<crate::quan_he::QuanHe>,
    /// Chiều ngược của quan_he, trong cùng tập dữ liệu.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bi_tac_dong: Vec<crate::quan_he::QuanHe>,
    /// het_hieu_luc | chua_co_hieu_luc | con_hieu_luc | "" (chưa rõ); tính theo dữ liệu trong kho.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tinh_trang: String,
    /// Tình trạng do CSDL quốc gia về pháp luật (vbpl.vn) ghi, theo bản chụp trong data/vbpl/.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hieu_luc_vbpl: Option<crate::vbpl::HieuLuc>,
}

pub(crate) fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// Đổi chữ Kirin trông giống chữ Latinh về chữ Latinh. Nguồn có số hiệu gõ lẫn chữ Kirin
/// ("436/2026/NĐ-CР" với "Р" Kirin): không đổi thì gõ đúng số hiệu không khớp, và bản cùng số
/// hiệu ở nguồn khác không được nhận là trùng.
pub fn la_tinh(s: &str) -> std::borrow::Cow<'_, str> {
    if !s.chars().any(|c| ('\u{400}'..='\u{4ff}').contains(&c)) {
        return std::borrow::Cow::Borrowed(s);
    }
    const KIRIN: &str = "АВЕКМНОРСТХаеорсху";
    const LATIN: &str = "ABEKMHOPCTXaeopcxy";
    let doi: Vec<(char, char)> = KIRIN.chars().zip(LATIN.chars()).collect();
    std::borrow::Cow::Owned(
        s.chars()
            .map(|c| {
                doi.iter()
                    .find(|(k, _)| *k == c)
                    .map(|(_, l)| *l)
                    .unwrap_or(c)
            })
            .collect(),
    )
}

/// Số hiệu bỏ phần nguồn gõ thừa: "Luật số: 118/2025/QH15", "Thông tư 44/2024/TT-BYT",
/// "134/2010/ TT-BTC", "22/2023/NĐ-CP (1)", chữ "Ð" (eth) thay chữ "Đ".
pub fn sach_so(so: &str) -> String {
    use std::sync::LazyLock;
    static DAU: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)^(?:(?:luật|thông tư|nghị định|nghị quyết|quyết định|chỉ thị)\s+)?(?:số(?:\s*hiệu)?\s*:?\s*)?(\d)",
        )
        .unwrap()
    });
    static DUOI: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?:\s+của Bộ\s.*|\s*\(\d[\d ]*\))$").unwrap());
    static GACH: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"\s*/\s*").unwrap());
    let s = nfc(so).replace('Ð', "Đ");
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = DAU.replace(&s, "$1");
    let s = DUOI.replace(&s, "");
    GACH.replace_all(&s, "/").into_owned()
}

/// Các bản của vbpl.vn trùng với một văn bản khác trong tập: cùng loại, cùng ngày ban hành, số hiệu chỉ
/// khác dấu câu và trích yếu gần như nhau. Trong mỗi nhóm giữ bản nguồn khác có toàn văn, không có thì
/// giữ bản vbpl.vn không thiếu phần, trích yếu không viết hoa hết, chữ dài hơn.
fn ban_trung_vbpl(docs: &[VanBan]) -> std::collections::HashSet<String> {
    let tu = |s: &str| -> std::collections::HashSet<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect()
    };
    let gan = |a: &VanBan, b: &VanBan| {
        let (a, b) = (tu(&a.trich_yeu), tu(&b.trich_yeu));
        a.intersection(&b).count() * 10 >= a.len().min(b.len()).max(1) * 7
    };
    let hang = |d: &VanBan, dai_nhat: usize| {
        let dai = so_tu(&d.cau_truc);
        (
            !lacks_text(d),
            !d.id.starts_with("vbpl-"),
            dai * 4 >= dai_nhat * 3,
            !toan_hoa(&d.trich_yeu),
            dai,
        )
    };
    let mut nhom: HashMap<(String, &str, NaiveDate), Vec<&VanBan>> = HashMap::new();
    for d in docs {
        let k: String = d
            .so_ky_hieu
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .collect();
        if let (true, Some(n)) = (k.contains(|c: char| c.is_ascii_digit()), d.ngay_ban_hanh) {
            nhom.entry((k, d.loai.as_str(), n)).or_default().push(d);
        }
    }
    let mut bo = std::collections::HashSet::new();
    for mut v in nhom.into_values().filter(|v| v.len() > 1) {
        let dai_nhat = v.iter().map(|d| so_tu(&d.cau_truc)).max().unwrap_or(0);
        v.sort_by(|a, b| {
            let (x, y) = (hang(a, dai_nhat), hang(b, dai_nhat));
            y.cmp(&x).then(a.id.cmp(&b.id))
        });
        let giu = v[0];
        bo.extend(
            v[1..]
                .iter()
                .filter(|d| d.id.starts_with("vbpl-") && gan(giu, d))
                .map(|d| d.id.clone()),
        );
    }
    bo
}

fn toan_hoa(s: &str) -> bool {
    let hoa = s.chars().filter(|c| c.is_uppercase()).count();
    hoa * 2 > s.chars().filter(|c| c.is_alphabetic()).count()
}

/// Trích yếu viết hoa chuyển mã hỏng: "HƯớNG DẫN CHế Ðộ" (chữ có dấu thành chữ thường).
fn hoa_lan_thuong(s: &str) -> bool {
    s.split_whitespace()
        .filter(|w| {
            let c: Vec<char> = w.chars().filter(|c| c.is_alphabetic()).collect();
            c.windows(3)
                .any(|x| x[0].is_uppercase() && x[1].is_lowercase() && x[2].is_uppercase())
        })
        .count()
        >= 2
}

/// Tên file KB theo số hiệu; số hiệu không có năm (vd. 44/VBHN-VPQH lặp lại mỗi năm) thêm năm
/// ban hành cho khỏi trùng. `id` = "<nguồn>-<mã>", dùng khi không có số hiệu.
fn so_slug(so: &str, id: &str, ban_hanh: Option<NaiveDate>) -> String {
    let has_year = regex::Regex::new(r"(19|20)\d{2}").unwrap().is_match(so);
    match (so.is_empty(), has_year, ban_hanh) {
        (true, _, _) => id.to_string(),
        (false, false, Some(d)) => format!("{}-{}", slugify(so), d.format("%Y")),
        _ => slugify(so),
    }
}

pub fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%d/%m/%Y").ok()
}

pub fn vn_date(d: &NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

fn vn_tz() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600).unwrap()
}

/// Ngày theo giờ Việt Nam.
pub fn ngay_vn(t: &DateTime<Utc>) -> NaiveDate {
    t.with_timezone(&vn_tz()).date_naive()
}

pub fn vn_datetime(t: &DateTime<Utc>) -> String {
    t.with_timezone(&vn_tz())
        .format("%d/%m/%Y %H:%M (giờ VN)")
        .to_string()
}

pub fn slugify(s: &str) -> String {
    let base: String = s
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'đ' => 'd',
            'Đ' => 'd',
            c => c.to_ascii_lowercase(),
        })
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    base.split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn md_escape_cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

fn yaml_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// File gốc có trên máy này không (clone mới chỉ có meta.json, file gốc nằm ở máy thu thập).
fn has_local_original(store: &Store, m: &RawMeta) -> bool {
    m.files
        .iter()
        .filter_map(|f| f.path.as_ref())
        .any(|p| store.root.join(p).exists())
}

const NOTE_THIN: &str =
    "File của nguồn không chứa toàn văn (chỉ có trang đầu hoặc lệnh công bố); đối chiếu bản PDF tại nguồn.";

fn finish(mut nodes: Vec<Node>, note: Option<String>) -> (Vec<Node>, Option<String>) {
    structure::tach_cuoi(&mut nodes);
    // Trang bìa / lệnh công bố chỉ vài trăm chữ. Đếm chữ thay vì đếm đoạn: Chỉ thị, Nghị quyết
    // cá biệt không chia điều, chỉ có ít đoạn dài nhưng vẫn là toàn văn.
    let thin = !nodes.iter().any(|n| n.kind == Kind::Dieu) && so_tu(&nodes) < 600;
    if thin {
        (nodes, Some(NOTE_THIN.to_string()))
    } else {
        (nodes, note)
    }
}

fn so_tu(nodes: &[Node]) -> usize {
    nodes
        .iter()
        .flat_map(|n| n.noi_dung.iter())
        .map(|l| l.split_whitespace().count())
        .sum()
}

/// Bản Word trên máy chỉ có trang bìa hoặc lệnh công bố, và nguồn còn bản PDF.
pub fn chi_co_bia(store: &Store, m: &RawMeta) -> bool {
    m.files
        .iter()
        .any(|f| f.name.to_lowercase().ends_with(".pdf"))
        && extract_theo(store, m, false)
            .is_ok_and(|x| x.1.is_some_and(|g| g.starts_with(NOTE_THIN)))
}

/// (năm, số) Công báo ở đầu tên file: "2019_1001 + 1002_54-2019-QH14.doc" → (2019, 1001).
fn so_cong_bao(ten: &str) -> Option<(u32, u32)> {
    let (nam, sau) = ten.split_once('_')?;
    let so: String = sau.chars().take_while(char::is_ascii_digit).collect();
    (nam.len() == 4).then_some(())?;
    Some((nam.parse().ok()?, so.parse().ok()?))
}

/// Trích nội dung theo thứ tự ưu tiên: .docx gốc > bản chuyển từ .doc (LibreOffice) > PDF (pdftotext).
/// Bản Word chỉ có trang bìa mà bản PDF dài hơn hẳn thì lấy PDF.
pub fn extract(store: &Store, m: &RawMeta) -> Result<(Vec<Node>, Option<String>)> {
    let word = extract_theo(store, m, false)?;
    if !word.1.as_deref().is_some_and(|g| g.starts_with(NOTE_THIN)) {
        return Ok(word);
    }
    let pdf = extract_theo(store, m, true)?;
    Ok(if so_tu(&pdf.0) > so_tu(&word.0) * 3 / 2 {
        pdf
    } else {
        word
    })
}

fn extract_theo(
    store: &Store,
    m: &RawMeta,
    uu_tien_pdf: bool,
) -> Result<(Vec<Node>, Option<String>)> {
    let local = |f: &FileRef| {
        f.path
            .as_ref()
            .map(|p| store.root.join(p))
            .filter(|p| p.exists())
    };
    let ext = |f: &FileRef, e: &str| f.name.to_lowercase().ends_with(e);
    // Văn bản dài được Công báo chia thành nhiều số ("Xem tiếp Công báo số ..."): mỗi số một file.
    // Ghép mọi phần cùng định dạng theo số Công báo trong tên file (nguồn có khi xếp theo chữ nên
    // số 1001 đứng trước 999); tên không ghi số thì giữ thứ tự trên trang nguồn. Thiếu phần thì ghi chú.
    let parts = |e: &[&str]| -> Vec<&FileRef> {
        let mut v: Vec<&FileRef> = m
            .files
            .iter()
            .filter(|f| e.iter().any(|x| ext(f, x)))
            .collect();
        if v.iter().all(|f| so_cong_bao(&f.name).is_some()) {
            v.sort_by_key(|f| so_cong_bao(&f.name));
        }
        v
    };
    let missing_note = |all: &[&FileRef], got: usize| -> Option<String> {
        (got < all.len()).then(|| {
            format!(
                "THIẾU PHẦN: nguồn chia văn bản thành {} file, mới có {} file trên máy; nội dung dưới đây chưa đủ (chạy `luat bo-sung-pdf`).",
                all.len(),
                got
            )
        })
    };
    let join_notes = |a: Option<String>, b: Option<&str>| -> Option<String> {
        match (a, b) {
            (Some(a), Some(b)) => Some(format!("{a} {b}")),
            (Some(a), None) => Some(a),
            (None, b) => b.map(String::from),
        }
    };

    // Án lệ không chia điều: dòng "Điều 193. ..." trong đó là trích luật khác, không phải điều của
    // chính án lệ, nên giữ toàn văn thành một khối.
    let tach = |blocks: Vec<docx::Block>| -> Vec<Node> {
        if m.source == crate::an_le::SOURCE {
            structure::mot_khoi(&prepare(blocks))
        } else if m.source == crate::dieu_uoc::SOURCE {
            crate::dieu_uoc::tach(&prepare(blocks))
        } else {
            structure::split(&prepare(blocks))
        }
    };

    // Công hàm, thư trao đổi chỉ vài trăm chữ vẫn là toàn văn, không phải trang bìa.
    let xong = |mut nodes: Vec<Node>, note: Option<String>| {
        if m.source == crate::dieu_uoc::SOURCE {
            structure::tach_cuoi(&mut nodes);
            let note = crate::dieu_uoc::ghi_chu(&m.attrs, &nodes, note);
            (nodes, note)
        } else {
            finish(nodes, note)
        }
    };

    // Thiếu phần Word (file hỏng ở nguồn) mà có đủ mọi phần PDF thì dùng PDF.
    let pdf_all = parts(&[".pdf"]);
    let pdf_complete = !pdf_all.is_empty() && pdf_all.iter().all(|f| local(f).is_some());
    let word_incomplete = |e: &[&str]| {
        let w = parts(e);
        !w.is_empty() && w.iter().any(|f| local(f).is_none())
    };
    let skip_word = pdf_complete
        && (uu_tien_pdf || word_incomplete(&[".docx"]) || word_incomplete(&[".doc", ".rtf"]));

    let docx_parts = parts(&[".docx"]);
    let docx_local: Vec<_> = docx_parts.iter().filter_map(|f| local(f)).collect();
    if !docx_local.is_empty() && !skip_word {
        let mut blocks = Vec::new();
        for p in &docx_local {
            blocks.extend(
                docx::extract_blocks(&fs::read(p)?)
                    .with_context(|| format!("đọc {}", p.display()))?,
            );
        }
        let note = missing_note(&docx_parts, docx_local.len());
        return Ok(xong(tach(blocks), note));
    }

    let doc_parts = parts(&[".doc", ".rtf"]);
    let doc_local: Vec<_> = doc_parts
        .iter()
        .filter_map(|f| local(f).map(|p| (f, p)))
        .collect();
    if !doc_local.is_empty() && !skip_word {
        let mut blocks = Vec::new();
        let mut converted = 0;
        let mut co_antiword = false;
        for (_, p) in &doc_local {
            let conv = std::path::PathBuf::from(format!("{}{CONVERTED_SUFFIX}", p.display()));
            if conv.exists() {
                blocks.extend(docx::extract_blocks(&fs::read(&conv)?)?);
                converted += 1;
                continue;
            }
            let chu = std::path::PathBuf::from(format!("{}{CHU_SUFFIX}", p.display()));
            if chu.exists() {
                blocks.extend(
                    fs::read_to_string(&chu)?
                        .lines()
                        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
                        .filter(|l| !l.is_empty())
                        .map(docx::Block::Para),
                );
                converted += 1;
                co_antiword = true;
            }
        }
        if converted == doc_local.len() {
            let tcvn = crate::tcvn3::is_tcvn3(blocks.iter().filter_map(|b| match b {
                docx::Block::Para(p) => Some(p.as_str()),
                _ => None,
            }));
            let mut base = if doc_local.iter().any(|(f, _)| ext(f, ".rtf")) {
                "Nguồn chỉ có bản .rtf; nội dung trích từ bản chuyển sang .docx bằng LibreOffice."
                    .to_string()
            } else {
                "Nguồn chỉ có bản .doc (Word 97); nội dung trích từ bản chuyển sang .docx bằng LibreOffice.".to_string()
            };
            if co_antiword {
                base.push_str(" LibreOffice không mở được file nên phần này lấy chữ bằng antiword: mất số thứ tự tự động và khung bảng, cần đối chiếu bản gốc.");
            }
            if tcvn {
                base.push_str(" File gốc gõ bằng phông TCVN3 (.VnTime), đã chuyển sang Unicode.");
            }
            let note = join_notes(missing_note(&doc_parts, doc_local.len()), Some(&base));
            return Ok(xong(tach(blocks), note));
        }
        return Ok((
            vec![],
            Some("Nguồn chỉ có bản .doc/.rtf, chưa chuyển đổi được; chạy `luat chuyen-doc` (cần LibreOffice).".into()),
        ));
    }

    let pdf_parts = parts(&[".pdf"]);
    let pdf_local: Vec<_> = pdf_parts.iter().filter_map(|f| local(f)).collect();
    if !pdf_local.is_empty() {
        let mut blocks = Vec::new();
        let (mut ocr_used, mut scanned_missing) = (false, false);
        let mut doc_ocr = Vec::new();
        for p in &pdf_local {
            let ocr = crate::ocr::ocr_path(p);
            if ocr.exists() {
                ocr_used = true;
                blocks.extend(
                    join_pdf_lines(&crate::ocr::clean(&fs::read_to_string(&ocr)?))
                        .into_iter()
                        .map(docx::Block::Para),
                );
                doc_ocr.push(p.clone());
            } else if crate::ocr::is_scanned(p).unwrap_or(false)
                || crate::ocr::hong_lop_chu(p).unwrap_or(false)
            {
                scanned_missing = true;
            } else {
                match pdf_text(p) {
                    Ok(paras) => blocks.extend(paras.into_iter().map(docx::Block::Para)),
                    Err(e) => {
                        return Ok((vec![], Some(format!("Không trích được chữ từ PDF: {e:#}"))))
                    }
                }
            }
        }
        if scanned_missing {
            return Ok((
                vec![],
                Some("Nguồn chỉ có bản PDF scan, chưa nhận dạng chữ; chạy `luat ocr` (cần tesseract-ocr-vie).".into()),
            ));
        }
        let base = if ocr_used {
            format!(
                "Nguồn chỉ có bản PDF scan; nội dung nhận dạng chữ bằng OCR (tesseract), có thể sai chữ, số.{} Đối chiếu bản PDF gốc trước khi trích dẫn.",
                crate::ocr::cau_chat_luong(&doc_ocr)
            )
        } else {
            "Nguồn chỉ có bản PDF; nội dung trích bằng pdftotext, có thể lệch xuống dòng hoặc bảng."
                .to_string()
        };
        let note = join_notes(missing_note(&pdf_parts, pdf_local.len()), Some(&base));
        return Ok(xong(tach(blocks), note));
    }

    // Vài văn bản cũ nguồn chỉ có ảnh scan (.tif) hoặc trang HTML.
    let anh_parts = parts(crate::ocr::DUOI_ANH);
    let anh_local: Vec<_> = anh_parts.iter().filter_map(|f| local(f)).collect();
    if !anh_local.is_empty() {
        let mut blocks = Vec::new();
        for p in &anh_local {
            let ocr = crate::ocr::ocr_path(p);
            if !ocr.exists() {
                return Ok((
                    vec![],
                    Some("Nguồn chỉ có bản ảnh scan, chưa nhận dạng chữ; chạy `luat ocr` (cần tesseract-ocr-vie).".into()),
                ));
            }
            blocks.extend(
                join_pdf_lines(&crate::ocr::clean(&fs::read_to_string(&ocr)?))
                    .into_iter()
                    .map(docx::Block::Para),
            );
        }
        let base = format!(
            "Nguồn chỉ có bản ảnh scan; nội dung nhận dạng chữ bằng OCR (tesseract), có thể sai chữ, số.{} Đối chiếu bản gốc trước khi trích dẫn.",
            crate::ocr::cau_chat_luong(&anh_local)
        );
        let note = join_notes(missing_note(&anh_parts, anh_local.len()), Some(&base));
        return Ok(xong(tach(blocks), note));
    }
    let html_parts = parts(&[".html", ".htm"]);
    let html_local: Vec<_> = html_parts.iter().filter_map(|f| local(f)).collect();
    if !html_local.is_empty() {
        let mut blocks = Vec::new();
        for p in &html_local {
            blocks.extend(crate::vbpl::khoi_html(&crate::vbpl::giai_ma_html(
                &fs::read(p)?,
            )));
        }
        let base = if m.source == crate::vbpl::SOURCE {
            crate::vbpl::GHI_CHU
        } else {
            "Nguồn chỉ có bản HTML."
        };
        let note = join_notes(missing_note(&html_parts, html_local.len()), Some(base));
        if m.source == crate::vbpl::SOURCE {
            // Độ đầy đủ đã xét lúc nạp (src/vbpl_nap.rs): chỉ thị, thông tư ngắn vẫn là toàn văn.
            let mut nodes = tach(blocks);
            structure::tach_cuoi(&mut nodes);
            return Ok((nodes, note));
        }
        return Ok(xong(tach(blocks), note));
    }
    let note = if !doc_parts.is_empty() {
        "Nguồn chỉ có bản .doc (Word 97), chưa tải hoặc chưa chuyển đổi; chạy `luat chuyen-doc` (cần LibreOffice)."
    } else {
        "Chưa có file gốc để trích toàn văn; xem bản gốc theo đường dẫn nguồn (chạy `luat bo-sung-pdf` để tải PDF)."
    };
    Ok((vec![], Some(note.into())))
}

/// Chuẩn hoá khối trước khi tách điều: đổi chữ TCVN3 sang Unicode (nếu cả văn bản là TCVN3), NFC,
/// "Ð" (eth) thành "Đ", và bỏ đoạn nối giữa hai số Công báo: từ "(Xem tiếp Công báo số ...)" tới
/// "(Tiếp theo Công báo số ...)" chỉ là chữ ký số, đầu trang, tên văn bản nhắc lại.
fn prepare(blocks: Vec<docx::Block>) -> Vec<docx::Block> {
    static RE: std::sync::OnceLock<(regex::Regex, regex::Regex)> = std::sync::OnceLock::new();
    static GIUA: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let noi_giua = GIUA.get_or_init(|| {
        regex::Regex::new(r"(?i)\(\s*(?:xem tiếp|tiếp theo) công báo(?:\s+số)?[\s\d+]*\)").unwrap()
    });
    let (xem, tiep) = RE.get_or_init(|| {
        (
            regex::Regex::new(r"(?i)\(?\s*xem tiếp công báo(?:\s+số)?[\s\d+()]*\)?\s*$").unwrap(),
            regex::Regex::new(r"(?i)\(?\s*tiếp theo công báo(?:\s+số)?[\s\d+()]*\)?\s*$").unwrap(),
        )
    });
    let tcvn = crate::tcvn3::is_tcvn3(blocks.iter().filter_map(|b| match b {
        docx::Block::Para(p) => Some(p.as_str()),
        _ => None,
    }));
    let fix = |s: &str| {
        let s = if tcvn {
            crate::tcvn3::convert_tokens(s)
        } else {
            crate::tcvn3::convert_mixed(s).replace('\u{ad}', "")
        };
        let s = nfc(&crate::tcvn3::sua_d(&s.replace('\u{d0}', "Đ")));
        // Dòng nối lọt vào giữa đoạn hoặc ô bảng (bản PDF): bỏ riêng cụm đó.
        let s = if s.ends_with(')') && (xem.is_match(&s) || tiep.is_match(&s)) {
            s
        } else {
            noi_giua.replace_all(&s, " ").trim().to_string()
        };
        s
    };
    let blocks: Vec<docx::Block> = blocks
        .into_iter()
        .map(|b| match b {
            docx::Block::Para(p) => docx::Block::Para(fix(&p)),
            docx::Block::Row(cells) => docx::Block::Row(cells.iter().map(|c| fix(c)).collect()),
        })
        .collect();
    let para = |b: &docx::Block| match b {
        docx::Block::Para(p) => Some(p.clone()),
        _ => None,
    };
    let mut out = Vec::with_capacity(blocks.len());
    let mut i = 0;
    while i < blocks.len() {
        if let Some(p) = para(&blocks[i]) {
            if let Some(m) = xem.find(&p) {
                let head = p[..m.start()].trim();
                if !head.is_empty() {
                    out.push(docx::Block::Para(head.to_string()));
                }
                // Bỏ phần nối nếu gặp "(Tiếp theo ...)" trong vài đoạn kế tiếp.
                let end = (i + 1..blocks.len().min(i + 16))
                    .find(|&j| para(&blocks[j]).is_some_and(|q| tiep.is_match(&q)));
                i = end.unwrap_or(i) + 1;
                continue;
            }
            if tiep.is_match(&p) {
                i += 1;
                continue;
            }
        }
        out.push(blocks[i].clone());
        i += 1;
    }
    out
}

/// Trích chữ PDF bằng pdftotext (poppler), ghép dòng bị ngắt thành đoạn.
pub fn pdf_text(p: &std::path::Path) -> Result<Vec<String>> {
    let out = std::process::Command::new("pdftotext")
        .args(["-enc", "UTF-8", "-nopgbrk"])
        .arg(p)
        .arg("-")
        .output()
        .context("không chạy được pdftotext (cài poppler-utils)")?;
    if !out.status.success() {
        anyhow::bail!(
            "pdftotext lỗi: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(join_pdf_lines(&String::from_utf8_lossy(&out.stdout)))
}

pub fn join_pdf_lines(text: &str) -> Vec<String> {
    let start = regex::Regex::new(
        r"^(Điều\s+\d|Chương\s+[IVXLC\d]|CHƯƠNG\s+[IVXLC\d]|Mục\s+\d|Phần\s+thứ|PHẦN\s+THỨ|Phụ lục|PHỤ LỤC|\d+[a-zđ]?\.\s|[a-zđ]\)\s|[-+•“])",
    )
    .unwrap();
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut blank = false;
    let mut in_title = false;
    let dieu_label = regex::Regex::new(r"^Điều\s+\d+[a-zđ]?\.?$").unwrap();
    let noise = regex::Regex::new(
        r"^(?:CÔNG BÁO\s*/\s*Số\b.*|Ký bởi:.*|Email:.*|Cơ quan: Văn phòng Chính phủ|Thời gian ký:.*)$",
    )
    .unwrap();
    for raw in text.lines() {
        let line = nfc(raw)
            .replace('\u{d0}', "Đ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if line.is_empty() {
            blank = true;
            continue;
        }
        // Bỏ dòng chỉ có số trang, đầu trang Công báo và dấu chữ ký số của bản PDF.
        if line.chars().all(|c| c.is_ascii_digit()) && line.len() <= 4 {
            continue;
        }
        if noise.is_match(&line) {
            continue;
        }
        let ends_sentence = cur.ends_with(['.', ':', ';', '!', '?']);
        let upper_run = |s: &str| {
            s.chars()
                .filter(|c| c.is_alphabetic())
                .all(|c| !c.is_lowercase())
        };
        let starts_upper = line.chars().next().is_some_and(|c| c.is_uppercase());
        // Tiêu đề điều không có dấu chấm cuối: dòng sau viết hoa chữ đầu là đoạn mới.
        let title_ends = in_title && starts_upper && !dieu_label.is_match(&cur);
        let new_para = cur.is_empty()
            || start.is_match(&line)
            || ends_sentence
            || title_ends
            || (blank && upper_run(&line))
            || (upper_run(&cur) && !upper_run(&line));
        if new_para {
            // "Điều 5." đứng riêng một dòng: dòng kế tiếp là tiêu đề.
            in_title = line.starts_with("Điều ") || (dieu_label.is_match(&cur) && !title_ends);
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            cur = line;
        } else {
            // "Điều 1" không có dấu chấm, dòng sau là tiêu đề: thêm dấu chấm để nhận ra điều.
            if dieu_label.is_match(&cur) && !cur.ends_with('.') && starts_upper {
                cur.push('.');
            }
            cur.push(' ');
            cur.push_str(&line);
        }
        blank = false;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Công báo xếp một số Luật, Bộ luật của Quốc hội vào mục "Nghị quyết" (trích yếu dạng "luật Bảo vệ
/// bí mật nhà nước."). Nhận lại đúng loại theo trích yếu để không đè bản Luật cùng số hiệu.
fn sua_loai(loai: String, trich_yeu: String) -> (String, String) {
    if loai != "Nghị quyết" {
        return (loai, trich_yeu);
    }
    let t = trich_yeu.trim().trim_end_matches('.').trim();
    let lower = t.to_lowercase();
    // Kho xếp Bộ luật chung loại "Luật" như trang nguồn.
    if !(lower.starts_with("bộ luật ") || lower.starts_with("luật ")) {
        return (loai, trich_yeu);
    }
    let moi = "Luật";
    let mut c = t.chars();
    let hoa = c
        .next()
        .map(|f| f.to_uppercase().chain(c).collect::<String>())
        .unwrap_or_default();
    (moi.to_string(), hoa)
}

/// Mã loại trong số ký hiệu (phần sau dấu "/" cuối, trước dấu "-"), vd. "127/2013/NĐ-CP" → "Nghị định".
/// Dạng "1605/TTg-KGVX" (không có mã loại, chỉ có mã cơ quan) là công văn.
pub fn loai_theo_so(so: &str) -> Option<&'static str> {
    let tail = so.trim().rsplit('/').next()?;
    let (ma, sau) = tail.split_once('-')?;
    let loai = match ma.to_uppercase().as_str() {
        "NĐ" => "Nghị định",
        "NQ" => "Nghị quyết",
        "NQLT" => "Nghị quyết liên tịch",
        "TT" => "Thông tư",
        "TTLT" => "Thông tư liên tịch",
        "QĐ" => "Quyết định",
        "CT" => "Chỉ thị",
        "VBHN" => "Văn bản hợp nhất",
        "CĐ" => "Công điện",
        "TB" => "Thông báo",
        "HD" => "Hướng dẫn",
        _ => {
            // Số hiệu công văn: chỉ có số và mã cơ quan, không có năm, vd. 1605/TTg-KGVX.
            let parts: Vec<&str> = so.split('/').collect();
            let la_cv = parts.len() == 2
                && parts[0].chars().all(|c| c.is_ascii_digit())
                && !sau.is_empty()
                && ma.chars().all(char::is_alphabetic);
            return la_cv.then_some("Công văn");
        }
    };
    Some(loai)
}

/// vanban.chinhphu.vn ghi một số văn bản cũ là "Chưa được phân loại" hoặc "Qui phạm pháp luật":
/// đó không phải loại văn bản. Coi như để trống, để loại được suy từ số ký hiệu.
fn bo_loai_gia(loai: String) -> String {
    match loai.trim().to_lowercase().as_str() {
        "chưa được phân loại" | "qui phạm pháp luật" | "quy phạm pháp luật" => {
            String::new()
        }
        _ => loai,
    }
}

/// Số hiệu văn bản của Quốc hội không mang mã loại ("40/2026/QH16"). Khi trang nguồn để trống
/// loại, nhận Luật, Bộ luật theo đầu trích yếu (kho xếp Bộ luật chung loại "Luật").
fn loai_quoc_hoi(so: &str, trich_yeu: &str) -> Option<&'static str> {
    let tail = so.trim().rsplit('/').next()?;
    let qh = tail
        .strip_prefix("QH")
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    let t = trich_yeu.trim_start().to_lowercase();
    (qh && (t.starts_with("luật ") || t.starts_with("bộ luật "))).then_some("Luật")
}

/// Trang nguồn đôi khi để trống loại và trích yếu (thường là văn bản chỉ có PDF). Bù loại theo số
/// ký hiệu, trích yếu theo dòng ngay sau tên loại in hoa ở phần mở đầu ("NGHỊ ĐỊNH" → dòng sau).
fn bu_thuoc_tinh(loai: String, trich_yeu: String, so: &str, cau_truc: &[Node]) -> (String, String) {
    let loai = if loai.trim().is_empty() {
        loai_theo_so(so)
            .or_else(|| loai_quoc_hoi(so, &trich_yeu))
            .map(str::to_string)
            .unwrap_or(loai)
    } else {
        loai
    };
    if !trich_yeu.trim().is_empty() || loai.is_empty() {
        return (loai, trich_yeu);
    }
    let hoa = loai.to_uppercase();
    let mo_dau = cau_truc
        .iter()
        .find(|n| n.kind != Kind::Dieu)
        .map(|n| n.noi_dung.as_slice())
        .unwrap_or(&[]);
    let ty = mo_dau
        .iter()
        .position(|l| l.trim() == hoa)
        .and_then(|i| mo_dau.get(i + 1))
        .map(|l| {
            let l = l.split(" Căn cứ").next().unwrap_or(l).trim();
            // Bỏ tên cơ quan in hoa dính ở cuối (vd. "... quốc tế CHÍNH PHỦ").
            let mut w: Vec<&str> = l.split_whitespace().collect();
            while w.len() > 1
                && w.last().is_some_and(|x| {
                    x.chars().any(char::is_alphabetic) && x.chars().all(|c| !c.is_lowercase())
                })
            {
                w.pop();
            }
            w.join(" ")
        })
        .filter(|t| t.chars().count() >= 10)
        .unwrap_or(trich_yeu);
    (loai, ty)
}

fn to_van_ban(store: &Store, m: &RawMeta) -> Result<VanBan> {
    let a = |k: &str| m.attrs.get(k).map(|v| nfc(v)).unwrap_or_default();
    let so = la_tinh(&a("Số, ký hiệu")).into_owned();
    let (loai, mut trich_yeu) = sua_loai(
        bo_loai_gia(a("Loại văn bản")),
        la_tinh(&a("Trích yếu")).into_owned(),
    );
    let (mut cau_truc, ghi_chu) = extract(store, m)?;
    if structure::bo_van_ban_dung_truoc(&mut cau_truc, &so) {
        structure::tach_cuoi(&mut cau_truc);
        trich_yeu.clear();
    }
    let (loai, trich_yeu) = bu_thuoc_tinh(loai, trich_yeu, &so, &cau_truc);
    let loai_dir = slugify(if loai.is_empty() { "khac" } else { &loai });
    let ban_hanh = parse_date(&a("Ngày ban hành"));
    let so_slug = so_slug(&so, &format!("{}-{}", m.source, m.id), ban_hanh);
    Ok(VanBan {
        id: format!("{}-{}", m.source, m.id),
        so_dieu: cau_truc.iter().filter(|n| n.kind == Kind::Dieu).count(),
        kb_path: format!("{KB_PART}/{loai_dir}/{so_slug}.md"),
        so_ky_hieu: so,
        loai,
        co_quan: a("Cơ quan ban hành"),
        ngay_ban_hanh: parse_date(&a("Ngày ban hành")),
        ngay_hieu_luc: parse_date(&a("Ngày hiệu lực")),
        trich_yeu,
        nguoi_ky: a("Người ký"),
        nguon: Nguon {
            ten: m
                .attrs
                .get("Nguồn")
                .cloned()
                .unwrap_or_else(|| "Công báo (congbao.chinhphu.vn)".into()),
            url: m.url.clone(),
            fetched_at: m.fetched_at,
            page_sha256: m.page_sha256.clone(),
            cong_bao: m.cong_bao_title.clone(),
            cong_bao_url: m.cong_bao_url.clone(),
            files: m.files.clone(),
        },
        cau_truc,
        ghi_chu,
        linh_vuc: vec![],
        quan_he: vec![],
        bi_tac_dong: vec![],
        tinh_trang: String::new(),
        hieu_luc_vbpl: None,
    })
}

/// Mốc "tổng hợp đến": thời điểm cũ nhất trong các loại đã thu đủ (để không nói quá).
pub fn as_of(manifest: &Manifest) -> Option<DateTime<Utc>> {
    manifest
        .sources
        .values()
        .flat_map(|m| m.values())
        .filter_map(|s| s.checked_at)
        .min()
}

pub struct BuildStats {
    /// Kết quả dựng gói `goi/` (None khi máy không có dữ liệu gói).
    pub goi: Option<Box<BuildStats>>,
    pub loi: usize,
    pub canh_bao: usize,
    pub docs: usize,
    pub dieu: usize,
    pub no_text: usize,
}

/// Loại văn bản đóng gói riêng (thư mục `goi/`, không vào git, phát hành qua GitHub Releases):
/// nhiều văn bản, để trong git làm repo phình to.
pub const LOAI_GOI: &[&str] = &[
    "Thông tư",
    "Thông tư liên tịch",
    "Quyết định",
    crate::dieu_uoc::LOAI,
];
/// Thư mục gói dữ liệu, cùng cấu trúc data/, kb/ như gốc repo.
pub const GOI_DIR: &str = "goi";

pub fn la_goi(loai: &str) -> bool {
    LOAI_GOI.contains(&loai)
}

/// Dựng phần trong git (gốc repo) và gói `goi/` (chỉ khi máy có bản gốc hoặc bộ đệm của gói).
pub fn build(store: &Store) -> Result<BuildStats> {
    let metas = crate::dinh_chinh::Bang::doc(&store.root)?.ap_dung(store.all_raw()?);
    let (goi, chinh): (Vec<RawMeta>, Vec<RawMeta>) = metas.into_iter().partition(|m| {
        la_goi(&nfc(m
            .attrs
            .get("Loại văn bản")
            .map(|s| s.as_str())
            .unwrap_or("")))
    });
    let (mut stats, docs_chinh) = build_set(store, store, chinh, &[])?;
    let out_goi = Store {
        root: store.root.join(GOI_DIR),
    };
    let co_goi = goi.iter().any(|m| {
        has_local_original(store, m)
            || out_goi
                .root
                .join("data/van-ban")
                .join(format!("{}-{}.json", m.source, m.id))
                .exists()
    });
    if co_goi {
        let (g, _) = build_set(store, &out_goi, goi, &docs_chinh)?;
        stats.goi = Some(Box::new(g));
    }
    Ok(stats)
}

/// Dựng một tập văn bản: bản gốc đọc ở `store`, kết quả (data/, kb/, docs/) ghi vào `out`.
fn build_set(
    store: &Store,
    out: &Store,
    metas: Vec<RawMeta>,
    ngoai: &[VanBan],
) -> Result<(BuildStats, Vec<VanBan>)> {
    let manifest = store.load_manifest()?;
    let dinh_chinh = crate::dinh_chinh::Bang::doc(&store.root)?;
    let an_le_het: std::collections::HashSet<String> = metas
        .iter()
        .filter(|m| m.source == crate::an_le::SOURCE)
        .filter(|m| {
            m.attrs
                .get("Trạng thái")
                .is_some_and(|t| crate::an_le::da_bai_bo(&nfc(t)))
        })
        .map(|m| format!("{}-{}", m.source, m.id))
        .collect();
    let meta_ids: std::collections::HashSet<String> = metas
        .iter()
        .map(|m| format!("{}-{}.json", m.source, m.id))
        .collect();
    let mut docs: Vec<VanBan> = Vec::new();
    for m in metas {
        // Máy không có file gốc (vd. clone mới): dùng lại data/van-ban/<id>.json đã trích trước đó.
        let cached = out
            .root
            .join("data/van-ban")
            .join(format!("{}-{}.json", m.source, m.id));
        if !has_local_original(store, &m) && cached.exists() {
            let mut d: VanBan = serde_json::from_slice(&fs::read(&cached)?)?;
            // Bản trích trước khi tách chữ ký, phụ lục khỏi điều cuối: tách ngay (đã tách thì không đổi).
            structure::tach_cuoi(&mut d.cau_truc);
            // Bản trích trước khi sửa cách đếm ngoặc kép: điều nào còn nằm lẫn thì tách ra.
            let dung_truoc = structure::bo_van_ban_dung_truoc(&mut d.cau_truc, &d.so_ky_hieu);
            if dung_truoc {
                // Trích yếu của nguồn cũng là của văn bản đứng trước: để trống, bên dưới bù lại.
                d.trich_yeu.clear();
            }
            if m.source != crate::an_le::SOURCE
                && (structure::tach_sot(&mut d.cau_truc) || dung_truoc)
            {
                structure::tach_cuoi(&mut d.cau_truc);
                d.so_dieu = d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu).count();
            }
            if let Some(so) = dinh_chinh.so(&d.id).filter(|so| *so != d.so_ky_hieu) {
                d.so_ky_hieu = so.to_string();
                let thu_muc = d.kb_path.rsplit_once('/').map_or("", |x| x.0).to_string();
                d.kb_path = format!(
                    "{thu_muc}/{}.md",
                    so_slug(&d.so_ky_hieu, &d.id, d.ngay_ban_hanh)
                );
            }
            // Loại ghi tay phải áp cả vào bản trích sẵn, vì máy dựng thường không giữ file gốc.
            if let Some(loai) = dinh_chinh.loai(&d.id).filter(|l| *l != d.loai) {
                d.loai = loai.to_string();
                d.kb_path = format!(
                    "{KB_PART}/{}/{}.md",
                    slugify(&d.loai),
                    so_slug(&d.so_ky_hieu, &d.id, d.ngay_ban_hanh)
                );
            }
            // Bản trích trước khi đổi chữ Kirin trong số hiệu, trích yếu: đổi ngay, đặt lại tên file KB.
            if let std::borrow::Cow::Owned(so) = la_tinh(&d.so_ky_hieu) {
                d.so_ky_hieu = so;
                let thu_muc = d.kb_path.rsplit_once('/').map_or("", |x| x.0).to_string();
                d.kb_path = format!(
                    "{thu_muc}/{}.md",
                    so_slug(&d.so_ky_hieu, &d.id, d.ngay_ban_hanh)
                );
            }
            if let std::borrow::Cow::Owned(ty) = la_tinh(&d.trich_yeu) {
                d.trich_yeu = ty;
            }
            // Bản trích có thể đã mang nhầm tên của Luật trùng số: nghị quyết Quốc hội luôn lấy lại
            // loại, trích yếu theo nguồn.
            if d.so_ky_hieu.contains("/QH") {
                let a = |k: &str| m.attrs.get(k).map(|v| nfc(v)).unwrap_or_default();
                let (loai, ty) = sua_loai(
                    bo_loai_gia(a("Loại văn bản")),
                    la_tinh(&a("Trích yếu")).into_owned(),
                );
                if loai == "Nghị quyết" && !ty.trim().is_empty() {
                    d.kb_path = format!(
                        "{KB_PART}/{}/{}.md",
                        slugify(&loai),
                        so_slug(&d.so_ky_hieu, &d.id, d.ngay_ban_hanh)
                    );
                    (d.loai, d.trich_yeu) = (loai, ty);
                }
            }
            if d.loai.trim().is_empty() || d.trich_yeu.trim().is_empty() {
                // Bản trích trước khi có bù thuộc tính: bù ngay, chuyển file KB khỏi thư mục "khac".
                let truoc = d.loai.clone();
                let (loai, ty) = bu_thuoc_tinh(
                    std::mem::take(&mut d.loai),
                    std::mem::take(&mut d.trich_yeu),
                    &d.so_ky_hieu,
                    &d.cau_truc,
                );
                (d.loai, d.trich_yeu) = (loai, ty);
                if truoc.trim().is_empty() && !d.loai.is_empty() {
                    d.kb_path = d
                        .kb_path
                        .replacen("/khac/", &format!("/{}/", slugify(&d.loai)), 1);
                }
            }
            docs.push(d);
            continue;
        }
        // Điều ước chưa có toàn văn trên máy (chưa tải, chưa nhận dạng chữ) thì chưa thành văn bản;
        // danh mục và liên kết vẫn ở data/dieu-uoc.json.
        if m.source == crate::dieu_uoc::SOURCE && !has_local_original(store, &m) {
            continue;
        }
        let d = to_van_ban(store, &m).with_context(|| format!("dựng {} {}", m.source, m.id))?;
        if m.source == crate::dieu_uoc::SOURCE && lacks_text(&d) {
            continue;
        }
        docs.push(d);
    }
    for d in docs.iter_mut() {
        dinh_chinh.sua_thuoc_tinh(d);
        let so = sach_so(&d.so_ky_hieu);
        if so != d.so_ky_hieu && dinh_chinh.so(&d.id).is_none() {
            d.so_ky_hieu = so;
            let thu_muc = d.kb_path.rsplit_once('/').map_or("", |x| x.0).to_string();
            d.kb_path = format!(
                "{thu_muc}/{}.md",
                so_slug(&d.so_ky_hieu, &d.id, d.ngay_ban_hanh)
            );
        }
        if hoa_lan_thuong(&d.trich_yeu) {
            d.trich_yeu = d
                .trich_yeu
                .replace('ð', "đ")
                .to_uppercase()
                .replace('Ð', "Đ");
        }
        // Sửa xong chữ "Điêu 158" thì điều dính trong điều trước mới tách ra được; tách xong lại soát tiếp,
        // để lần dựng sau (đọc bản trích đã lưu) không ra khác lần này.
        for _ in 0..6 {
            if !crate::sua_ocr::sua_van_ban(d) {
                break;
            }
            if d.loai != crate::an_le::LOAI && structure::tach_sot(&mut d.cau_truc) {
                structure::tach_cuoi(&mut d.cau_truc);
                d.so_dieu = d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu).count();
            }
        }
        let nguon = d.id.split('-').next().unwrap_or("");
        if matches!(nguon, "congbao" | "vanban" | "vbpl") && structure::va_khoang(&mut d.cau_truc) {
            d.so_dieu = d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu).count();
        }
        crate::noi_cong_bao::go(&mut d.cau_truc);
        crate::quan_he::sua_ngay_hieu_luc(d);
    }
    // Cùng số hiệu từ nhiều nguồn: giữ bản có toàn văn, rồi theo thứ tự Công báo (có Word) >
    // vanban.chinhphu.vn (PDF) > nhập tay. Số hiệu không năm (VBHN) xét kèm năm ban hành.
    let rank = |src: &str| match src {
        "congbao" => 0,
        "vanban" => 1,
        _ => 2,
    };
    let key_so = |d: &VanBan| {
        format!(
            "{}|{}",
            crate::thieu::norm(&d.so_ky_hieu),
            d.ngay_ban_hanh
                .map(|n| n.format("%Y").to_string())
                .unwrap_or_default()
        )
    };
    let rieng = nghi_quyet_trung_so(&docs, key_so);
    let key = |d: &VanBan| {
        let k = key_so(d);
        if rieng.contains(&d.id) {
            k + "|nq"
        } else {
            k
        }
    };
    // Chỉ bỏ bản của nguồn kém ưu tiên hơn; trùng trong cùng một nguồn thì giữ cả (thêm hậu tố bên dưới).
    // Bản không có toàn văn (vd. file Công báo chỉ có trang bìa) luôn xếp sau bản có toàn văn.
    let src_rank = |d: &VanBan| {
        rank(d.id.split('-').next().unwrap_or("")) + if lacks_text(d) { 10 } else { 0 }
    };
    let mut best: HashMap<String, usize> = HashMap::new();
    for d in docs.iter().filter(|d| !d.so_ky_hieu.is_empty()) {
        let e = best.entry(key(d)).or_insert(usize::MAX);
        *e = (*e).min(src_rank(d));
    }
    // Công báo có lúc xếp Luật vào mục "Nghị quyết" với trích yếu sai; nguồn khác ghi là Luật thì
    // lấy loại, trích yếu, đường dẫn của bản Luật. Nghị quyết thật trùng số với Luật đã tách khóa ở trên.
    let luat: HashMap<String, (String, String, String)> = docs
        .iter()
        .filter(|d| d.loai == "Luật" && !d.so_ky_hieu.is_empty())
        .map(|d| {
            (
                key(d),
                (d.loai.clone(), d.trich_yeu.clone(), d.kb_path.clone()),
            )
        })
        .collect();
    docs.retain(|d| {
        d.so_ky_hieu.is_empty() || best.get(&key(d)).is_some_and(|b| *b == src_rank(d))
    });
    for d in docs.iter_mut().filter(|d| d.loai == "Nghị quyết") {
        if let Some((loai, trich_yeu, kb_path)) = luat.get(&key(d)) {
            d.loai = loai.clone();
            d.trich_yeu = trich_yeu.clone();
            d.kb_path = kb_path.clone();
        }
    }
    // Một Luật được Công báo liệt kê hai lần (mục Luật và mục Nghị quyết): giữ bản đầy đủ hơn.
    let mut luat_tot: HashMap<String, (bool, usize, String)> = HashMap::new();
    for d in docs
        .iter()
        .filter(|d| d.loai == "Luật" && !d.so_ky_hieu.is_empty())
    {
        let cand = (!lacks_text(d), d.so_dieu, d.id.clone());
        let e = luat_tot.entry(key(d)).or_insert_with(|| cand.clone());
        if cand > *e {
            *e = cand;
        }
    }
    docs.retain(|d| {
        d.loai != "Luật"
            || d.so_ky_hieu.is_empty()
            || luat_tot.get(&key(d)).is_some_and(|b| b.2 == d.id)
    });
    let trung = ban_trung_vbpl(&docs);
    docs.retain(|d| !trung.contains(&d.id));
    // Trùng số ký hiệu trong cùng loại: văn bản sau thêm hậu tố mã nguồn.
    docs.sort_by(|a, b| a.id.cmp(&b.id));
    let mut used: HashMap<String, usize> = HashMap::new();
    for d in docs.iter_mut() {
        let n = used.entry(d.kb_path.clone()).or_insert(0);
        *n += 1;
        if *n > 1 {
            d.kb_path = d.kb_path.replace(".md", &format!("-{}.md", d.id));
        }
    }
    // Mới ban hành trước.
    docs.sort_by(|a, b| {
        b.ngay_ban_hanh
            .cmp(&a.ngay_ban_hanh)
            .then(a.so_ky_hieu.cmp(&b.so_ky_hieu))
    });

    let as_of = as_of(&manifest);
    let moc = as_of.map(|t| t.with_timezone(&vn_tz()).date_naive());
    let het_tu = crate::quan_he::dien(&mut docs, ngoai, moc);
    crate::vbpl::Bang::doc(&store.root)?.ap_dung(&mut docs, ngoai, moc);
    crate::tinh_trang::soat(&mut docs, &het_tu, moc);
    dinh_chinh.sua_quan_he(&mut docs);
    for d in docs.iter_mut().filter(|d| an_le_het.contains(&d.id)) {
        d.tinh_trang = "het_hieu_luc".into();
    }
    let mut expected = std::collections::HashSet::new();
    for d in &docs {
        write_json(
            &out.root.join("data/van-ban").join(format!("{}.json", d.id)),
            d,
        )?;
        let p = out.root.join(&d.kb_path);
        write_if_changed(&p, render_doc(d).as_bytes())?;
        expected.insert(p);
    }
    remove_stale(out, &expected)?;
    remove_stale_json(out, &meta_ids)?;
    write_index(out, &docs)?;
    write_tong_hop(out, &docs, &manifest, as_of)?;
    write_sources(out, &docs)?;
    write_catalog(out, &docs, as_of)?;
    crate::ngay_doi::ghi(&out.root, &docs, ngay_vn(&Utc::now()))?;
    write_version(out, as_of)?;
    let van_de = crate::kiem::ghi(&out.root, &docs)?;
    let stats = BuildStats {
        goi: None,
        loi: van_de.iter().filter(|v| v.loi).count(),
        canh_bao: van_de.iter().filter(|v| !v.loi).count(),
        docs: docs.len(),
        dieu: docs.iter().map(|d| d.so_dieu).sum(),
        no_text: docs.iter().filter(|d| lacks_text(d)).count(),
    };
    Ok((stats, docs))
}

/// Xóa bộ đệm data/van-ban/<id>.json không thuộc tập này (vd. văn bản đã chuyển sang gói). Giữ
/// bộ đệm của văn bản bị loại khi trùng số hiệu: CI cần chúng để chọn lại đúng bản.
fn remove_stale_json(out: &Store, ids: &std::collections::HashSet<String>) -> Result<()> {
    let dir = out.root.join("data/van-ban");
    if !dir.exists() {
        return Ok(());
    }
    for e in fs::read_dir(&dir)?.filter_map(|e| e.ok()) {
        let n = e.file_name().to_string_lossy().to_string();
        if n.ends_with(".json") && !ids.contains(&n) {
            fs::remove_file(e.path())?;
        }
    }
    Ok(())
}

/// Xóa trang văn bản cũ không còn tương ứng (vd. đổi cách đặt tên).
fn remove_stale(
    store: &Store,
    expected: &std::collections::HashSet<std::path::PathBuf>,
) -> Result<()> {
    let part = store.root.join(KB_PART);
    if !part.exists() {
        return Ok(());
    }
    for e in fs::read_dir(&part)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
    {
        let dir = e.path();
        if dir
            .file_name()
            .is_some_and(|n| n == "topics" || n == "modules")
        {
            continue;
        }
        for f in fs::read_dir(&dir)?.filter_map(|e| e.ok()) {
            let p = f.path();
            if p.extension().is_some_and(|x| x == "md") && !expected.contains(&p) {
                fs::remove_file(&p)?;
            }
        }
    }
    Ok(())
}

/// Văn bản chưa có toàn văn dùng được: không tách được gì, hoặc file nguồn chỉ có trang đầu.
fn lacks_text(d: &VanBan) -> bool {
    d.cau_truc.is_empty()
        || (d.so_dieu == 0
            && d.ghi_chu
                .as_deref()
                .is_some_and(|g| g.contains("không chứa toàn văn")))
}

/// Nghị quyết của Quốc hội mang số trùng với một Luật (hai dãy số riêng từ khóa XII đến nay, vd.
/// 34/2026/QH16 vừa là Luật vừa là nghị quyết). Trả về id các nghị quyết thật; bản Công báo xếp Luật
/// nhầm vào mục "Nghị quyết" thì không có trong tập này.
fn nghi_quyet_trung_so(
    docs: &[VanBan],
    key: impl Fn(&VanBan) -> String,
) -> std::collections::HashSet<String> {
    let mut luat: HashMap<String, Vec<&VanBan>> = HashMap::new();
    for d in docs.iter().filter(|d| d.loai == "Luật") {
        luat.entry(key(d)).or_default().push(d);
    }
    let la_mot = |nq: &VanBan, l: &VanBan| {
        let ty = nq.trich_yeu.trim().to_lowercase();
        // Không xét ngày: Quốc hội thông qua luật và nghị quyết trùng số ngay trong một ngày (57/2026/QH16).
        // Công báo từng ghi sai cả ngày lẫn trích yếu của Luật Đất đai 2024: số điều vẫn khớp.
        ty.starts_with("luật")
            || ty.starts_with("bộ luật")
            || (l.so_dieu >= 20 && nq.so_dieu == l.so_dieu)
    };
    docs.iter()
        .filter(|d| d.loai == "Nghị quyết" && d.so_ky_hieu.contains("/QH"))
        .filter(|d| {
            luat.get(&key(d))
                .is_some_and(|ls| !ls.iter().any(|l| la_mot(d, l)))
        })
        .map(|d| d.id.clone())
        .collect()
}

fn title_of(d: &VanBan) -> String {
    if d.so_ky_hieu.is_empty() {
        format!("{}: {}", d.loai, d.trich_yeu)
    } else {
        format!("{} số {}: {}", d.loai, d.so_ky_hieu, d.trich_yeu)
    }
}

pub fn render_doc(d: &VanBan) -> String {
    let mut s = String::new();
    let opt_date = |x: &Option<NaiveDate>| {
        x.as_ref()
            .map(vn_date)
            .unwrap_or_else(|| "không nêu".into())
    };
    s.push_str("---\n");
    let _ = writeln!(s, "id: {}", d.id);
    let _ = writeln!(s, "so_ky_hieu: {}", yaml_str(&d.so_ky_hieu));
    let _ = writeln!(s, "loai: {}", yaml_str(&d.loai));
    let _ = writeln!(s, "co_quan: {}", yaml_str(&d.co_quan));
    if let Some(x) = d.ngay_ban_hanh {
        let _ = writeln!(s, "ngay_ban_hanh: {x}");
    }
    if let Some(x) = d.ngay_hieu_luc {
        let _ = writeln!(s, "ngay_hieu_luc: {x}");
    }
    let _ = writeln!(s, "nguon: {}", d.nguon.url);
    let _ = writeln!(s, "fetched_at: {}", d.nguon.fetched_at.to_rfc3339());
    if !d.linh_vuc.is_empty() {
        let _ = writeln!(
            s,
            "linh_vuc: [{}]",
            d.linh_vuc
                .iter()
                .map(|x| yaml_str(x))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if !d.tinh_trang.is_empty() {
        let _ = writeln!(s, "tinh_trang: {}", d.tinh_trang);
    }
    s.push_str("---\n\n");
    let _ = writeln!(s, "# {}\n", title_of(d));
    s.push_str("| Thuộc tính | Giá trị |\n|---|---|\n");
    let rows = [
        ("Loại văn bản", d.loai.clone()),
        ("Số, ký hiệu", d.so_ky_hieu.clone()),
        ("Cơ quan ban hành", d.co_quan.clone()),
        ("Ngày ban hành", opt_date(&d.ngay_ban_hanh)),
        ("Ngày hiệu lực", opt_date(&d.ngay_hieu_luc)),
        (
            "Người ký",
            if d.nguoi_ky.is_empty() {
                "không nêu".into()
            } else {
                d.nguoi_ky.clone()
            },
        ),
        ("Trích yếu", d.trich_yeu.clone()),
        (
            "Lĩnh vực (tự phân loại)",
            if d.linh_vuc.is_empty() {
                "chưa phân loại".into()
            } else {
                d.linh_vuc.join("; ")
            },
        ),
        (
            "Tình trạng (theo dữ liệu trong kho)",
            crate::quan_he::nhan_tinh_trang(&d.tinh_trang).to_string(),
        ),
    ];
    for (k, v) in rows {
        let _ = writeln!(s, "| {k} | {} |", md_escape_cell(&v));
    }
    if let Some(h) = &d.hieu_luc_vbpl {
        let tu = h
            .het_tu
            .map(|t| format!(" từ {}", vn_date(&t)))
            .unwrap_or_default();
        let _ = writeln!(
            s,
            "| Tình trạng trên vbpl.vn (bản chụp {}) | {}{tu}{} |",
            vn_date(&h.ngay_chup),
            h.nhan(),
            h.trai_voi
                .as_ref()
                .map(|s| format!(
                    "; kho không theo vì {s} còn {} văn bản này sau ngày đó",
                    if s.contains("VBHN") {
                        "hợp nhất"
                    } else {
                        "sửa đổi"
                    }
                ))
                .unwrap_or_default()
        );
    }
    s.push('\n');
    if !d.quan_he.is_empty() || !d.bi_tac_dong.is_empty() {
        s.push_str("## Văn bản liên quan\n\n");
        s.push_str("Tự nhận từ trích yếu và điều hiệu lực thi hành; đối chiếu văn bản gốc trước khi dùng.\n\n");
        let dong = |s: &mut String, nhan: &str, q: &crate::quan_he::QuanHe| {
            let ten = if q.so_ky_hieu.is_empty() {
                q.id.clone().unwrap_or_default()
            } else {
                q.so_ky_hieu.clone()
            };
            let ghi = if q.id.is_none() {
                " (kho chưa có)"
            } else {
                ""
            };
            let _ = writeln!(s, "- {nhan}: {ten}{ghi}");
        };
        for q in &d.quan_he {
            dong(&mut s, crate::quan_he::nhan(&q.loai).0, q);
        }
        for q in &d.bi_tac_dong {
            dong(&mut s, crate::quan_he::nhan(&q.loai).1, q);
        }
        s.push('\n');
    }
    s.push_str("## Nguồn\n\n");
    if !d.id.starts_with("congbao-") {
        let _ = writeln!(s, "- Nguồn: {}", d.nguon.ten);
    }
    let _ = writeln!(
        s,
        "- Trang văn bản: <{}> (tải lúc {})",
        d.nguon.url,
        vn_datetime(&d.nguon.fetched_at)
    );
    if let (Some(t), Some(u)) = (&d.nguon.cong_bao, &d.nguon.cong_bao_url) {
        let t = iso_dates_to_vn(t);
        let _ = writeln!(s, "- Đăng trên: [{t}]({u})");
    }
    for f in &d.nguon.files {
        match (&f.path, &f.sha256) {
            (Some(p), Some(h)) => {
                let _ = writeln!(s, "- Bản gốc `{}`: lưu tại `{p}`, sha256 `{h}`", f.name);
            }
            _ => {
                let _ = writeln!(s, "- Bản gốc `{}`: chưa lưu, tải tại nguồn", f.name);
            }
        }
    }
    if d.ghi_chu.is_none() {
        s.push_str("- Ghi chú: nội dung dưới đây trích tự động từ bản .docx của nguồn; khi cần căn cứ pháp lý, đối chiếu bản gốc.\n\n");
    } else {
        s.push_str("- Ghi chú: nội dung dưới đây trích tự động từ file gốc của nguồn; khi cần căn cứ pháp lý, đối chiếu bản gốc.\n\n");
    }
    if let Some(g) = &d.ghi_chu {
        let _ = writeln!(s, "> {g}\n");
    }
    let dieu: Vec<&Node> = d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu).collect();
    if dieu.len() > 3 {
        s.push_str("## Mục lục\n\n");
        for n in &d.cau_truc {
            match n.kind {
                Kind::Phan | Kind::Chuong | Kind::Muc | Kind::PhuLuc => {
                    let _ = writeln!(s, "- **{}**", n.heading());
                }
                Kind::Dieu => {
                    let _ = writeln!(s, "  - {}", n.heading());
                }
                _ => {}
            }
        }
        s.push('\n');
    }
    if !d.cau_truc.is_empty() {
        s.push_str("## Toàn văn\n\n");
    }
    for n in &d.cau_truc {
        let h = match n.kind {
            Kind::Phan | Kind::Chuong | Kind::MoDau | Kind::Cuoi | Kind::PhuLuc => "###",
            Kind::Muc => "####",
            Kind::Dieu => "#####",
        };
        let _ = writeln!(s, "{h} {}\n", n.heading());
        if n.kind == Kind::Dieu && !n.vi_tri.is_empty() {
            let _ = writeln!(s, "_{} · {}_\n", d.so_ky_hieu, n.vi_tri);
        }
        let mut in_table = false;
        for line in &n.noi_dung {
            let is_row = line.starts_with("| ");
            if is_row && !in_table {
                let cols = line.matches(" | ").count() + 1;
                // Bảng Markdown cần dòng tiêu đề: dùng hàng đầu làm tiêu đề.
                let _ = writeln!(s, "{line}");
                let _ = writeln!(s, "|{}", "---|".repeat(cols));
                in_table = true;
                continue;
            }
            if !is_row && in_table {
                s.push('\n');
                in_table = false;
            }
            if is_row {
                let _ = writeln!(s, "{line}");
            } else {
                // Tránh dòng bắt đầu bằng ký tự Markdown đặc biệt bị hiểu nhầm.
                let safe = if line.starts_with('#') || line.starts_with('>') {
                    format!("\\{line}")
                } else {
                    line.clone()
                };
                let _ = writeln!(s, "{safe}\n");
            }
        }
        if in_table {
            s.push('\n');
        }
    }
    while s.ends_with("\n\n") {
        s.pop();
    }
    s
}

fn rel_from_part(d: &VanBan) -> String {
    d.kb_path
        .trim_start_matches(&format!("{KB_PART}/"))
        .to_string()
}

fn write_index(store: &Store, docs: &[VanBan]) -> Result<()> {
    let mut by_loai: BTreeMap<String, Vec<&VanBan>> = BTreeMap::new();
    for d in docs {
        by_loai.entry(d.loai.clone()).or_default().push(d);
    }
    let mut s = String::from(
        "# Mục lục văn bản\n\n_Trang sinh tự động bởi `luat build`; không sửa tay._\n\n",
    );
    s.push_str("| Loại | Số văn bản |\n|---|---|\n");
    for (loai, v) in &by_loai {
        let _ = writeln!(s, "| [{loai}](#{}) | {} |", slugify(loai), v.len());
    }
    for (loai, v) in &by_loai {
        let _ = writeln!(s, "\n## {loai}\n");
        s.push_str(
            "| Số, ký hiệu | Ban hành | Hiệu lực | Cơ quan | Trích yếu |\n|---|---|---|---|---|\n",
        );
        for d in v {
            let _ = writeln!(
                s,
                "| [{}]({}) | {} | {} | {} | {} |",
                md_escape_cell(if d.so_ky_hieu.is_empty() {
                    &d.id
                } else {
                    &d.so_ky_hieu
                }),
                rel_from_part(d),
                d.ngay_ban_hanh.as_ref().map(vn_date).unwrap_or_default(),
                d.ngay_hieu_luc.as_ref().map(vn_date).unwrap_or_default(),
                md_escape_cell(&d.co_quan),
                md_escape_cell(&d.trich_yeu),
            );
        }
    }
    write_if_changed(&store.root.join(KB_PART).join("INDEX.md"), s.as_bytes())
}

fn write_tong_hop(
    store: &Store,
    docs: &[VanBan],
    manifest: &Manifest,
    as_of: Option<DateTime<Utc>>,
) -> Result<()> {
    let mut s = String::from(
        "# Tổng hợp kho văn bản\n\n_Trang sinh tự động bởi `luat build`; không sửa tay._\n\n",
    );
    match as_of {
        Some(t) => {
            let _ = writeln!(
                s,
                "**Dữ liệu tổng hợp đến ngày {}.**\n",
                vn_datetime(&t).split(' ').next().unwrap_or("")
            );
            let _ = writeln!(s, "Nghĩa là: các loại văn bản liệt kê dưới đây đã được đối chiếu với nguồn lúc {}; văn bản đăng sau thời điểm này chưa có trong kho.\n", vn_datetime(&t));
        }
        None => s.push_str("**Chưa có loại văn bản nào được thu đủ; kho đang ở dạng thử.**\n\n"),
    }
    if let Some(newest) = docs.iter().filter_map(|d| d.ngay_ban_hanh).max() {
        let _ = writeln!(
            s,
            "- Văn bản ban hành gần nhất trong kho: {}",
            vn_date(&newest)
        );
    }
    if let Some(oldest) = docs.iter().filter_map(|d| d.ngay_ban_hanh).min() {
        let _ = writeln!(
            s,
            "- Văn bản ban hành sớm nhất trong kho: {}",
            vn_date(&oldest)
        );
    }
    let _ = writeln!(s, "- Tổng số văn bản: {}", fmt_num(docs.len()));
    let _ = writeln!(
        s,
        "- Tổng số điều đã tách: {}",
        fmt_num(docs.iter().map(|d| d.so_dieu).sum())
    );
    let no_text = docs.iter().filter(|d| lacks_text(d)).count();
    if no_text > 0 {
        let _ = writeln!(
            s,
            "- Văn bản chưa có toàn văn (chỉ có thuộc tính + nguồn): {}",
            fmt_num(no_text)
        );
    }
    s.push_str("\n## Trạng thái theo nguồn và loại\n\n| Nguồn | Loại | Đã thu đủ tới | Lần chạy gần nhất | Số văn bản |\n|---|---|---|---|---|\n");
    for (src, m) in &manifest.sources {
        for st in m.values() {
            let n = docs
                .iter()
                .filter(|d| d.loai.to_lowercase() == st.ten.to_lowercase())
                .filter(|d| {
                    st.filter
                        .as_ref()
                        .is_none_or(|f| d.nguon.url.contains(f.as_str()))
                })
                .count();
            let ten = match &st.filter {
                Some(f) => format!("{} (chỉ `{f}`)", st.ten),
                None => st.ten.clone(),
            };
            let _ = writeln!(
                s,
                "| {src} | {} | {} | {} | {} |",
                ten,
                st.checked_at
                    .as_ref()
                    .map(vn_datetime)
                    .unwrap_or_else(|| "chưa đủ".into()),
                st.last_run.as_ref().map(vn_datetime).unwrap_or_default(),
                n
            );
        }
    }
    s.push_str("\n## Nguồn dữ liệu\n\n- Công báo nước CHXHCN Việt Nam: <https://congbao.chinhphu.vn> (văn bản đăng công báo, kèm bản .docx/.pdf).\n- Hệ thống văn bản Chính phủ: <https://vanban.chinhphu.vn> (bổ sung luật Công báo không có; file PDF, bản scan được nhận dạng chữ bằng OCR).\n- Cơ sở dữ liệu quốc gia về pháp luật (vbpl.vn), qua bản sao công khai `th1nhng0/vietnamese-legal-documents` trên Hugging Face (CC BY 4.0): tình trạng hiệu lực và toàn văn của văn bản hai nguồn trên không có.\n- Trang tin điện tử về án lệ, Tòa án nhân dân tối cao: <https://anle.toaan.gov.vn>.\n- Cơ sở dữ liệu Điều ước quốc tế, Bộ Ngoại giao: <https://treaty.mofa.gov.vn> (danh mục ở [dieu-uoc/INDEX.md](dieu-uoc/INDEX.md)).\n- Bản gốc lưu trong `raw/`, mỗi văn bản có `meta.json` ghi URL, thời điểm tải và sha256.\n");
    write_if_changed(&store.root.join(KB_PART).join("TONG-HOP.md"), s.as_bytes())
}

fn write_sources(store: &Store, docs: &[VanBan]) -> Result<()> {
    let mut s = String::from("# Nguồn của từng văn bản\n\n_Trang sinh tự động bởi `luat build`; không sửa tay._\n\n| Văn bản | URL nguồn | Tải lúc (UTC) | sha256 trang |\n|---|---|---|---|\n");
    let mut v: Vec<&VanBan> = docs.iter().collect();
    v.sort_by(|a, b| a.id.cmp(&b.id));
    for d in v {
        let _ = writeln!(
            s,
            "| [{}]({}) | <{}> | {} | `{}` |",
            md_escape_cell(&format!("{} {}", d.loai, d.so_ky_hieu)),
            rel_from_part(d),
            d.nguon.url,
            d.nguon.fetched_at.format("%Y-%m-%d %H:%M:%S"),
            &d.nguon.page_sha256[..16.min(d.nguon.page_sha256.len())]
        );
    }
    write_if_changed(&store.root.join(KB_PART).join("_sources.md"), s.as_bytes())
}

/// Danh mục gọn cho web / công cụ khác: không kèm toàn văn.
fn write_catalog(store: &Store, docs: &[VanBan], as_of: Option<DateTime<Utc>>) -> Result<()> {
    #[derive(Serialize)]
    struct Item<'a> {
        id: &'a str,
        so_ky_hieu: &'a str,
        loai: &'a str,
        co_quan: &'a str,
        ngay_ban_hanh: Option<NaiveDate>,
        ngay_hieu_luc: Option<NaiveDate>,
        trich_yeu: &'a str,
        so_dieu: usize,
        kb_path: &'a str,
        nguon: &'a str,
        nguon_ten: &'a str,
        #[serde(skip_serializing_if = "<[String]>::is_empty")]
        linh_vuc: &'a [String],
        #[serde(skip_serializing_if = "str::is_empty")]
        tinh_trang: &'a str,
    }
    #[derive(Serialize)]
    struct Catalog<'a> {
        tong_hop_den: Option<DateTime<Utc>>,
        so_van_ban: usize,
        van_ban: Vec<Item<'a>>,
    }
    let c = Catalog {
        tong_hop_den: as_of,
        so_van_ban: docs.len(),
        van_ban: docs
            .iter()
            .map(|d| Item {
                id: &d.id,
                so_ky_hieu: &d.so_ky_hieu,
                loai: &d.loai,
                co_quan: &d.co_quan,
                ngay_ban_hanh: d.ngay_ban_hanh,
                ngay_hieu_luc: d.ngay_hieu_luc,
                trich_yeu: &d.trich_yeu,
                so_dieu: d.so_dieu,
                kb_path: &d.kb_path,
                nguon: &d.nguon.url,
                nguon_ten: &d.nguon.ten,
                linh_vuc: &d.linh_vuc,
                tinh_trang: &d.tinh_trang,
            })
            .collect(),
    };
    write_json(&store.root.join("data/catalog.json"), &c)
}

/// kb/VERSION theo dạng của gói kb: YYYY.MM.DD-NN. Giữ nguyên nếu ngày không đổi.
fn write_version(store: &Store, as_of: Option<DateTime<Utc>>) -> Result<()> {
    let p = store.root.join("kb/VERSION");
    let day = as_of
        .unwrap_or_else(Utc::now)
        .with_timezone(&vn_tz())
        .format("%Y.%m.%d")
        .to_string();
    let old = fs::read_to_string(&p).unwrap_or_default();
    if old.trim().starts_with(&day) {
        return Ok(());
    }
    write_if_changed(&p, format!("{day}-01\n").as_bytes())
}

/// "Công báo số 519 ngày 2026-09-22" -> "... ngày 22/09/2026".
fn iso_dates_to_vn(s: &str) -> String {
    let re = regex::Regex::new(r"(\d{4})-(\d{2})-(\d{2})").unwrap();
    re.replace_all(s, "$3/$2/$1").into_owned()
}

pub fn fmt_num(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    #[test]
    fn lenh_qua_han_bi_dung() {
        use std::time::Duration;
        let t0 = std::time::Instant::now();
        let st = super::chay_co_han(
            std::process::Command::new("sh").args(["-c", "sleep 30 & wait"]),
            Duration::from_millis(400),
        )
        .unwrap();
        assert!(st.is_none());
        assert!(t0.elapsed() < Duration::from_secs(5));
        let st = super::chay_co_han(
            std::process::Command::new("sh").args(["-c", "exit 0"]),
            Duration::from_secs(5),
        )
        .unwrap();
        assert!(st.is_some_and(|s| s.success()));
    }

    #[test]
    fn doc_so_cong_bao() {
        let k = super::so_cong_bao;
        assert_eq!(k("2019_1001 + 1002_54-2019-QH14.doc"), Some((2019, 1001)));
        assert!(k("2019_999 + 1000_a.doc") < k("2019_1001 + 1002_a.doc"));
        assert_eq!(k("94_2016_NĐ-CP(15109).pdf"), None);
        assert_eq!(k("noi-dung.html"), None);
    }

    #[test]
    fn so_hieu_go_thua() {
        for (a, b) in [
            ("Luật số: 118/2025/QH15", "118/2025/QH15"),
            ("Thông tư 44/2024/TT-BYT", "44/2024/TT-BYT"),
            ("Thông tư 28/2023/TT-BYT của Bộ Y tế", "28/2023/TT-BYT"),
            ("Số hiệu:17/LCT", "17/LCT"),
            ("134/2010/ TT-BTC", "134/2010/TT-BTC"),
            ("22/2023/NĐ-CP (1)", "22/2023/NĐ-CP"),
            ("07 TC/TT", "07 TC/TT"),
            ("Không số", "Không số"),
        ] {
            assert_eq!(super::sach_so(a), b);
        }
        assert!(super::hoa_lan_thuong("HƯớNG DẫN CHế Độ THU"));
        assert!(!super::hoa_lan_thuong("Hướng dẫn công tác của UBND, HĐND"));
    }

    #[test]
    fn ban_vbpl_trung_so_ngay() {
        let vb = |id: &str, so: &str, ty: &str, chu: &str| -> super::VanBan {
            serde_json::from_value(serde_json::json!({
                "id": id, "so_ky_hieu": so, "loai": "Thông tư", "co_quan": "Bộ Tài chính",
                "ngay_ban_hanh": "1994-01-04", "trich_yeu": ty, "kb_path": "", "so_dieu": 0,
                "cau_truc": [{"kind": "mo_dau", "noi_dung": [chu]}],
                "nguon": {"ten": "", "url": "", "fetched_at": "2026-12-01T00:00:00Z",
                          "page_sha256": "", "files": []}
            }))
            .unwrap()
        };
        let docs = [
            vb(
                "vbpl-1",
                "01 TC/HCVX",
                "Quy định chế độ quản lý tài chính",
                "một hai ba bốn năm",
            ),
            vb(
                "vbpl-2",
                "01-TC-HCVX",
                "QUY ĐỊNH CHẾ ĐỘ QUẢN LÝ TÀI CHÍNH",
                "một hai ba bốn năm sáu",
            ),
            vb(
                "vbpl-3",
                "01 TC/HCVX",
                "Hướng dẫn nộp thuế nông nghiệp",
                "bốn năm",
            ),
            vb(
                "vbpl-4",
                "02 TC/HCVX",
                "Quy định chế độ quản lý tài chính",
                "sáu",
            ),
        ];
        let bo: Vec<_> = super::ban_trung_vbpl(&docs).into_iter().collect();
        assert_eq!(bo, ["vbpl-2"]);
    }

    #[test]
    fn nghi_quyet_trung_so_voi_luat() {
        let vb = |id: &str, loai: &str, ngay: &str, ty: &str, so_dieu: usize| -> super::VanBan {
            serde_json::from_value(serde_json::json!({
                "id": id, "so_ky_hieu": "34/2026/QH16", "loai": loai, "co_quan": "Quốc hội",
                "ngay_ban_hanh": ngay, "trich_yeu": ty, "kb_path": "", "so_dieu": so_dieu,
                "cau_truc": [],
                "nguon": {"ten": "", "url": "", "fetched_at": "2026-12-01T00:00:00Z",
                          "page_sha256": "", "files": []}
            }))
            .unwrap()
        };
        let docs = [
            vb("luat", "Luật", "2026-11-20", "Luật sửa đổi Luật Đầu tư", 40),
            vb(
                "nq",
                "Nghị quyết",
                "2026-08-24",
                "Về công tác phòng, chống tội phạm",
                8,
            ),
            vb(
                "nq-cung-ngay",
                "Nghị quyết",
                "2026-11-20",
                "Về chủ trương đầu tư đường bộ cao tốc",
                4,
            ),
            vb(
                "nham-muc",
                "Nghị quyết",
                "2026-11-20",
                "luật sửa đổi Luật Đầu tư",
                40,
            ),
            vb(
                "sai-ngay",
                "Nghị quyết",
                "2026-07-31",
                "quy định kỹ thuật",
                40,
            ),
        ];
        let r = super::nghi_quyet_trung_so(&docs, |d| d.so_ky_hieu.clone());
        let mut r: Vec<_> = r.into_iter().collect();
        r.sort();
        assert_eq!(r, ["nq", "nq-cung-ngay"]);
    }

    #[test]
    fn loai_tu_so_ky_hieu() {
        assert_eq!(super::loai_theo_so("127/2013/NĐ-CP"), Some("Nghị định"));
        assert_eq!(super::loai_theo_so("141/2011/TT-BTC"), Some("Thông tư"));
        assert_eq!(super::loai_theo_so("31/NQ-CP"), Some("Nghị quyết"));
        assert_eq!(super::loai_theo_so("19/2011/QĐ-TTg"), Some("Quyết định"));
        assert_eq!(super::loai_theo_so("1605/TTg-KGVX"), Some("Công văn"));
        assert_eq!(super::loai_theo_so("45/2013/QH13"), None);
        assert_eq!(
            super::loai_quoc_hoi("40/2026/QH16", "Luật Xử lý vi phạm hành chính"),
            Some("Luật")
        );
        assert_eq!(
            super::loai_quoc_hoi("55/2026/QH16", "Nghị quyết về kế hoạch"),
            None
        );
        assert_eq!(super::loai_quoc_hoi("12/2026/NĐ-CP", "Luật ..."), None);
        assert_eq!(super::bo_loai_gia("Chưa được phân loại".into()), "");
        assert_eq!(super::bo_loai_gia("Qui phạm pháp luật".into()), "");
        assert_eq!(super::bo_loai_gia("Nghị định".into()), "Nghị định");
    }

    use super::*;

    #[test]
    fn pdf_lines_join() {
        let t = "LUẬT\nĐẤT ĐAI\n\nĐiều 1. Phạm vi điều\nchỉnh\n1. Luật này quy định\nvề đất.\n12\n2. Khoản hai.\n";
        assert_eq!(
            join_pdf_lines(t),
            vec![
                "LUẬT ĐẤT ĐAI",
                "Điều 1. Phạm vi điều chỉnh",
                "1. Luật này quy định về đất.",
                "2. Khoản hai."
            ]
        );
    }

    #[test]
    fn helpers() {
        assert_eq!(slugify("24/2026/QH16"), "24-2026-qh16");
        assert_eq!(slugify("Văn bản hợp nhất"), "van-ban-hop-nhat");
        assert_eq!(slugify("Nghị định"), "nghi-dinh");
        assert_eq!(fmt_num(1234567), "1.234.567");
        assert_eq!(
            parse_date("24/08/2026"),
            NaiveDate::from_ymd_opt(2026, 8, 24)
        );
    }
}
