//! Nạp bản sao công khai của Cơ sở dữ liệu quốc gia về pháp luật (vbpl.vn) vào kho.
//!
//! Máy thu thập không đọc trực tiếp vbpl.vn được (HTTP 403, trang kiểm tra chống bot; không vượt).
//! Bộ dữ liệu `th1nhng0/vietnamese-legal-documents` trên Hugging Face (giấy phép CC BY 4.0) là bản
//! chụp của vbpl.vn, tải được bình thường. Lấy từ đó hai thứ:
//!
//! 1. Tình trạng hiệu lực của văn bản trung ương → `data/vbpl/tinh-trang.tsv` (vào git, `luat build`
//!    đọc, xem [`crate::vbpl`]).
//! 2. Toàn văn của văn bản trung ương còn hiệu lực mà kho chưa có, hoặc có số hiệu nhưng chưa có nội
//!    dung → `raw/vbpl/<mã>/` (meta.json vào git, noi-dung.html chỉ ở máy thu thập).
//!
//! Chạy lại không tải, không ghi đè văn bản đã nạp.

use crate::store::{sha256_hex, write_if_changed, write_json};
use anyhow::{bail, Context, Result};
use chrono::NaiveDate;
use parquet::file::reader::{FileReader, SerializedFileReader};
use parquet::record::Field;
use parquet::schema::types::Type;
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use unicode_normalization::UnicodeNormalization;

const GOC: &str = "https://huggingface.co/datasets/th1nhng0/vietnamese-legal-documents";
const API: &str = "https://huggingface.co/api/datasets/th1nhng0/vietnamese-legal-documents";
const TEN_NGUON: &str =
    "CSDL quốc gia về pháp luật (vbpl.vn), qua bản sao công khai trên Hugging Face";
const LOAI: [&str; 9] = [
    "Luật",
    "Bộ luật",
    "Pháp lệnh",
    "Nghị định",
    "Nghị quyết",
    "Nghị quyết liên tịch",
    "Chỉ thị",
    "Thông tư",
    "Thông tư liên tịch",
];
const BAN_DICH: &str = "Bản dịch văn bản";
const NOI_DUNG: &str = "noi-dung.html";

pub struct NapOpts {
    /// Nơi giữ các tệp parquet tải về.
    pub kho_tam: PathBuf,
    /// Loại văn bản cần nạp toàn văn; rỗng thì theo [`LOAI`].
    pub loai: Vec<String>,
    /// Chỉ lấy tình trạng hiệu lực (tải khoảng 15 MB), không lấy toàn văn.
    pub chi_tinh_trang: bool,
    /// Chạy cả khi bộ dữ liệu chưa đổi.
    pub ep: bool,
}

fn ma_tinh_trang(s: &str) -> Option<&'static str> {
    Some(match s {
        "Còn hiệu lực" => "con",
        "Hết hiệu lực một phần" => "het_mot_phan",
        "Hết hiệu lực toàn bộ" => "het",
        "Chưa có hiệu lực" => "chua",
        "Ngưng hiệu lực" => "ngung",
        "Ngưng hiệu lực một phần" => "ngung_mot_phan",
        "Không còn phù hợp" => "khong_phu_hop",
        _ => return None,
    })
}

/// Số hiệu để so sánh: in hoa, NFC, bỏ khoảng trắng, bỏ số 0 đầu.
fn chuan_so(s: &str) -> String {
    let s = s.nfc().collect::<String>().to_uppercase().replace('Ð', "Đ");
    let s: String = s
        .trim_matches(['\'', '’', '`', ' '])
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let bo = s.trim_start_matches('0');
    if bo.starts_with(|c: char| c.is_ascii_digit()) {
        bo.to_string()
    } else if bo.len() < s.len() {
        format!("0{bo}")
    } else {
        s
    }
}

/// "28/11/2012" → 2012-11-28; ngày sai hoặc năm vô lý thì không có.
fn ngay(s: &str) -> Option<NaiveDate> {
    static RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^([0-9]{1,2})/([0-9]{1,2})/([0-9]{4})$").unwrap());
    let c = RE.captures(s.trim())?;
    let so = |i: usize| c[i].parse::<u32>().ok();
    let nam = so(3).filter(|n| (1901..2100).contains(n))?;
    NaiveDate::from_ymd_opt(nam as i32, so(2)?, so(1)?)
}

