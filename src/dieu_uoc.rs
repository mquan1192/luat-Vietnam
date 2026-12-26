//! Danh mục điều ước quốc tế từ Cơ sở dữ liệu Điều ước quốc tế, Bộ Ngoại giao
//! (treaty.mofa.gov.vn): thuộc tính và liên kết ở `data/dieu-uoc.json`, trang KB ở `kb/luat/dieu-uoc/`.
//! `--tai` lấy thêm toàn văn vào `raw/dieuuoc/`; bản đã trích nằm trong gói `goi/`.

use crate::docx::Block;
use crate::http::{Fetcher, KhongCon};
use crate::store::{sha256_hex, write_if_changed, FileRef, Manifest, RawMeta, Store};
use crate::structure::{Kind, Node};
use anyhow::{bail, Context, Result};
use regex::Regex;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read as _;
use std::sync::LazyLock;
use std::time::Duration;

const BASE: &str = "https://treaty.mofa.gov.vn";
pub const FILE: &str = "data/dieu-uoc.json";
/// Danh sách viết tay: file cho điều ước mà nguồn không có file (chỉ ghi `ma`), và công ước nguồn
/// chưa liệt kê (mã `BS-...`, ngày tham gia đối chiếu với UN Treaty Collection).
pub const FILE_BO_SUNG: &str = "data/dieu-uoc-bo-sung.json";
pub const KB_DIR: &str = "kb/luat/dieu-uoc";
/// (khóa, đường dẫn trên nguồn, tên hiển thị)
const NHOM: [(&str, &str, &str); 2] = [
    ("da_phuong", "dieu-uoc-da-phuong", "Điều ước đa phương"),
    (
        "song_phuong",
        "dieu-uoc-song-phuong",
        "Điều ước song phương",
    ),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TepTin {
    pub ten: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DieuUoc {
    pub ma: String,
    pub nhom: String,
    pub ten: String,
    /// yyyy-mm-dd, rỗng nếu nguồn không ghi.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ngay_ky: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ngay_hieu_luc: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub danh_nghia: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tinh_trang: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub co_quan: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ben_ky: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<TepTin>,
    /// Nơi đăng file khi không phải Bộ Ngoại giao (chỉ có ở danh sách bổ sung).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub nguon_file: String,
    /// Ghi chú về bản dịch (chỉ có ở danh sách bổ sung).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ban_dich: String,
    /// Lớp chữ trong PDF của nguồn đọc sai nhiều: bỏ qua, nhận dạng lại cả file.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nhan_dang_lai: bool,
}

/// Nguồn trong `raw/dieuuoc/<mã>/`: toàn văn điều ước, dựng thành văn bản trong gói `goi/`.
pub const SOURCE: &str = "dieuuoc";
/// Thuộc tính trong `meta.json` của file phải nhận dạng lại dù có lớp chữ.
pub const NHAN_DANG_LAI: &str = "Nhận dạng lại";
pub const LOAI: &str = "Điều ước quốc tế";
const TEN_NGUON: &str = "Cơ sở dữ liệu Điều ước quốc tế, Bộ Ngoại giao (treaty.mofa.gov.vn)";

/// (chủ đề, có thuộc nhóm lấy toàn văn trước không, mẫu tìm trong tên viết thường). Xét theo thứ tự.
const CHU_DE: [(&str, bool, &str); 15] = [
    (
        "Thuế",
        true,
        r"thuế hai lần|trốn (lậu )?thuế|đánh thuế|hành chính thuế|hiệp định thuế|xói mòn cơ sở",
    ),
    (
        "Tương trợ tư pháp, dẫn độ",
        true,
        r"tương trợ|dẫn độ|chuyển giao người|tống đạt|thu thập chứng cứ|phán quyết|trọng tài|tư pháp và pháp lý",
    ),
    (
        "Lao động, bảo hiểm xã hội",
        true,
        r"lao động|bảo hiểm xã hội|việc làm|thương lượng tập thể|di chuyển thể nhân|công ước số \d+",
    ),
    (
        "Sở hữu trí tuệ",
        true,
        r"sở hữu (trí tuệ|công nghiệp)|sáng chế|nhãn hiệu|kiểu dáng|quyền tác giả|bản quyền|giống cây trồng|bản ghi âm|cuộc biểu diễn",
    ),
    (
        "Quyền con người",
        true,
        r"quyền trẻ em|quyền của (người|trẻ)|các quyền|tra tấn|người khuyết tật|phụ nữ|phân biệt|con nuôi|buôn bán (người|trẻ em)",
    ),
    (
        "Biển, biên giới, lãnh thổ",
        true,
        r"biên giới|phân định|vùng đánh cá|luật biển|thềm lục địa|vùng nước|cướp biển|cửa khẩu",
    ),
    ("Đầu tư", true, r"đầu tư"),
    (
        "Thương mại",
        true,
        r"thương mại|đối tác (kinh tế|toàn diện)|hợp tác kinh tế toàn diện|mua bán hàng hóa|hải quan|thuế quan|xuất xứ",
    ),
    (
        "Thị thực, lãnh sự",
        true,
        r"thị thực|lãnh sự|hộ chiếu|nhập cảnh|cư trú|hợp pháp hóa",
    ),
    (
        "Vay, viện trợ, hỗ trợ phát triển",
        false,
        r"\bvay\b|viện trợ|tín dụng|tài trợ|không hoàn lại|khoản vay|\boda\b|hợp tác phát triển|\bdự án\b",
    ),
    (
        "Giao thông, bưu chính, viễn thông",
        false,
        r"hàng không|vận tải|vận chuyển|hàng hải|đường (bộ|sắt)|bưu chính|viễn thông|quá cảnh|cảng",
    ),
    (
        "Môi trường, nông nghiệp, y tế",
        false,
        r"môi trường|khí hậu|đa dạng sinh học|chất thải|ô nhiễm|nông nghiệp|thú y|kiểm dịch|thủy sản|y tế|sức khỏe|lương thực",
    ),
    (
        "An ninh, quốc phòng, phòng chống tội phạm",
        false,
        r"tội phạm|khủng bố|quốc phòng|an ninh|ma túy|vũ khí|hạt nhân",
    ),
    (
        "Văn hóa, giáo dục, khoa học",
        false,
        r"văn hóa|giáo dục|khoa học|công nghệ|đào tạo|du lịch|thể thao|đại học",
    ),
    ("Khác", false, ""),
];

fn chu_de_cua(ten: &str) -> &'static (&'static str, bool, &'static str) {
    static RE: LazyLock<Vec<Regex>> =
        LazyLock::new(|| CHU_DE.iter().map(|c| Regex::new(c.2).unwrap()).collect());
    let t = crate::build::nfc(ten).to_lowercase();
    // Nguồn viết lẫn hai kiểu đặt dấu (hoá/hóa, thuỷ/thủy).
    let t = t
        .replace("oá", "óa")
        .replace("uỷ", "ủy")
        .replace("oả", "ỏa");
    let i = RE
        .iter()
        .position(|r| r.is_match(&t))
        .unwrap_or(CHU_DE.len() - 1);
    &CHU_DE[i]
}

/// Chủ đề của điều ước, đoán theo tên.
pub fn chu_de(ten: &str) -> &'static str {
    chu_de_cua(ten).0
}