fn ngay_iso(s: &str) -> String {
    ngay(s).map(|n| n.to_string()).unwrap_or_default()
}

/// Chữ trong HTML, mỗi khối một dòng (chỉ để kiểm độ đầy đủ; phần tách điều do `luat build` làm).
fn chu_thuan(h: &str) -> String {
    static MO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)<(script|style|title|head)\b").unwrap());
    static TRANG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
    static KHOI: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)</?(?:p|div|br|tr|li|h\d|table)\b[^>]*>").unwrap());
    static THE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
    static DONG: LazyLock<HashMap<&str, Regex>> = LazyLock::new(|| {
        ["script", "style", "title", "head"]
            .map(|t| (t, Regex::new(&format!("(?i)</{t}>")).unwrap()))
            .into()
    });
    let (mut bo, mut giu, mut tu) = (String::with_capacity(h.len()), 0, 0);
    while let Some(c) = MO.captures_at(h, tu) {
        let mo = c.get(0).unwrap();
        match DONG[c[1].to_ascii_lowercase().as_str()].find_at(h, mo.end()) {
            Some(d) => {
                bo.push_str(&h[giu..mo.start()]);
                bo.push(' ');
                giu = d.end();
                tu = giu;
            }
            None => tu = mo.end(),
        }
    }
    bo.push_str(&h[giu..]);
    let s = TRANG.replace_all(&bo, " ");
    let s = KHOI.replace_all(&s, "\n");
    let s = THE.replace_all(&s, "");
    let s = if s.contains('&') {
        // Hết thẻ rồi: bộ đọc HTML chỉ còn việc đổi &nbsp;, &ocirc;... thành chữ.
        scraper::Html::parse_fragment(&s)
            .root_element()
            .text()
            .collect()
    } else {
        s.into_owned()
    };
    s.replace('\u{a0}', " ").nfc().collect()
}

/// Trang vbpl.vn nhiều khi chỉ có vài dòng, toàn văn nằm ở file đính kèm. Lỗi là lý do không đủ.
fn du_noi_dung(t: &str) -> Result<(), &'static str> {
    const CO_DAU: &str = "ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ";
    static CO: LazyLock<HashSet<char>> = LazyLock::new(|| CO_DAU.chars().collect());
    static DIEU: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^\s*Điều\s+([0-9]{1,3})\b").unwrap());
    static KY_TEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"Nơi nhận|KT\.|TM\.|TL\.|\./\.|BỘ TRƯỞNG|CHỦ TỊCH|CHỦ NHIỆM|THỦ TƯỚNG|THỐNG ĐỐC|TỔNG CỤC TRƯỞNG|CHÁNH ÁN|VIỆN TRƯỞNG|Đã ký|hiệu lực thi hành|vướng mắc|bãi bỏ",
        )
        .unwrap()
    });
    let tu: Vec<&str> = t.split_whitespace().collect();
    if tu.len() < 150 {
        return Err("quá ngắn");
    }
    let (mut chu, mut dau) = (0usize, 0usize);
    for c in t
        .chars()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphabetic())
    {
        chu += 1;
        dau += usize::from(CO.contains(&c));
    }
    if (dau as f64) < 0.12 * chu as f64 {
        return Err("sai bảng mã");
    }
    let so: Vec<u32> = DIEU
        .captures_iter(t)
        .filter_map(|c| c[1].parse().ok())
        .collect();
    if let Some(cuoi) = so.iter().max() {
        // Đủ điều = đếm liền từ 1 tới số lớn nhất.
        let lien = so.iter().fold(0, |l, x| if *x == l + 1 { *x } else { l });
        return if lien == *cuoi {
            Ok(())
        } else {
            Err("thiếu điều")
        };
    }
    if tu.len() >= 300 && KY_TEN.is_match(&tu[tu.len() - 250..].join(" ")) {
        return Ok(());
    }
    Err("không thấy điều, không thấy phần ký")
}

/// Đọc các cột chữ của một tệp parquet, mỗi dòng gọi `f` một lần theo đúng thứ tự cột đã xin.
/// Ô trống (NULL) thành chuỗi rỗng.
fn doc_parquet<const N: usize>(
    p: &Path,
    cot: [&str; N],
    mut f: impl FnMut([String; N]) -> Result<()>,
) -> Result<()> {
    let tep = std::fs::File::open(p).with_context(|| format!("mở {}", p.display()))?;
    let r = SerializedFileReader::new(tep).with_context(|| format!("đọc {}", p.display()))?;
    let goc = r.metadata().file_metadata().schema().clone();
    let chon: Vec<Arc<Type>> = goc
        .get_fields()
        .iter()
        .filter(|t| cot.contains(&t.name()))
        .cloned()
        .collect();
    if chon.len() != N {
        bail!("{} thiếu cột (cần {})", p.display(), cot.join(", "));
    }
    let vi_tri = cot.map(|c| chon.iter().position(|t| t.name() == c).unwrap_or(0));
    let luoc_do = Type::group_type_builder(goc.name())
        .with_fields(chon)
        .build()?;
    for dong in r.get_row_iter(Some(luoc_do))? {
        let mut o: Vec<String> = dong?
            .into_columns()
            .into_iter()
            .map(|(_, v)| match v {
                Field::Str(s) => s,
                Field::Null => String::new(),
                khac => khac.to_string(),
            })
            .collect();
        f(vi_tri.map(|i| std::mem::take(&mut o[i])))?;
    }
    Ok(())
}

fn may_khach() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .user_agent(crate::http::USER_AGENT)
        .connect_timeout(Duration::from_secs(20))
        // Tính cho cả lượt tải: tệp toàn văn gần 800 MB.
        .timeout(Duration::from_secs(40 * 60))
        .build()
        .context("không tạo được HTTP client")
}

/// Tải một tệp của bộ dữ liệu vào kho tạm; đã có thì thôi.
fn tai(may: &reqwest::blocking::Client, kho_tam: &Path, ban: &str, ten: &str) -> Result<PathBuf> {
    let dich = kho_tam.join(ban).join(ten);
    if dich.exists() {
        return Ok(dich);
    }
    eprintln!("Tải {ten} (bản {})", ban.get(..8).unwrap_or(ban));
    std::fs::create_dir_all(kho_tam.join(ban))?;
    let url = format!("{GOC}/resolve/{ban}/data/{ten}");
    let mut r = may.get(&url).send()?.error_for_status()?;
    let tam = dich.with_extension("tam");
    let mut o = std::fs::File::create(&tam)?;
    r.copy_to(&mut o).with_context(|| format!("tải {url}"))?;
    std::fs::rename(&tam, &dich)?;
    Ok(dich)
}

/// Một dòng của metadata.parquet.
#[derive(Debug, Clone, Default)]
struct Dong {
    id: String,
    title: String,
    so: String,
    ngay_ban_hanh: String,
    loai: String,
    ngay_co_hieu_luc: String,
    ngay_het_hieu_luc: String,
    co_quan: String,
    nguoi_ky: String,
    tinh_trang: String,
}

fn doc_metadata(p: &Path) -> Result<Vec<Dong>> {
    let mut ds = Vec::new();
    doc_parquet(
        p,
        [
            "id",
            "title",
            "so_ky_hieu",
            "ngay_ban_hanh",
            "loai_van_ban",
            "ngay_co_hieu_luc",
            "ngay_het_hieu_luc",
            "co_quan_ban_hanh",
            "nguoi_ky",
            "pham_vi",
            "tinh_trang_hieu_luc",
        ],
        |[id, title, so, ngay_ban_hanh, loai, ngay_co_hieu_luc, ngay_het_hieu_luc, co_quan, nguoi_ky, pham_vi, tinh_trang]| {
            if matches!(pham_vi.as_str(), "Trung ương" | "Toàn quốc") && !so.trim().is_empty() {
                ds.push(Dong {
                    id,
                    title,
                    so,
                    ngay_ban_hanh,
                    loai,
                    ngay_co_hieu_luc,
                    ngay_het_hieu_luc,
                    co_quan,
                    nguoi_ky,
                    tinh_trang,
                });
            }
            Ok(())
        },
    )?;
    Ok(ds)
}

/// Các bản ghi trùng (số hiệu, ngày ban hành): (tình trạng, ngày hết hiệu lực, mã vbpl).
type BanGhi<'a> = BTreeSet<(&'a str, String, &'a str)>;