/// Tên các chủ đề, theo thứ tự hiển thị.
pub fn ten_chu_de() -> impl Iterator<Item = &'static str> {
    CHU_DE.iter().map(|c| c.0)
}

impl DieuUoc {
    /// Thuộc nhóm lấy toàn văn trước: điều ước đa phương, và song phương trong các chủ đề hay tra.
    pub fn uu_tien(&self) -> bool {
        self.nhom == "da_phuong" || chu_de_cua(&self.ten).1
    }
}

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ngay_iso(s: &str) -> String {
    let p: Vec<&str> = s.trim().split('/').collect();
    match p[..] {
        [d, m, y] if y.len() == 4 => format!("{y}-{m:0>2}-{d:0>2}"),
        _ => String::new(),
    }
}

/// Một trang danh sách; mỗi điều ước mở đầu bằng "Mã hồ sơ: ..." và kết thúc ở đường kẻ `<hr>`.
pub fn parse_list(html: &str, nhom: &str) -> Vec<DieuUoc> {
    static MA: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?s)Mã hồ sơ:\s*<a href="([^"]+)"[^>]*>\s*([^<]+?)\s*</a>"#).unwrap()
    });
    let html = crate::build::nfc(html);
    // Nguồn viết chữ có dấu dạng &#xNN; ở vài chỗ: giải mã nhãn trước khi tìm.
    let html = giai_ma(&html);
    let vt: Vec<_> = MA.captures_iter(&html).collect();
    let mut out = Vec::new();
    for (i, c) in vt.iter().enumerate() {
        let tu = c.get(0).unwrap().end();
        let den = vt
            .get(i + 1)
            .map_or(html.len(), |n| n.get(0).unwrap().start());
        let khuc = Html::parse_fragment(&html[tu..den]);
        let sel = |s: &str| Selector::parse(s).unwrap();
        let ten = khuc
            .select(&sel("p.lead"))
            .next()
            .map(|e| gon(&e.text().collect::<String>()))
            .unwrap_or_default();
        if ten.is_empty() {
            continue;
        }
        let mut d = DieuUoc {
            ma: c[2].to_string(),
            nhom: nhom.into(),
            ten,
            url: format!("{BASE}{}", &c[1]),
            ..Default::default()
        };
        let nhan = sel("span.fst-italic");
        let tri = sel("span.fw-bold");
        for o in khuc.select(&sel("div.row > div")) {
            let Some(n) = o.select(&nhan).next() else {
                continue;
            };
            let n = gon(&n.text().collect::<String>());
            let v = o
                .select(&tri)
                .next()
                .map(|e| gon(&e.text().collect::<String>()))
                .unwrap_or_default();
            match n.trim_end_matches(':') {
                "Ngày ký" => d.ngay_ky = ngay_iso(&v),
                "Ngày hiệu lực" => d.ngay_hieu_luc = ngay_iso(&v),
                "Danh nghĩa" => d.danh_nghia = v,
                "Tình trạng hiệu lực" => d.tinh_trang = v,
                "Cơ quan đề xuất" => d.co_quan = v,
                "Bên ký" | "Nước ký" | "Đối tác" | "Bên ký kết" => d.ben_ky = v,
                "Văn bản điều ước" => {
                    d.files = o
                        .select(&sel("a[href]"))
                        .map(|a| TepTin {
                            ten: gon(&a.text().collect::<String>()),
                            url: a.value().attr("href").unwrap_or("").to_string(),
                        })
                        .collect()
                }
                _ => {}
            }
        }
        out.push(d);
    }
    out
}

/// Đổi `&#xNN;`, `&#NN;` thành chữ (trừ các ký tự có nghĩa trong HTML).
fn giai_ma(s: &str) -> String {
    static RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"&#(?:x([0-9A-Fa-f]+)|(\d+));").unwrap());
    RE.replace_all(s, |c: &regex::Captures| {
        let n = c
            .get(1)
            .and_then(|h| u32::from_str_radix(h.as_str(), 16).ok())
            .or_else(|| c.get(2).and_then(|d| d.as_str().parse().ok()));
        match n.and_then(char::from_u32) {
            Some(ch) if !matches!(ch, '<' | '>' | '&' | '"' | '\'') => ch.to_string(),
            _ => c[0].to_string(),
        }
    })
    .into_owned()
}

fn trang_cuoi(html: &str) -> u32 {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[?&;]page=(\d+)").unwrap());
    RE.captures_iter(html)
        .filter_map(|c| c[1].parse().ok())
        .max()
        .unwrap_or(0)
}