/// Bảng tình trạng hiệu lực, mỗi (số hiệu, ngày ban hành) một dòng.
fn bang_tinh_trang(ds: &[Dong]) -> Vec<String> {
    let mut gop: BTreeMap<(String, String), BanGhi> = BTreeMap::new();
    for d in ds {
        // Văn bản hợp nhất đánh số lại mỗi năm ở mỗi cơ quan nên không dùng.
        if matches!(d.loai.as_str(), "Văn bản hợp nhất" | BAN_DICH) {
            continue;
        }
        let (Some(ma), Some(nbh)) = (ma_tinh_trang(&d.tinh_trang), ngay(&d.ngay_ban_hanh)) else {
            continue;
        };
        gop.entry((chuan_so(&d.so), nbh.to_string()))
            .or_default()
            .insert((ma, ngay_iso(&d.ngay_het_hieu_luc), &d.id));
    }
    gop.iter()
        // Hai văn bản cùng số, cùng ngày mà tình trạng khác nhau: không biết là văn bản nào, bỏ.
        .filter(|(_, v)| v.iter().map(|x| x.0).collect::<BTreeSet<_>>().len() == 1)
        .filter_map(|((so, nbh), v)| {
            let (ma, het, id) = v.iter().max_by_key(|(_, het, id)| (het, id))?;
            Some(format!("{so}\t{nbh}\t{ma}\t{het}\t{id}"))
        })
        .collect()
}

/// (khóa số|năm đã có nội dung, khóa có số hiệu nhưng chưa có nội dung).
fn kho_dang_co(root: &Path) -> Result<(HashSet<String>, HashSet<String>)> {
    let (mut co, mut trong) = (HashSet::new(), HashSet::new());
    for p in ["data", "goi/data"] {
        let f = root.join(p).join("catalog.json");
        if !f.exists() {
            bail!(
                "thiếu {}: cần cả danh mục trong git và gói goi/ để không nạp trùng",
                f.display()
            );
        }
        let doc = |f: &Path| -> Result<serde_json::Value> {
            serde_json::from_slice(&std::fs::read(f)?)
                .with_context(|| format!("đọc {}", f.display()))
        };
        let kiem = doc(&root.join(p).join("kiem-tra.json"))?;
        let thieu: HashSet<&str> = kiem["van_de"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|v| {
                matches!(
                    v["muc"].as_str(),
                    Some("chua_co_toan_van" | "nguon_chi_co_bia")
                )
            })
            .filter_map(|v| v["id"].as_str())
            .collect();
        for v in doc(&f)?["van_ban"].as_array().into_iter().flatten() {
            let k = khoa(
                v["so_ky_hieu"].as_str().unwrap_or(""),
                v["ngay_ban_hanh"].as_str().unwrap_or(""),
            );
            if thieu.contains(v["id"].as_str().unwrap_or("")) {
                trong.insert(k);
            } else {
                co.insert(k);
            }
        }
    }
    trong.retain(|k| !co.contains(k));
    Ok((co, trong))
}

fn khoa(so: &str, ngay_iso: &str) -> String {
    format!("{}|{}", chuan_so(so), ngay_iso.get(..4).unwrap_or(""))
}

#[derive(Serialize)]
struct Nguon<'a> {
    bo_du_lieu: &'a str,
    giay_phep: &'a str,
    ban: &'a str,
    ngay_cap_nhat: &'a str,
    so_tinh_trang: usize,
}

/// Nạp tình trạng hiệu lực và toàn văn còn thiếu. Sau đó chạy `luat build`.
pub fn nap(root: &Path, o: &NapOpts) -> Result<()> {
    let may = may_khach()?;
    let tt: serde_json::Value =
        serde_json::from_slice(&may.get(API).send()?.error_for_status()?.bytes()?)
            .context("API của Hugging Face trả nội dung không đúng")?;
    let (Some(ban), Some(chup)) = (tt["sha"].as_str(), tt["lastModified"].as_str()) else {
        bail!("API của Hugging Face không còn trường sha, lastModified");
    };
    let ngay_chup = chup.get(..10).unwrap_or(chup);
    let nguon_f = root.join(crate::vbpl::DIR).join("nguon.json");
    if nguon_f.exists() && !o.ep {
        let cu: serde_json::Value = serde_json::from_slice(&std::fs::read(&nguon_f)?)?;
        if cu["ban"].as_str() == Some(ban) {
            eprintln!(
                "Bộ dữ liệu vbpl chưa đổi (bản {}, {ngay_chup}); bỏ qua.",
                ban.get(..8).unwrap_or(ban)
            );
            return Ok(());
        }
    }
    let ds = doc_metadata(&tai(&may, &o.kho_tam, ban, "metadata.parquet")?)?;
    let toan_van = match o.chi_tinh_trang {
        true => None,
        false => Some(tai(&may, &o.kho_tam, ban, "content.parquet")?),
    };

    let dong = bang_tinh_trang(&ds);
    let mut tsv = String::from(
        "# so_ky_hieu\tngay_ban_hanh\ttinh_trang\tngay_het_hieu_luc\tma_vbpl (sinh bởi luat vbpl)\n",
    );
    for d in &dong {
        tsv.push_str(d);
        tsv.push('\n');
    }
    std::fs::create_dir_all(root.join(crate::vbpl::DIR))?;
    write_if_changed(
        &root.join(crate::vbpl::DIR).join("tinh-trang.tsv"),
        tsv.as_bytes(),
    )?;
    eprintln!("Tình trạng hiệu lực: {} văn bản trung ương", dong.len());

    if let Some(p) = toan_van {
        nap_toan_van(root, o, ds, &p, ban, chup)?;
    }
    write_json(
        &nguon_f,
        &Nguon {
            bo_du_lieu: GOC,
            giay_phep: "CC BY 4.0 (Thịnh Ngô); nguồn gốc vbpl.vn, Bộ Tư pháp",
            ban,
            ngay_cap_nhat: ngay_chup,
            so_tinh_trang: dong.len(),
        },
    )
}

fn nap_toan_van(
    root: &Path,
    o: &NapOpts,
    ds: Vec<Dong>,
    parquet: &Path,
    ban: &str,
    chup: &str,
) -> Result<()> {
    let (co, trong) = kho_dang_co(root)?;
    let can_loai =
        |l: &str| LOAI.contains(&l) && o.loai.is_empty() || o.loai.iter().any(|x| x == l);
    let mut chon: HashMap<String, Dong> = HashMap::new();
    for d in ds {
        let nbh = ngay_iso(&d.ngay_ban_hanh);
        let k = khoa(&d.so, &nbh);
        if nbh.is_empty()
            || co.contains(&k)
            || root.join("raw/vbpl").join(&d.id).join("meta.json").exists()
        {
            continue;
        }
        let con = matches!(
            ma_tinh_trang(&d.tinh_trang),
            Some("con" | "het_mot_phan" | "chua")
        );
        if d.loai != BAN_DICH && (trong.contains(&k) || con && can_loai(&d.loai)) {
            chon.insert(d.id.clone(), d);
        }
    }
    let mut moi: BTreeMap<String, usize> = BTreeMap::new();
    let mut bo: BTreeMap<&str, usize> = BTreeMap::new();
    if !chon.is_empty() {
        doc_parquet(parquet, ["id", "content_html"], |[id, h]| {
            let Some(d) = chon.remove(&id) else {
                return Ok(());
            };
            match du_noi_dung(&chu_thuan(&h)) {
                Ok(()) => {
                    ghi_van_ban(root, &d, &h, ban, chup)?;
                    *moi.entry(d.loai).or_default() += 1;
                }
                Err(ly_do) => *bo.entry(ly_do).or_default() += 1,
            }
            Ok(())
        })?;
    }
    if !chon.is_empty() {
        bo.insert("không có nội dung", chon.len());
    }
    eprintln!(
        "Nạp toàn văn: {} văn bản {moi:?}",
        moi.values().sum::<usize>()
    );
    eprintln!(
        "Bỏ, không đủ nội dung: {} {bo:?}",
        bo.values().sum::<usize>()
    );
    Ok(())
}

/// Như `store::RawMeta`, nhưng `fetched_at` giữ nguyên chuỗi của nguồn.
#[derive(Serialize)]
struct Meta<'a> {
    source: &'a str,
    id: &'a str,
    url: String,
    fetched_at: &'a str,
    page_sha256: &'a str,
    attrs: BTreeMap<&'a str, &'a str>,
    files: [MetaTep<'a>; 1],
}

#[derive(Serialize)]
struct MetaTep<'a> {
    name: &'a str,
    url: String,
    path: String,
    sha256: &'a str,
    bytes: usize,
    content_type: &'a str,
}