fn doc_goc(root: &std::path::Path) -> Vec<DieuUoc> {
    std::fs::read(root.join(FILE))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Danh mục của nguồn, đã ghép danh sách bổ sung.
pub fn doc(root: &std::path::Path) -> Result<Vec<DieuUoc>> {
    #[derive(Deserialize)]
    struct BoSung {
        ma: String,
        files: Vec<TepTin>,
        nguon_file: String,
        ban_dich: String,
        #[serde(default)]
        nhan_dang_lai: bool,
        #[serde(flatten)]
        con_lai: serde_json::Map<String, serde_json::Value>,
    }
    let mut ds = doc_goc(root);
    let p = root.join(FILE_BO_SUNG);
    if !p.exists() {
        return Ok(ds);
    }
    let bs: Vec<BoSung> = serde_json::from_slice(&std::fs::read(&p)?)
        .with_context(|| format!("đọc {FILE_BO_SUNG}"))?;
    for b in bs {
        match ds.iter_mut().find(|d| d.ma == b.ma) {
            // Nguồn đã có file thì dùng file của nguồn.
            Some(d) if !d.files.is_empty() => {}
            Some(d) => {
                d.files = b.files;
                d.nguon_file = b.nguon_file;
                d.ban_dich = b.ban_dich;
                d.nhan_dang_lai = b.nhan_dang_lai;
            }
            None => {
                let mut v = b.con_lai;
                v.insert("ma".into(), b.ma.clone().into());
                let mut d: DieuUoc = serde_json::from_value(v.into())
                    .with_context(|| format!("{FILE_BO_SUNG}: mục {}", b.ma))?;
                d.files = b.files;
                d.nguon_file = b.nguon_file;
                d.ban_dich = b.ban_dich;
                d.nhan_dang_lai = b.nhan_dang_lai;
                ds.push(d);
            }
        }
    }
    ds.sort_by(|a, b| b.ngay_ky.cmp(&a.ngay_ky).then(a.ma.cmp(&b.ma)));
    Ok(ds)
}

pub struct Stats {
    pub tong: usize,
    pub moi: usize,
    pub doi: usize,
}

/// Đọc hết danh sách (khoảng 200 trang). Chỉ ghi khi đọc trọn cả hai nhóm.
pub fn thu(f: &mut Fetcher, store: &Store, manifest: &mut Manifest) -> Result<Stats> {
    let cu: BTreeMap<String, DieuUoc> = doc_goc(&store.root)
        .into_iter()
        .map(|d| (d.ma.clone(), d))
        .collect();
    let mut gop: BTreeMap<String, DieuUoc> = BTreeMap::new();
    for (nhom, duong, ten) in NHOM {
        let url = format!("{BASE}/vi-vn/dieu-uoc/{duong}/");
        let mut html = f.get_text(&url)?;
        let cuoi = trang_cuoi(&html);
        eprintln!("{ten}: {} trang", cuoi + 1);
        for trang in 0..=cuoi {
            if trang > 0 {
                html = f.get_text(&format!("{url}?page={trang}"))?;
            }
            let ds = parse_list(&html, nhom);
            if ds.is_empty() {
                bail!("{ten} trang {trang}: không đọc được dòng nào (trang nguồn đổi cấu trúc?)");
            }
            gop.extend(ds.into_iter().map(|d| (d.ma.clone(), d)));
        }
    }
    // Danh sách ngắn đi nhiều là dấu hiệu đọc hụt, không phải nguồn xóa hàng loạt.
    if gop.len() * 10 < cu.len() * 9 {
        bail!(
            "chỉ đọc được {} điều ước, lần trước {}: giữ dữ liệu cũ",
            gop.len(),
            cu.len()
        );
    }
    let st = Stats {
        tong: gop.len(),
        moi: gop.keys().filter(|k| !cu.contains_key(*k)).count(),
        doi: gop
            .iter()
            .filter(|(k, v)| cu.get(*k).is_some_and(|c| c != *v))
            .count(),
    };
    let mut ds: Vec<DieuUoc> = gop.into_values().collect();
    ds.sort_by(|a, b| b.ngay_ky.cmp(&a.ngay_ky).then(a.ma.cmp(&b.ma)));
    let dong: Vec<String> = ds
        .iter()
        .map(serde_json::to_string)
        .collect::<Result<_, _>>()?;
    write_if_changed(
        &store.root.join(FILE),
        format!("[\n{}\n]\n", dong.join(",\n")).as_bytes(),
    )?;
    ghi_kb(store, &doc(&store.root)?)?;
    // Đọc lại ngay trước khi ghi: lệnh thu khác có thể vừa ghi manifest.
    *manifest = store.load_manifest()?;
    let e = manifest
        .sources
        .entry("dieu-uoc".into())
        .or_default()
        .entry("danh-muc".into())
        .or_default();
    e.ten = "Điều ước quốc tế".into();
    e.last_run = Some(chrono::Utc::now());
    e.complete = true;
    store.save_manifest(manifest)?;
    Ok(st)
}

fn vn(ngay: &str) -> String {
    match ngay.split('-').collect::<Vec<_>>()[..] {
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => "không ghi".into(),
    }
}

fn attrs(d: &DieuUoc) -> BTreeMap<String, String> {
    let vn = |s: &str| match s.split('-').collect::<Vec<_>>()[..] {
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => String::new(),
    };
    [
        ("Loại văn bản", LOAI.to_string()),
        ("Trích yếu", d.ten.clone()),
        ("Mã hồ sơ", d.ma.clone()),
        ("Nhóm", d.nhom.clone()),
        ("Chủ đề", chu_de(&d.ten).to_string()),
        ("Ngày ban hành", vn(&d.ngay_ky)),
        ("Ngày hiệu lực", vn(&d.ngay_hieu_luc)),
        ("Bên ký", d.ben_ky.clone()),
        ("Trạng thái", d.tinh_trang.clone()),
        ("Bản dịch", d.ban_dich.clone()),
        (
            NHAN_DANG_LAI,
            if d.nhan_dang_lai { "có" } else { "" }.to_string(),
        ),
        (
            "Nguồn",
            if d.nguon_file.is_empty() {
                TEN_NGUON.to_string()
            } else {
                d.nguon_file.clone()
            },
        ),
    ]
    .into_iter()
    .filter(|(_, v)| !v.is_empty())
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}

#[derive(Default)]
pub struct TaiStats {
    pub can: usize,
    pub moi: usize,
    pub doi: usize,
    /// Danh mục nguồn còn ghi nhưng máy chủ trả 404: chỉ ghi vào log, không tính là lượt thu hỏng.
    pub mat: Vec<String>,
    pub errors: Vec<String>,
}

/// Thời gian chờ một file: có bản scan 66 MB, máy chủ nguồn gửi khoảng 0,5 MB/giây.
const CHO_FILE: Duration = Duration::from_secs(600);

fn co_dau_viet(c: char) -> bool {
    "ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ"
        .contains(c.to_lowercase().next().unwrap_or(c))
}

/// Đoạn viết bằng tiếng gì, đoán theo tỉ lệ chữ có dấu tiếng Việt và từ chức năng tiếng Anh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tieng {
    Viet,
    Anh,
    Khac,
}

pub fn tieng_cua(s: &str) -> Option<Tieng> {
    let chu = s.chars().filter(|c| c.is_alphabetic()).count();
    if chu < 40 {
        return None;
    }
    let tu: Vec<String> = s
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    // Chữ Pháp trong PDF hỏng bảng mã hiện thành "é" -> "ộ", "É" -> "ẫ": trông như có dấu tiếng Việt.
    let phap = tu
        .iter()
        .filter(|w| {
            matches!(
                w.as_str(),
                "la" | "le" | "les" | "des" | "du" | "de" | "et" | "une" | "dans" | "pour" | "par"
            )
        })
        .count();
    if phap * 100 >= tu.len() * 15 {
        return Some(Tieng::Khac);
    }
    if s.chars().filter(|c| co_dau_viet(*c)).count() * 100 >= chu * 10 {
        return Some(Tieng::Viet);
    }
    let anh = tu
        .iter()
        .filter(|w| {
            matches!(
                w.as_str(),
                "the" | "of" | "and" | "to" | "in" | "for" | "shall" | "by" | "or" | "be" | "with"
            )
        })
        .count();
    Some(if anh * 100 >= tu.len() * 12 {
        Tieng::Anh
    } else {
        Tieng::Khac
    })
}

/// Tách bản tiếng Việt, tiếng Anh của một file song ngữ; bỏ bản tiếng khác (Nga, Pháp, Lào... mà
/// phần nhận dạng chữ không đọc được). Đoạn ngắn theo ngôn ngữ của đoạn dài liền trước.
/// Trả về (tiếng Việt, tiếng Anh, có bỏ phần tiếng khác không).
pub fn tach_tieng(doan: Vec<String>) -> (Vec<String>, Vec<String>, bool) {
    let nhan: Vec<Option<Tieng>> = doan.iter().map(|d| tieng_cua(d)).collect();
    let dau = nhan.iter().flatten().next().copied().unwrap_or(Tieng::Viet);
    let (mut viet, mut anh, mut khac) = (vec![], vec![], 0usize);
    let mut dang = dau;
    for (i, d) in doan.into_iter().enumerate() {
        if let Some(t) = nhan[i] {
            dang = t;
        } else if d.chars().any(co_dau_viet) && dang != Tieng::Khac {
            dang = Tieng::Viet;
        } else if dang == Tieng::Viet && d.chars().filter(|c| c.is_alphabetic()).count() >= 16 {
            // Câu tiếng Việt dài chừng này gần như luôn có dấu: đây là dòng của bản tiếng Anh.
            dang = Tieng::Anh;
        } else if nhan[i + 1..]
            .iter()
            .flatten()
            .next()
            .is_some_and(|t| *t != dang)
            && !d.chars().any(char::is_lowercase)
        {
            // Dòng tiêu đề in hoa ngay trước bản tiếng khác thuộc về bản đó.
            dang = nhan[i + 1..]
                .iter()
                .flatten()
                .next()
                .copied()
                .unwrap_or(dang);
        }
        match dang {
            Tieng::Viet => viet.push(d),
            Tieng::Anh => anh.push(d),
            Tieng::Khac => khac += d.split_whitespace().count(),
        }
    }
    (viet, anh, khac > 100)
}

const TEN_BAN_ANH: &str = "Bản tiếng Anh";

struct Mau {
    dieu: Regex,
    chuong: Regex,
    phu_luc: Regex,
}

/// Tiêu đề điều viết rất nhiều kiểu: "Điều 5", "Điều 5 Mục tiêu", "ĐIÊU 14" (nhận dạng nhầm dấu),
/// "Điều l6", "Điều IV", "Article 7.". Câu viện dẫn ("Điều 4(1) bằng...", "Điều 16, 34 và 35",
/// "Điều 103 sửa đổi)") không được nhận.
fn mau() -> &'static Mau {
    static M: LazyLock<Mau> = LazyLock::new(|| {
        Mau {
        dieu: Regex::new(r#"^[^\p{L}\p{N}"“”']{0,4}(?:(?i:đi[eềêếễể]u)|ARTICLE|Article)\s+([0-9][0-9lIO]{0,2}|[lI][0-9lI]{1,2}|[IVX]{1,6})(\s?bis|\s?ter)?\s*(?:[.:\-–—]+\s*(.*)|\s+(\p{Lu}.*|\(\p{Lu}.*|[0-9(].*)|)$"#).unwrap(),
        chuong: Regex::new(r"^(?:Chương|CHƯƠNG|CHAPTER|Chapter|PHẦN|PART)\s+([IVXL]{1,6}|[0-9]{1,2})\b[.:\-–— ]*(.*)$").unwrap(),
        phu_luc: Regex::new(r"^(?:Phụ lục|PHỤ LỤC|ANNEX|Annex|APPENDIX)(?:\s+([IVXL]{1,6}|[0-9]{1,2}|[A-Z]))?\s*[.:]?\s*$").unwrap(),
    }
    });
    &M
}

fn la_ma(s: &str) -> Option<u32> {
    let g = |c| match c {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        _ => None,
    };
    let v: Option<Vec<u32>> = s.chars().map(g).collect();
    let v = v?;
    Some(
        (0..v.len())
            .map(|i| {
                if v.get(i + 1).is_some_and(|n| *n > v[i]) {
                    -(v[i] as i32)
                } else {
                    v[i] as i32
                }
            })
            .sum::<i32>()
            .max(0) as u32,
    )
}

/// Tiêu đề đứng riêng một dòng ngay dưới "Điều N".
fn giong_tieu_de(l: &str) -> bool {
    let n = l.chars().count();
    (3..=140).contains(&n)
        && l.chars().next().is_some_and(char::is_uppercase)
        && !l.ends_with(['.', ';', ':', ','])
}