/// Tiêu đề của vbpl.vn mở đầu bằng "Thông tư số 22/2009/TT-BTTTT ": kho để riêng loại và số hiệu.
fn trich_yeu(title: &str, loai: &str, so: &str) -> Result<String> {
    let ty = title.nfc().collect::<String>();
    let ty = ty.split_whitespace().collect::<Vec<_>>().join(" ");
    let dau = Regex::new(&format!(
        r"(?i)^{}\s+(số\s*:?\s*)?{}\s*",
        regex::escape(loai),
        regex::escape(so)
    ))?;
    let bo = dau.replace(&ty, "").trim().to_string();
    Ok(if bo.is_empty() { ty } else { bo })
}

fn ghi_van_ban(root: &Path, d: &Dong, h: &str, ban: &str, chup: &str) -> Result<()> {
    let thu_muc = root.join("raw/vbpl").join(&d.id);
    std::fs::create_dir_all(&thu_muc)?;
    std::fs::write(thu_muc.join(NOI_DUNG), h)?;
    let sha = sha256_hex(h.as_bytes());
    let so = d.so.trim();
    let ty = trich_yeu(&d.title, &d.loai, so)?;
    let loai = if d.loai == "Bộ luật" {
        "Luật"
    } else {
        &d.loai
    };
    let attrs = [
        ("Cơ quan ban hành", d.co_quan.as_str()),
        ("Loại văn bản", loai),
        ("Nguồn", TEN_NGUON),
        ("Ngày ban hành", &d.ngay_ban_hanh),
        ("Ngày hiệu lực", &d.ngay_co_hieu_luc),
        ("Người ký", &d.nguoi_ky),
        ("Số, ký hiệu", so),
        ("Trích yếu", &ty),
    ];
    let url = if d.id.bytes().all(|c| c.is_ascii_digit()) {
        format!("https://vbpl.vn/TW/Pages/vbpq-toanvan.aspx?ItemID={}", d.id)
    } else {
        "https://vbpl.vn/van-ban/trung-uong".into()
    };
    write_json(
        &thu_muc.join("meta.json"),
        &Meta {
            source: crate::vbpl::SOURCE,
            id: &d.id,
            url,
            fetched_at: chup,
            page_sha256: &sha,
            attrs: attrs
                .into_iter()
                .map(|(k, v)| (k, v.trim()))
                .filter(|(_, v)| !v.is_empty())
                .collect(),
            files: [MetaTep {
                name: NOI_DUNG,
                url: format!("{GOC}/blob/{ban}/data/content.parquet"),
                path: format!("raw/vbpl/{}/{NOI_DUNG}", d.id),
                sha256: &sha,
                bytes: h.len(),
                content_type: "text/html",
            }],
        },
    )
}

/// Gói goi/ ở bản phát hành có thể cũ hơn raw/vbpl trong git: thiếu bản trích thì văn bản mất nội
/// dung khi dựng lại. Lấy lại đúng nội dung đã ghi trong meta.json, đối chiếu sha256.
pub fn bu_goc(root: &Path, kho_tam: &Path) -> Result<()> {
    static BAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/blob/([0-9a-f]+)/").unwrap());
    let goc = root.join("raw/vbpl");
    let mut can: BTreeMap<String, HashMap<String, crate::store::FileRef>> = BTreeMap::new();
    if goc.is_dir() {
        for e in std::fs::read_dir(&goc)? {
            let ma = e?.file_name().to_string_lossy().into_owned();
            let co_ban_trich = ["data", "goi/data"].iter().any(|p| {
                root.join(p)
                    .join("van-ban")
                    .join(format!("vbpl-{ma}.json"))
                    .exists()
            });
            if co_ban_trich {
                continue;
            }
            let mp = goc.join(&ma).join("meta.json");
            let m: crate::store::RawMeta = serde_json::from_slice(&std::fs::read(&mp)?)
                .with_context(|| format!("đọc {}", mp.display()))?;
            let f = m
                .files
                .into_iter()
                .next()
                .with_context(|| format!("{} không ghi file nào", mp.display()))?;
            let co_file = f.path.as_ref().is_some_and(|p| root.join(p).exists());
            if !co_file {
                let ban = BAN
                    .captures(&f.url)
                    .with_context(|| format!("{}: url không có mã bản", mp.display()))?[1]
                    .to_string();
                can.entry(ban).or_default().insert(ma, f);
            }
        }
    }
    if can.is_empty() {
        eprintln!("Bản trích của văn bản vbpl đã đủ.");
        return Ok(());
    }
    let may = may_khach()?;
    for (ban, ds) in &can {
        let p = tai(&may, kho_tam, ban, "content.parquet")?;
        let mut n = 0;
        doc_parquet(&p, ["id", "content_html"], |[id, h]| {
            let Some(f) = ds.get(&id) else {
                return Ok(());
            };
            if f.sha256.as_deref() != Some(&sha256_hex(h.as_bytes())) {
                println!("::warning::vbpl-{id}: nội dung khác sha256 đã ghi, bỏ qua");
            } else if let Some(p) = &f.path {
                std::fs::write(root.join(p), &h)?;
                n += 1;
            }
            Ok(())
        })?;
        eprintln!("Dựng lại nội dung gốc: {n}/{} văn bản", ds.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_hieu_va_ngay() {
        assert_eq!(chuan_so(" 09/2012/tt-bxd"), "9/2012/TT-BXD");
        assert_eq!(chuan_so("'007 /CP`"), "7/CP");
        assert_eq!(chuan_so("12/2020/NÐ-CP"), "12/2020/NĐ-CP");
        assert_eq!(chuan_so("00/CP"), "0/CP");
        assert_eq!(ngay_iso("8/11/2012 "), "2012-11-08");
        for sai in ["", "31/02/2020", "01/01/1900", "2020-01-01"] {
            assert_eq!(ngay_iso(sai), "", "{sai}");
        }
    }

    #[test]
    fn lay_chu_tu_html() {
        assert_eq!(
            chu_thuan("<HEAD><title>x</title></head><header>A&nbsp;&ocirc;</header><p class=a>B\n c</p><script>if(a<b)</script>d"),
            " A ô\nB c\n d"
        );
        // Thẻ mở không có thẻ đóng thì chỉ bỏ thẻ.
        assert_eq!(chu_thuan("<style>a<br>b"), "a\nb");
    }

    #[test]
    fn du_hay_thieu() {
        let loi = "Người lao động được hưởng đủ các chế độ ".repeat(30);
        assert_eq!(du_noi_dung("Điều 1. Ngắn"), Err("quá ngắn"));
        assert_eq!(
            du_noi_dung(&"khong co dau gi ca ".repeat(60)),
            Err("sai bảng mã")
        );
        assert_eq!(du_noi_dung(&format!("Điều 1. A\nĐiều 2. B\n{loi}")), Ok(()));
        assert_eq!(
            du_noi_dung(&format!("Điều 1. A\nĐiều 3. B\n{loi}")),
            Err("thiếu điều")
        );
        assert_eq!(
            du_noi_dung(&loi),
            Err("không thấy điều, không thấy phần ký")
        );
        assert_eq!(du_noi_dung(&format!("{loi}{loi} Nơi nhận: ...")), Ok(()));
    }

    #[test]
    fn trich_yeu_bo_loai_va_so_hieu() {
        let ty = |t: &str| trich_yeu(t, "Thông tư", "22/2009/TT-BTTTT").unwrap();
        assert_eq!(ty("Thông tư số 22/2009/TT-BTTTT  Quy định X"), "Quy định X");
        assert_eq!(ty("thông tư 22/2009/tt-btttt"), "thông tư 22/2009/tt-btttt");
        assert_eq!(ty("Về việc Y"), "Về việc Y");
    }

    #[test]
    fn tinh_trang_mau_thuan_thi_bo() {
        let d = |id: &str, tt: &str, het: &str| Dong {
            id: id.into(),
            so: "1/CP".into(),
            ngay_ban_hanh: "01/02/2020".into(),
            loai: "Nghị định".into(),
            tinh_trang: tt.into(),
            ngay_het_hieu_luc: het.into(),
            ..Default::default()
        };
        let het = "Hết hiệu lực toàn bộ";
        assert_eq!(
            bang_tinh_trang(&[d("5", het, ""), d("4", het, "01/01/2021")]),
            ["1/CP\t2020-02-01\thet\t2021-01-01\t4"]
        );
        assert!(bang_tinh_trang(&[d("5", het, ""), d("4", "Còn hiệu lực", "")]).is_empty());
    }
}