/// Chia toàn văn thành mở đầu, chương, điều, phụ lục. `ten`: tiêu đề của khối mở đầu.
fn chia(doan: Vec<String>, ten: &str) -> Vec<Node> {
    let m = mau();
    let mut nodes = vec![Node::new(Kind::MoDau, "", ten, "")];
    let (mut chuong, mut truoc) = (String::new(), 0u32);
    let mut cho_ten = false;
    for l in doan {
        let l = l.trim().to_string();
        if l.is_empty() {
            continue;
        }
        if let Some(c) = m.dieu.captures(&l) {
            let mut so = c[1].to_string();
            let n = la_ma(&so).or_else(|| {
                so = so.replace(['l', 'I'], "1").replace('O', "0");
                so.parse().ok()
            });
            // Nhận dạng sót vài tiêu đề thì số nhảy; nhảy xa là câu viện dẫn. Số 1 mở lại từ đầu khi
            // file có thêm nghị định thư hoặc phụ lục kèm theo.
            if n.is_some_and(|n| {
                n > 0
                    && (n == 1
                        || (n > truoc && n <= truoc + 8)
                        || (n == truoc && c.get(2).is_some()))
            }) {
                truoc = n.unwrap_or(0);
                if let Some(b) = c.get(2) {
                    so = format!("{so} {}", b.as_str().trim());
                }
                let con = c.get(3).or(c.get(4)).map_or("", |x| x.as_str().trim());
                let la_ten = giong_tieu_de(con);
                let mut nut = Node::new(Kind::Dieu, &so, if la_ten { con } else { "" }, &chuong);
                if !la_ten && !con.is_empty() {
                    nut.noi_dung.push(con.to_string());
                }
                cho_ten = con.is_empty();
                nodes.push(nut);
                continue;
            }
        }
        if let Some(c) = m.chuong.captures(&l) {
            let con = c[2].trim();
            if con.is_empty() || giong_tieu_de(con) {
                chuong = format!("Chương {}", &c[1]);
                nodes.push(Node::new(Kind::Chuong, &c[1], con, ""));
                cho_ten = con.is_empty();
                continue;
            }
        }
        if let Some(c) = m.phu_luc.captures(&l) {
            chuong.clear();
            truoc = 0;
            nodes.push(Node::new(
                Kind::PhuLuc,
                c.get(1).map_or("", |x| x.as_str()),
                "",
                "",
            ));
            cho_ten = true;
            continue;
        }
        let Some(cuoi) = nodes.last_mut() else {
            continue;
        };
        if std::mem::take(&mut cho_ten) && giong_tieu_de(&l) {
            cuoi.tieu_de = l;
        } else {
            cuoi.noi_dung.push(l);
        }
    }
    nodes.retain(|n| n.kind != Kind::MoDau || !n.noi_dung.is_empty());
    nodes
}

/// Chữ Hán, Nga, Ả Rập qua máy nhận dạng tiếng Việt ra chuỗi ký tự có dấu nhưng không có từ thật.
fn la_tieng_viet(v: &[String]) -> bool {
    let (mut tu, mut hay) = (0usize, 0usize);
    for w in v
        .iter()
        .flat_map(|l| l.split(|c: char| !c.is_alphabetic()))
        .filter(|w| !w.is_empty())
    {
        tu += 1;
        hay += usize::from(matches!(
            w.to_lowercase().as_str(),
            "của"
                | "và"
                | "các"
                | "có"
                | "được"
                | "trong"
                | "cho"
                | "này"
                | "không"
                | "với"
                | "những"
                | "một"
                | "theo"
                | "nước"
                | "về"
                | "hoặc"
        ));
    }
    hay * 100 >= tu * 5
}

/// Bỏ mục lục đầu file: một loạt điều gần như không có nội dung, rồi số điều quay về 1. Mục lục có
/// kèm ý chính từng khoản (công ước Berne) nhận ra nhờ cùng dãy số và ngắn hơn hẳn phần sau.
fn bo_muc_luc(nodes: Vec<Node>) -> Vec<Node> {
    let mo: Vec<usize> = (0..nodes.len())
        .filter(|&i| nodes[i].kind == Kind::Dieu && matches!(nodes[i].so.as_str(), "1" | "I"))
        .collect();
    let [a, b, ..] = mo[..] else { return nodes };
    let het = mo.get(2).copied().unwrap_or(nodes.len());
    let dieu = |x: &[Node]| -> Vec<(String, usize)> {
        x.iter()
            .filter(|n| n.kind == Kind::Dieu)
            .map(|n| {
                let chu = n.noi_dung.iter().map(|l| l.chars().count()).sum();
                (n.so.clone(), chu)
            })
            .collect()
    };
    let (dau, sau) = (dieu(&nodes[a..b]), dieu(&nodes[b..het]));
    let tong = |v: &[(String, usize)]| v.iter().map(|x| x.1).sum::<usize>();
    let rong = dau.iter().filter(|x| x.1 < 160).count();
    let trung = dau
        .iter()
        .filter(|x| sau.iter().any(|y| y.0 == x.0))
        .count();
    let la_muc_luc = trung * 10 >= dau.len() * 8
        && ((dau.len() >= 5 && rong * 10 >= dau.len() * 9 && tong(&dau) * 2 < tong(&sau))
            || (dau.len() >= 10 && tong(&dau) < dau.len() * 250 && tong(&dau) * 4 < tong(&sau)));
    if !la_muc_luc {
        return nodes;
    }
    // Chương đứng ngay trước "Điều 1" thật thuộc về phần sau.
    let b = if nodes[b - 1].kind == Kind::Chuong {
        b - 1
    } else {
        b
    };
    nodes
        .into_iter()
        .enumerate()
        .filter(|(i, _)| *i < a || *i >= b)
        .map(|(_, n)| n)
        .collect()
}

/// Tách cấu trúc toàn văn điều ước: bản tiếng Việt chia điều như luật, bản tiếng Anh giữ nguyên khối
/// ở cuối. Bản tiếng Việt chỉ là thông báo của Bộ Ngoại giao thì bản tiếng Anh mới là toàn văn, chia
/// điều theo "Article".
pub fn tach(blocks: &[Block]) -> Vec<Node> {
    let doan: Vec<String> = blocks
        .iter()
        .map(|b| match b {
            Block::Para(p) => p.clone(),
            Block::Row(r) => r.join(" | "),
        })
        .collect();
    let so_tu = |v: &[String]| -> usize { v.iter().map(|l| l.split_whitespace().count()).sum() };
    let (mut viet, anh, _) = tach_tieng(doan);
    if so_tu(&anh) >= 100 && !la_tieng_viet(&viet) {
        viet.clear();
    }
    let (tv, ta) = (so_tu(&viet), so_tu(&anh));
    let so_dieu = |v: &[Node]| v.iter().filter(|n| n.kind == Kind::Dieu).count();
    let mut nodes = bo_muc_luc(chia(viet, ""));
    if ta >= 100 && (tv < 100 || (so_dieu(&nodes) == 0 && ta >= tv * 3)) {
        let mut a = bo_muc_luc(chia(anh, TEN_BAN_ANH));
        // Trang văn bản nhận ra bản tiếng Anh qua khối mở đầu.
        if a.first().is_none_or(|n| n.kind != Kind::MoDau) {
            a.insert(0, Node::new(Kind::MoDau, "", TEN_BAN_ANH, ""));
        }
        if tv >= 20 {
            if let (Some(d), Some(v)) = (a.first_mut(), nodes.first_mut()) {
                v.noi_dung.append(&mut d.noi_dung);
                d.noi_dung = std::mem::take(&mut v.noi_dung);
            }
        }
        return a;
    }
    if ta >= 150 {
        let mut n = Node::new(Kind::PhuLuc, "", TEN_BAN_ANH, "");
        n.noi_dung = anh;
        nodes.push(n);
    }
    nodes
}

/// Ghi chú đầu văn bản: ngôn ngữ và giá trị của bản dịch, rồi tới cách lấy chữ.
pub fn ghi_chu(
    attrs: &BTreeMap<String, String>,
    nodes: &[Node],
    note: Option<String>,
) -> Option<String> {
    let mut v: Vec<String> = Vec::new();
    let chi_anh = matches!(nodes, [n, ..] if n.kind == Kind::MoDau && n.tieu_de == TEN_BAN_ANH);
    if let Some(b) = attrs.get("Bản dịch") {
        v.push(b.clone());
    } else if chi_anh {
        v.push("Nguồn chỉ có bản tiếng Anh, chưa có bản dịch tiếng Việt.".into());
    } else if attrs
        .get("Trích yếu")
        .is_some_and(|t| t.to_lowercase().contains("dịch không chính thức"))
    {
        v.push("Bản tiếng Việt là bản dịch không chính thức theo ghi chú của Bộ Ngoại giao; bản gốc tiếng nước ngoài có giá trị pháp lý.".into());
    }
    v.extend(note);
    (!v.is_empty()).then(|| v.join(" "))
}

/// Gói `goi/` trên máy đã có toàn văn của điều ước này chưa. Bản còn chờ nhận dạng chữ hoặc chờ
/// chuyển Word tính là chưa, để máy mới tải lại file rồi làm tiếp.
fn da_trich(store: &Store, ma: &str) -> bool {
    let p = store
        .root
        .join(crate::build::GOI_DIR)
        .join("data/van-ban")
        .join(format!("{SOURCE}-{ma}.json"));
    std::fs::read(p)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .is_some_and(|v| {
            v["ghi_chu"]
                .as_str()
                .and_then(crate::tai_goc::can_tai)
                .is_none()
        })
}

/// Tải file toàn văn vào `raw/dieuuoc/<mã>/`, nhóm ưu tiên trước; đã có thì chỉ cập nhật thuộc tính.
/// `tat_ca`: lấy cả nhóm còn lại (vay, viện trợ, hợp tác ngành...).
pub fn tai(f: &mut Fetcher, store: &Store, tat_ca: bool, limit: Option<usize>) -> Result<TaiStats> {
    let mut ds: Vec<DieuUoc> = doc(&store.root)?
        .into_iter()
        .filter(|d| !d.files.is_empty() && (tat_ca || d.uu_tien()))
        .collect();
    ds.sort_by_key(|d| (!d.uu_tien(), d.nhom != "da_phuong"));
    let mut st = TaiStats {
        can: ds.len(),
        ..Default::default()
    };
    for d in &ds {
        let a = attrs(d);
        let mut da_ghi = false;
        if store.has_raw(SOURCE, &d.ma) {
            let p = store.raw_dir(SOURCE, &d.ma).join("meta.json");
            let mut m: RawMeta = serde_json::from_slice(&std::fs::read(&p)?)?;
            if m.attrs != a {
                m.attrs = a.clone();
                store.write_raw_meta(&m)?;
                st.doi += 1;
            }
            // meta.json nằm trong git, còn file gốc và toàn văn (gói goi/) thì không: máy chưa có cả
            // hai thì phải tải lại.
            let co_file = m
                .files
                .iter()
                .all(|f| f.path.as_ref().is_some_and(|p| store.root.join(p).exists()));
            if co_file || da_trich(store, &d.ma) {
                continue;
            }
            da_ghi = true;
        }
        if limit.is_some_and(|l| st.moi >= l) {
            continue;
        }
        let mut files = Vec::new();
        let mut hash = Vec::new();
        let mut xong = 0;
        for t in &d.files {
            let r = match f.get_cho(&t.url, CHO_FILE) {
                Ok(r) => r,
                Err(e) => {
                    let ds = if e.is::<KhongCon>() {
                        &mut st.mat
                    } else {
                        &mut st.errors
                    };
                    ds.push(format!("{}: {e:#}", d.ma));
                    break;
                }
            };
            let tep = tach_tep(r.body);
            if tep.is_empty() {
                st.errors
                    .push(format!("{}: file không phải PDF hay Word", d.ma));
                break;
            }
            xong += 1;
            for (duoi, body) in tep {
                let name = format!("{}-{}.{duoi}", d.ma, files.len() + 1);
                let path = store.write_raw_file(SOURCE, &d.ma, &name, &body)?;
                let sha = sha256_hex(&body);
                hash.extend_from_slice(sha.as_bytes());
                files.push(FileRef {
                    name,
                    url: t.url.clone(),
                    path: Some(path),
                    sha256: Some(sha),
                    bytes: Some(body.len() as u64),
                    content_type: Some(r.content_type.clone()),
                });
            }
        }
        // Thiếu file nào thì không ghi meta.json: lần sau tải lại trọn bộ.
        if xong < d.files.len() {
            continue;
        }
        st.moi += 1;
        eprintln!("  + {} {}", d.ma, d.ten);
        // Tải lại file đã có meta.json thì giữ thời điểm thu cũ, trừ khi nguồn đổi file.
        if da_ghi {
            let p = store.raw_dir(SOURCE, &d.ma).join("meta.json");
            let m: RawMeta = serde_json::from_slice(&std::fs::read(&p)?)?;
            if m.page_sha256 == sha256_hex(&hash) {
                continue;
            }
        }
        store.write_raw_meta(&RawMeta {
            source: SOURCE.into(),
            id: d.ma.clone(),
            url: d.url.clone(),
            fetched_at: chrono::Utc::now(),
            page_sha256: sha256_hex(&hash),
            attrs: a,
            cong_bao_url: None,
            cong_bao_title: None,
            files,
        })?;
    }
    Ok(st)
}

/// Đuôi file theo nội dung. Nguồn đôi khi gói nhiều PDF, Word trong một file zip: trả về từng file
/// bên trong, theo tên. Rỗng khi không có file nào đọc được.
fn tach_tep(body: Vec<u8>) -> Vec<(&'static str, Vec<u8>)> {
    const TOI_DA: u64 = 200 << 20;
    match body.get(..4) {
        Some(b"%PDF") => return vec![("pdf", body)],
        Some([0xD0, 0xCF, 0x11, 0xE0]) => return vec![("doc", body)],
        Some([b'P', b'K', ..]) => {}
        _ => return Vec::new(),
    }
    let Ok(mut z) = zip::ZipArchive::new(std::io::Cursor::new(&body)) else {
        return Vec::new();
    };
    if z.by_name("word/document.xml").is_ok() {
        drop(z);
        return vec![("docx", body)];
    }
    let mut ra = Vec::new();
    let mut con = TOI_DA;
    for i in 0..z.len() {
        let Ok(f) = z.by_index(i) else { continue };
        if !f.is_file() {
            continue;
        }
        let ten = f.name().to_string();
        let mut b = Vec::new();
        if f.take(con).read_to_end(&mut b).is_err() {
            continue;
        }
        con -= b.len() as u64;
        match b.get(..4) {
            Some(b"%PDF") => ra.push((ten, "pdf", b)),
            Some([0xD0, 0xCF, 0x11, 0xE0]) => ra.push((ten, "doc", b)),
            Some([b'P', b'K', ..])
                if zip::ZipArchive::new(std::io::Cursor::new(&b))
                    .is_ok_and(|mut z| z.by_name("word/document.xml").is_ok()) =>
            {
                ra.push((ten, "docx", b))
            }
            _ => {}
        }
    }
    ra.sort_by(|a, b| a.0.cmp(&b.0));
    ra.into_iter().map(|(_, d, b)| (d, b)).collect()
}

/// Một trang KB cho mỗi nhóm và thập niên ký, cùng một trang mục lục.
fn ghi_kb(store: &Store, ds: &[DieuUoc]) -> Result<()> {
    let mut nhom: BTreeMap<(&str, String), Vec<&DieuUoc>> = BTreeMap::new();
    for d in ds {
        let tn = d
            .ngay_ky
            .get(..3)
            .map(|x| format!("{x}0"))
            .unwrap_or_else(|| "khong-ro".into());
        nhom.entry((d.nhom.as_str(), tn)).or_default().push(d);
    }
    let mut muc = String::from("# Điều ước quốc tế Việt Nam ký kết, gia nhập\n\n");
    let _ = writeln!(
        muc,
        "Danh mục {} điều ước lấy từ Cơ sở dữ liệu Điều ước quốc tế, Bộ Ngoại giao (<{BASE}>). Trang này giữ thuộc tính và liên kết; điều ước đã có toàn văn thì tra ở ô tìm kiếm hoặc trang Quốc tế của QLaw. Sinh bởi `luat dieu-uoc`, không sửa tay.\n\n| Nhóm | Giai đoạn ký | Số điều ước | Trang |\n|---|---|---|---|",
        crate::build::fmt_num(ds.len())
    );
    for ((n, tn), v) in &nhom {
        let ten = NHOM.iter().find(|x| x.0 == *n).map_or(*n, |x| x.2);
        let giai_doan = tn
            .parse::<u32>()
            .map(|y| format!("{y}–{}", y + 9))
            .unwrap_or_else(|_| "không rõ ngày ký".into());
        let file = format!("{}-{tn}.md", n.replace('_', "-"));
        let _ = writeln!(
            muc,
            "| {ten} | {giai_doan} | {} | [{file}]({file}) |",
            v.len()
        );
        let mut s = format!("# {ten} ký {giai_doan}\n\n");
        for d in v {
            let _ = writeln!(s, "## {}\n", d.ten);
            let _ = writeln!(
                s,
                "- Mã hồ sơ [{}]({}); ký {}; hiệu lực {}; tình trạng: {}.",
                d.ma,
                d.url,
                vn(&d.ngay_ky),
                vn(&d.ngay_hieu_luc),
                if d.tinh_trang.is_empty() {
                    "không ghi"
                } else {
                    &d.tinh_trang
                }
            );
            let them: Vec<String> = [
                ("Bên ký", &d.ben_ky),
                ("Danh nghĩa", &d.danh_nghia),
                ("Cơ quan đề xuất", &d.co_quan),
            ]
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!("{k}: {v}"))
            .collect();
            if !them.is_empty() {
                let _ = writeln!(s, "- {}.", them.join("; "));
            }
            if !d.files.is_empty() {
                let f: Vec<String> = d
                    .files
                    .iter()
                    .map(|f| format!("[{}]({})", f.ten.replace(['[', ']'], ""), f.url))
                    .collect();
                let _ = writeln!(s, "- Văn bản: {}.", f.join(", "));
            }
            s.push('\n');
        }
        write_if_changed(&store.root.join(KB_DIR).join(&file), s.as_bytes())?;
    }
    write_if_changed(&store.root.join(KB_DIR).join("INDEX.md"), muc.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_nhieu_pdf_va_docx() {
        use std::io::Write as _;
        let goi = |v: &[(&str, &[u8])]| {
            let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
            for (t, b) in v {
                z.start_file(*t, zip::write::SimpleFileOptions::default())
                    .unwrap();
                z.write_all(b).unwrap();
            }
            z.finish().unwrap().into_inner()
        };
        let docx = goi(&[("word/document.xml", b"<w/>")]);
        assert_eq!(tach_tep(docx.clone())[0].0, "docx");
        let z = goi(&[
            ("b.pdf", b"%PDF-2"),
            ("a.pdf", b"%PDF-1"),
            ("c.docx", &docx),
            ("x.txt", b"abcd"),
        ]);
        let r = tach_tep(z);
        assert_eq!(
            r.iter().map(|x| x.0).collect::<Vec<_>>(),
            ["pdf", "pdf", "docx"]
        );
        assert_eq!(r[0].1, b"%PDF-1");
        assert!(tach_tep(b"<html>".to_vec()).is_empty());
    }

    #[test]
    fn tach_song_ngu() {
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let (viet, anh, khac) = tach_tieng(v(&[
            "HIỆP ĐỊNH",
            "Điều 1",
            "Hiệp định này áp dụng cho các đối tượng là cư trú của một hoặc cả hai Nước ký kết.",
            "AGREEMENT",
            "Article 1",
            "This Agreement shall apply to persons who are residents of one or both of the Contracting States.",
        ]));
        assert_eq!(viet.len(), 3);
        assert_eq!(anh.len(), 3);
        assert!(!khac);
        assert_eq!(
            tieng_cua("Настоящее Соглашение применяется к лицам, которые являются резидентами"),
            Some(Tieng::Khac)
        );
    }

    #[test]
    fn chia_dieu() {
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let r = chia(
            v(&[
                "HIỆP ĐỊNH",
                "Điều 1",
                "Mục tiêu",
                "Các Bên nhất trí như sau.",
                "ĐIÊU 2 Phạm vi",
                "Điều 4(1) bằng cách quy định giới hạn",
                "Điều 16, 34, 35 và 37, Tổ chức có thể thiết lập",
                "Điều 103 sửa đổi)",
                "Điều l4 Hiệu lực",
                "Điều 8. Theo quy định tại điều này, các Bên thông báo cho nhau.",
                "Article IX",
                "Phụ lục I",
                "Điều 1 Biểu thuế",
            ]),
            "",
        );
        let k: Vec<(&str, &str)> = r
            .iter()
            .map(|n| (n.so.as_str(), n.tieu_de.as_str()))
            .collect();
        assert_eq!(
            k,
            [
                ("", ""),
                ("1", "Mục tiêu"),
                ("2", "Phạm vi"),
                ("8", ""),
                ("IX", ""),
                ("I", ""),
                ("1", "Biểu thuế"),
            ]
        );
        assert_eq!((la_ma("IV"), la_ma("XIV")), (Some(4), Some(14)));
    }

    #[test]
    fn muc_luc_va_chu_rac() {
        let mut v: Vec<String> = (1..=6).map(|i| format!("Điều {i}. Tên điều {i}")).collect();
        for i in 1..=6 {
            v.push(format!("Điều {i}"));
            v.push("Các Bên ký kết thực hiện hiệp định này theo pháp luật của mình.".into());
        }
        let r = bo_muc_luc(chia(v, ""));
        assert_eq!(r.len(), 6);
        assert!(r.iter().all(|n| n.noi_dung.len() == 1));
        assert!(!la_tieng_viet(&["4®El ộ ẫớ ưứ ằh ệ ộị".into()]));
        assert!(la_tieng_viet(&["Các Bên ký kết của Hiệp định này".into()]));
    }

    #[test]
    fn chu_de_theo_ten() {
        for (t, c) in [
            ("Hiệp định về tránh đánh thuế hai lần với Nhật Bản", "Thuế"),
            (
                "Hiệp định tương trợ tư pháp về hình sự",
                "Tương trợ tư pháp, dẫn độ",
            ),
            (
                "Hiệp định về phân định vùng đặc quyền kinh tế",
                "Biển, biên giới, lãnh thổ",
            ),
            (
                "Công ước số 105 về Xóa bỏ lao động cưỡng bức",
                "Lao động, bảo hiểm xã hội",
            ),
            (
                "Hiệp định vay cho dự án đường cao tốc",
                "Vay, viện trợ, hỗ trợ phát triển",
            ),
        ] {
            assert_eq!(chu_de(t), c, "{t}");
        }
    }

    #[test]
    fn doc_danh_sach() {
        let h = r##"<p class="fw-bold">M&#xE3; h&#x1ED3; s&#x1A1;: <a href="/vi-vn/dieu-uoc/dieu-uoc-da-phuong/NB1013/x">NB1013</a></p>
<p class="lead"> Hiệp định Cà phê quốc tế năm 2022 (gia nhập) </p><div class="row fs-6"><div class="col-md-4"><span class="fst-italic">Ngày ký:</span><span class="fw-bold">09/04/2025</span></div>
<div class="col-md-4"><span class="fst-italic">Ngày hiệu lực:</span><span class="fw-bold"></span></div>
<div class="col-md-4"><span class="fst-italic">Tình trạng hiệu lực:</span><span class="fw-bold"> Chưa hiệu lực </span></div>
<div class="col-md-8"><span class="fst-italic">Văn bản điều ước:</span><a href="https://treaty.mofa.gov.vn/content/api/files/attachment/1">NB1013</a></div></div><hr/>
<a href="?page=35">36</a>"##;
        let v = parse_list(h, "da_phuong");
        assert_eq!(v.len(), 1);
        let d = &v[0];
        assert_eq!(d.ma, "NB1013");
        assert_eq!(d.ten, "Hiệp định Cà phê quốc tế năm 2022 (gia nhập)");
        assert_eq!(d.ngay_ky, "2025-04-09");
        assert_eq!(d.ngay_hieu_luc, "");
        assert_eq!(d.tinh_trang, "Chưa hiệu lực");
        assert_eq!(d.files.len(), 1);
        assert_eq!(trang_cuoi(h), 35);
    }
}
