//! Luật Nhật Bản cho người Việt: nguyên văn tiếng Nhật lấy từ API e-Gov (Cơ quan Số Nhật Bản, giấy
//! phép PDL1.0), bản dịch tham khảo do kho tự soạn. Tách hẳn khỏi luật Việt Nam: dữ liệu ở
//! `data/nuoc-ngoai/jp/`, không vào `data/van-ban`, `data/catalog.json` hay chỉ mục của `/tim`.
//!
//! - `danh-muc.json`: luật cần lấy, chủ đề, tên tiếng Việt (viết tay).
//! - `luat/<khóa>.json`: nguyên văn, do `luat nhat` ghi, không sửa tay.
//! - `dich/<khóa>.txt`: bản dịch tham khảo (viết tay), xem [`doc_dich`].

use crate::http::Fetcher;
use crate::store::{sha256_hex, write_json};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const API: &str = "https://laws.e-gov.go.jp/api/2";
pub const DIR: &str = "data/nuoc-ngoai/jp";
/// Ngăn cách các ô của một hàng bảng, dùng chung cho nguyên văn và bản dịch.
pub const O_BANG: &str = " | ";

#[derive(Debug, Clone, Deserialize)]
pub struct ChuDe {
    pub khoa: String,
    pub ten: String,
    pub mo_ta: String,
}

/// Một luật cần lấy, khai trong `danh-muc.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct MucLuat {
    /// Khóa dùng làm tên file và đường dẫn trang.
    pub khoa: String,
    /// Mã luật của e-Gov, ví dụ `322AC0000000049`.
    pub ma: String,
    pub ten_vi: String,
    pub chu_de: String,
    pub mo_ta: String,
    /// Lấy bản có hiệu lực tại ngày này (yyyy-mm-dd), cho luật đã ban hành nhưng chưa thi hành.
    #[serde(default)]
    pub tai_ngay: Option<String>,
    /// Luật quá dài thì chỉ lấy các điều này (khóa điều, xem [`Dieu::khoa`]).
    #[serde(default)]
    pub trich: Vec<String>,
}

/// Câu hỏi đời thường dẫn tới điều luật; không có câu trả lời, chỉ có chỗ đọc.
#[derive(Debug, Clone, Deserialize)]
pub struct TinhHuong {
    pub hoi: String,
    pub chu_de: String,
    /// `khóa luật#khóa điều`
    pub dieu: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DanhMuc {
    pub chu_de: Vec<ChuDe>,
    pub luat: Vec<MucLuat>,
    #[serde(default)]
    pub tinh_huong: Vec<TinhHuong>,
}

/// Lần sửa đổi đã ban hành nhưng chưa có hiệu lực.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SapDoi {
    pub ngay: String,
    pub luat: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Luat {
    /// Mã nước ISO 3166-1 hai chữ. Văn bản không có trường này trong kho là luật Việt Nam.
    pub nuoc: String,
    pub ma: String,
    pub ten: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ten_tat: String,
    pub so_hieu: String,
    pub ngay_ban_hanh: String,
    /// Mã phiên bản của e-Gov: mã luật, ngày hiệu lực, mã luật sửa đổi.
    pub phien_ban: String,
    pub ngay_hieu_luc: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub luat_sua: String,
    pub nguon: String,
    pub ngay_lay: String,
    /// SHA-256 của toàn văn dạng JSON mà API trả về.
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sap_doi: Vec<SapDoi>,
    /// Chỉ trích một số điều.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trich: bool,
    pub nut: Vec<Nut>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "loai", rename_all = "snake_case")]
pub enum Nut {
    /// Tên chương, mục... `cap` từ 1.
    Muc {
        cap: u8,
        ten: String,
    },
    Dieu(Dieu),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Dieu {
    /// `36`, `36-2`; `f29` = điều 29 phụ tắc; `b1` = bảng phụ lục 1.
    pub khoa: String,
    /// Số điều như nguyên văn (第三十六条の二).
    pub so: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ten: String,
    pub dong: Vec<Dong>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Dong {
    /// `2` = khoản 2; `2.3` = điểm 3 khoản 2; `2.3.1` = điểm con; `1.b1.2` = hàng 2 của bảng.
    pub khoa: String,
    /// Số thứ tự như nguyên văn (２, 三, イ); rỗng nếu nguyên văn không ghi.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub nhan: String,
    pub chu: String,
}

impl Dieu {
    /// Dấu của nguyên văn, ghi kèm bản dịch để biết bản dịch còn khớp hay không.
    pub fn dau(&self) -> String {
        let mut s = format!("{}\n{}\n", self.so, self.ten);
        for d in &self.dong {
            let _ = writeln!(s, "{}\t{}\t{}", d.khoa, d.nhan, d.chu);
        }
        sha256_hex(s.as_bytes())[..12].to_string()
    }
}

impl Luat {
    pub fn dieu(&self) -> impl Iterator<Item = &Dieu> {
        self.nut.iter().filter_map(|n| match n {
            Nut::Dieu(d) => Some(d),
            Nut::Muc { .. } => None,
        })
    }
}

pub fn doc_danh_muc(root: &Path) -> Result<DanhMuc> {
    let p = root.join(DIR).join("danh-muc.json");
    let dm: DanhMuc =
        serde_json::from_slice(&std::fs::read(&p).with_context(|| format!("đọc {}", p.display()))?)
            .with_context(|| format!("đọc {}", p.display()))?;
    let mut da_co = HashSet::new();
    for l in &dm.luat {
        // Khóa thành tên file và đường dẫn trang.
        if l.khoa.is_empty()
            || !l
                .khoa
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            bail!("khóa luật không hợp lệ: {:?}", l.khoa);
        }
        if !da_co.insert(&l.khoa) {
            bail!("trùng khóa luật {}", l.khoa);
        }
        if !dm.chu_de.iter().any(|c| c.khoa == l.chu_de) {
            bail!("{}: không có chủ đề {}", l.khoa, l.chu_de);
        }
    }
    Ok(dm)
}

pub fn file_luat(root: &Path, khoa: &str) -> PathBuf {
    root.join(DIR).join("luat").join(format!("{khoa}.json"))
}

pub fn file_dich(root: &Path, khoa: &str) -> PathBuf {
    root.join(DIR).join("dich").join(format!("{khoa}.txt"))
}

pub fn doc_luat(root: &Path, khoa: &str) -> Result<Luat> {
    let p = file_luat(root, khoa);
    serde_json::from_slice(&std::fs::read(&p).with_context(|| format!("đọc {}", p.display()))?)
        .with_context(|| format!("đọc {}", p.display()))
}

// ---- Đọc cây văn bản của e-Gov ----

fn tag(n: &Value) -> &str {
    n["tag"].as_str().unwrap_or("")
}

fn con(n: &Value) -> &[Value] {
    n["children"].as_array().map_or(&[], |v| v.as_slice())
}

fn attr<'a>(n: &'a Value, k: &str) -> &'a str {
    n["attr"][k].as_str().unwrap_or("")
}

/// Chữ của một nút, bỏ phiên âm (`Rt`). Hai cột của một điểm cách nhau bằng dấu cách toàn khổ,
/// như bản in.
fn chu(n: &Value) -> String {
    if let Some(s) = n.as_str() {
        return s.split_whitespace().collect::<Vec<_>>().join("　");
    }
    if tag(n) == "Rt" {
        return String::new();
    }
    let sep = if con(n).iter().filter(|c| tag(c) == "Column").count() > 1 {
        "　"
    } else {
        ""
    };
    con(n).iter().map(chu).collect::<Vec<_>>().join(sep)
}

fn so_khoa(num: &str) -> String {
    num.replace('_', "-").replace(':', "~")
}

fn noi(cha: &str, con: &str) -> String {
    if cha.is_empty() {
        con.to_string()
    } else {
        format!("{cha}.{con}")
    }
}

/// Các dòng của một khoản, điểm hay bảng. `stt` đếm bảng, danh sách trong cùng một cha.
fn doc_khoi(n: &Value, khoa: &str, out: &mut Vec<Dong>) -> Result<()> {
    let mut dong = Dong {
        khoa: khoa.to_string(),
        ..Default::default()
    };
    let mut sau: Vec<Dong> = Vec::new();
    let (mut bang, mut ds) = (0, 0);
    for c in con(n) {
        let t = tag(c);
        match t {
            "ParagraphNum" | "ItemTitle" => dong.nhan = chu(c),
            "ParagraphCaption" | "ParagraphSentence" | "ItemSentence" => dong.chu += &chu(c),
            _ if t.starts_with("Subitem") && t.ends_with("Title") => dong.nhan = chu(c),
            _ if t.starts_with("Subitem") && t.ends_with("Sentence") => dong.chu += &chu(c),
            "Item" => doc_khoi(c, &noi(khoa, &so_khoa(attr(c, "Num"))), &mut sau)?,
            _ if t.starts_with("Subitem") => {
                doc_khoi(c, &noi(khoa, &so_khoa(attr(c, "Num"))), &mut sau)?
            }
            "TableStruct" => {
                bang += 1;
                doc_bang(c, &noi(khoa, &format!("b{bang}")), &mut sau)?;
            }
            "List" => {
                ds += 1;
                sau.push(Dong {
                    khoa: noi(khoa, &format!("d{ds}")),
                    nhan: String::new(),
                    chu: chu(c),
                });
            }
            _ => bail!("chưa biết đọc thẻ <{t}> trong {khoa}"),
        }
    }
    if !dong.chu.is_empty() || !dong.nhan.is_empty() {
        out.push(dong);
    }
    out.extend(sau);
    Ok(())
}

fn doc_bang(n: &Value, khoa: &str, out: &mut Vec<Dong>) -> Result<()> {
    let (mut hang, mut gc) = (0, 0);
    for c in con(n) {
        match tag(c) {
            "TableStructTitle" => out.push(Dong {
                khoa: khoa.to_string(),
                nhan: String::new(),
                chu: chu(c),
            }),
            "Table" => {
                for r in con(c) {
                    hang += 1;
                    out.push(Dong {
                        khoa: noi(khoa, &hang.to_string()),
                        nhan: String::new(),
                        chu: con(r).iter().map(chu).collect::<Vec<_>>().join(O_BANG),
                    });
                }
            }
            "Remarks" => {
                gc += 1;
                out.push(Dong {
                    khoa: noi(khoa, &format!("gc{gc}")),
                    nhan: String::new(),
                    chu: chu(c),
                });
            }
            t => bail!("chưa biết đọc thẻ <{t}> trong bảng {khoa}"),
        }
    }
    Ok(())
}

/// Bỏ ngoặc bao quanh tên điều: （労働条件の決定） → 労働条件の決定.
fn bo_ngoac(s: &str) -> String {
    s.strip_prefix('（')
        .and_then(|s| s.strip_suffix('）'))
        .unwrap_or(s)
        .to_string()
}

fn doc_dieu(n: &Value, dau: &str) -> Result<Dieu> {
    let mut d = Dieu {
        khoa: format!("{dau}{}", so_khoa(attr(n, "Num"))),
        ..Default::default()
    };
    for c in con(n) {
        match tag(c) {
            "ArticleCaption" => d.ten = bo_ngoac(&chu(c)),
            "ArticleTitle" => d.so = chu(c),
            "Paragraph" => doc_khoi(c, &so_khoa(attr(c, "Num")), &mut d.dong)?,
            "SupplNote" => d.dong.push(Dong {
                khoa: "gc".into(),
                nhan: String::new(),
                chu: chu(c),
            }),
            t => bail!("chưa biết đọc thẻ <{t}> trong điều {}", d.khoa),
        }
    }
    Ok(d)
}

fn doc_phan(n: &Value, cap: u8, dau: &str, out: &mut Vec<Nut>) -> Result<()> {
    let mut roi: Vec<Dong> = Vec::new();
    for c in con(n) {
        match tag(c) {
            "Part" | "Chapter" | "Section" | "Subsection" | "Division" => {
                doc_phan(c, cap + 1, dau, out)?
            }
            "Article" => out.push(Nut::Dieu(doc_dieu(c, dau)?)),
            // Văn bản không chia điều (thường gặp ở phụ tắc): các khoản gom vào điều số 0.
            "Paragraph" => doc_khoi(c, &so_khoa(attr(c, "Num")), &mut roi)?,
            t if t.ends_with("Title") || t == "SupplProvisionLabel" => out.push(Nut::Muc {
                cap: cap.max(1),
                ten: chu(c),
            }),
            // Bảng, mẫu biểu đính kèm phụ tắc: ít gặp, không cần cho phần tra cứu.
            t if t.starts_with("SupplProvisionAppdx") => {}
            t => bail!("chưa biết đọc thẻ <{t}> trong thân luật"),
        }
    }
    if !roi.is_empty() {
        out.push(Nut::Dieu(Dieu {
            khoa: format!("{dau}0"),
            dong: roi,
            ..Default::default()
        }));
    }
    Ok(())
}

/// Thân luật: điều khoản chính, phụ tắc gốc và bảng phụ lục. Phụ tắc của từng luật sửa đổi không
/// lấy (chủ yếu là điều khoản chuyển tiếp), trang luật có ghi rõ.
pub fn doc_than(toan_van: &Value) -> Result<Vec<Nut>> {
    let than = con(toan_van)
        .iter()
        .find(|c| tag(c) == "LawBody")
        .context("thiếu LawBody")?;
    let mut out = Vec::new();
    let mut bang = 0;
    for c in con(than) {
        match tag(c) {
            "MainProvision" => doc_phan(c, 0, "", &mut out)?,
            "SupplProvision" if attr(c, "AmendLawNum").is_empty() => doc_phan(c, 1, "f", &mut out)?,
            "AppdxTable" => {
                bang += 1;
                let mut d = Dieu {
                    khoa: format!("b{bang}"),
                    ..Default::default()
                };
                let mut so = 0;
                for x in con(c) {
                    match tag(x) {
                        "AppdxTableTitle" => d.so = chu(x),
                        "RelatedArticleNum" => d.ten = bo_ngoac(&chu(x)),
                        "TableStruct" => {
                            so += 1;
                            doc_bang(x, &so.to_string(), &mut d.dong)?;
                        }
                        "Item" => {
                            doc_khoi(x, &format!("m{}", so_khoa(attr(x, "Num"))), &mut d.dong)?
                        }
                        "Remarks" => d.dong.push(Dong {
                            khoa: "gc".into(),
                            nhan: String::new(),
                            chu: chu(x),
                        }),
                        t => bail!("chưa biết đọc thẻ <{t}> trong bảng phụ lục {bang}"),
                    }
                }
                out.push(Nut::Dieu(d));
            }
            _ => {}
        }
    }
    let mut da_co = HashSet::new();
    for n in &out {
        if let Nut::Dieu(d) = n {
            if !da_co.insert(d.khoa.clone()) {
                bail!("trùng khóa điều {}", d.khoa);
            }
            let mut k = HashSet::new();
            if let Some(x) = d.dong.iter().find(|x| !k.insert(&x.khoa)) {
                bail!("điều {}: trùng khóa dòng {}", d.khoa, x.khoa);
            }
        }
    }
    Ok(out)
}

/// Giữ các điều trong `trich` cùng tên chương, mục chứa chúng.
fn cat_trich(nut: Vec<Nut>, trich: &[String]) -> Result<Vec<Nut>> {
    let can: HashSet<&str> = trich.iter().map(String::as_str).collect();
    let mut cho: Vec<(u8, Nut)> = Vec::new();
    let mut out = Vec::new();
    let mut thay = 0;
    for n in nut {
        match n {
            Nut::Muc { cap, .. } => {
                cho.retain(|(c, _)| *c < cap);
                cho.push((cap, n));
            }
            Nut::Dieu(ref d) if can.contains(d.khoa.as_str()) => {
                thay += 1;
                // Tên chương, mục chỉ ghi một lần, trước điều đầu tiên được lấy.
                for (_, m) in cho.iter_mut() {
                    if let Nut::Muc { ten, .. } = m {
                        if !ten.is_empty() {
                            out.push(m.clone());
                        }
                    }
                    *m = Nut::Muc {
                        cap: 0,
                        ten: String::new(),
                    };
                }
                out.push(n);
            }
            Nut::Dieu(_) => {}
        }
    }
    if thay != can.len() {
        bail!("chỉ thấy {thay}/{} điều cần trích", can.len());
    }
    Ok(out)
}

/// Lấy một luật. Trả về `None` khi phiên bản và nội dung không đổi so với bản đang có.
fn lay(f: &mut Fetcher, m: &MucLuat, cu: Option<&Luat>, hom_nay: &str) -> Result<Option<Luat>> {
    let s = |x: &Value| x.as_str().unwrap_or("").to_string();
    let lich: Value = serde_json::from_str(&f.get_text(&format!("{API}/law_revisions/{}", m.ma))?)
        .context("lịch sử sửa đổi không phải JSON")?;
    let ds = lich["revisions"].as_array().context("thiếu revisions")?;
    // Danh sách xếp mới trước. Gọi thẳng mã phiên bản: gọi theo mã luật thì API trả 404 cho Luật
    // Bảo hiểm y tế (211AC0000000070, thử 22/12/2026) dù bản đang hiệu lực vẫn có.
    let chon = ds
        .iter()
        .find(|r| match &m.tai_ngay {
            Some(ng) => s(&r["amendment_enforcement_date"]) <= *ng,
            None => s(&r["current_revision_status"]) == "CurrentEnforced",
        })
        .context("không thấy phiên bản đang có hiệu lực")?;
    let url = format!("{API}/law_data/{}", s(&chon["law_revision_id"]));
    let v: Value =
        serde_json::from_str(&f.get_text(&url)?).context("API trả về không phải JSON")?;
    let (li, ri) = (&v["law_info"], &v["revision_info"]);
    if s(&li["law_id"]) != m.ma {
        bail!("API trả về luật khác: {}", li["law_id"]);
    }
    let tv = &v["law_full_text"];
    let mut nut = doc_than(tv)?;
    if nut.is_empty() {
        bail!("toàn văn rỗng");
    }
    if !m.trich.is_empty() {
        nut = cat_trich(nut, &m.trich)?;
    }
    let phien_ban = s(&ri["law_revision_id"]);
    let ngay_hieu_luc = s(&ri["amendment_enforcement_date"]);
    let mut sap_doi: Vec<SapDoi> = ds
        .iter()
        .filter(|r| s(&r["current_revision_status"]) == "UnEnforced")
        .map(|r| SapDoi {
            ngay: s(&r["amendment_enforcement_date"]),
            luat: s(&r["amendment_law_title"]),
        })
        .filter(|r| r.ngay > ngay_hieu_luc)
        .collect();
    sap_doi.sort_by(|a, b| (&a.ngay, &a.luat).cmp(&(&b.ngay, &b.luat)));
    sap_doi.dedup();
    let moi = Luat {
        nuoc: "JP".into(),
        ma: m.ma.clone(),
        ten: s(&ri["law_title"]),
        ten_tat: s(&ri["abbrev"]),
        so_hieu: s(&li["law_num"]),
        ngay_ban_hanh: s(&li["promulgation_date"]),
        nguon: format!("https://laws.e-gov.go.jp/law/{phien_ban}"),
        phien_ban,
        ngay_hieu_luc,
        luat_sua: s(&ri["amendment_law_title"]),
        ngay_lay: hom_nay.to_string(),
        sha256: sha256_hex(serde_json::to_string(tv)?.as_bytes()),
        sap_doi,
        trich: !m.trich.is_empty(),
        nut,
    };
    let khong_doi = cu.is_some_and(|c| {
        let mut m2 = moi.clone();
        m2.ngay_lay.clone_from(&c.ngay_lay);
        serde_json::to_value(&m2).ok() == serde_json::to_value(c).ok()
    });
    Ok((!khong_doi).then_some(moi))
}

/// Lấy các luật trong danh mục (hoặc chỉ `chi`), ghi vào `data/nuoc-ngoai/jp/luat/`.
pub fn thu(root: &Path, f: &mut Fetcher, chi: &[String]) -> Result<()> {
    let dm = doc_danh_muc(root)?;
    let hom_nay = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let (mut doi, mut loi) = (0, Vec::new());
    for m in dm
        .luat
        .iter()
        .filter(|m| chi.is_empty() || chi.contains(&m.khoa))
    {
        let cu = doc_luat(root, &m.khoa).ok();
        match lay(f, m, cu.as_ref(), &hom_nay) {
            Ok(Some(l)) => {
                doi += 1;
                write_json(&file_luat(root, &m.khoa), &l)?;
                println!("{}: {} ({} điều)", m.khoa, l.phien_ban, l.dieu().count());
            }
            Ok(None) => println!("{}: không đổi", m.khoa),
            Err(e) => {
                eprintln!("  ! {}: {e:#}", m.khoa);
                loi.push(m.khoa.clone());
            }
        }
    }
    println!("Luật Nhật: {doi} luật có thay đổi.");
    if !loi.is_empty() {
        bail!("không lấy được: {}", loi.join(", "));
    }
    Ok(())
}

// ---- Bản dịch tham khảo ----

#[derive(Debug, Clone, Default)]
pub struct DichDieu {
    /// Dấu nguyên văn lúc dịch; rỗng = chưa ghi.
    pub dau: String,
    pub ten: String,
    pub dong: HashMap<String, String>,
}

#[derive(Debug, Clone, Default)]
pub struct Dich {
    pub dieu: BTreeMap<String, DichDieu>,
    /// Tên chương, mục: nguyên văn → tiếng Việt.
    pub muc: HashMap<String, String>,
}

/// Đọc file dịch. Mỗi dòng là một trong các dạng:
///
/// ```text
/// // ghi chú
/// ~ 第一章　総則 = Chương I. Quy định chung
/// @ 36-2 1a2b3c4d5e6f     mở điều 36-2, kèm dấu nguyên văn lúc dịch
/// # Tên điều
/// 1: khoản 1
/// 1.2: điểm 2 khoản 1
/// ```
pub fn doc_dich(s: &str) -> Result<Dich> {
    let mut out = Dich::default();
    let mut dang: Option<String> = None;
    for (i, l) in s.lines().enumerate() {
        let l = l.trim();
        let n = i + 1;
        if l.is_empty() || l.starts_with("//") {
            continue;
        }
        if let Some(r) = l.strip_prefix("~ ") {
            let (a, b) = r
                .split_once(" = ")
                .with_context(|| format!("dòng {n}: thiếu \" = \""))?;
            out.muc.insert(a.trim().into(), b.trim().into());
            continue;
        }
        if let Some(r) = l.strip_prefix("@ ") {
            let mut p = r.split_whitespace();
            let k = p
                .next()
                .with_context(|| format!("dòng {n}: thiếu số điều"))?;
            let d = DichDieu {
                dau: p.next().unwrap_or("").into(),
                ..Default::default()
            };
            if out.dieu.insert(k.to_string(), d).is_some() {
                bail!("dòng {n}: dịch hai lần điều {k}");
            }
            dang = Some(k.to_string());
            continue;
        }
        let d = dang
            .as_ref()
            .and_then(|k| out.dieu.get_mut(k))
            .with_context(|| format!("dòng {n}: chưa mở điều nào"))?;
        if let Some(t) = l.strip_prefix("# ") {
            d.ten = t.trim().into();
            continue;
        }
        let (k, v) = l
            .split_once(": ")
            .filter(|(k, _)| !k.contains(' '))
            .with_context(|| format!("dòng {n}: không đọc được"))?;
        if d.dong.insert(k.into(), v.trim().into()).is_some() {
            bail!("dòng {n}: dịch hai lần dòng {k}");
        }
    }
    Ok(out)
}

pub fn doc_dich_file(root: &Path, khoa: &str) -> Result<Dich> {
    let p = file_dich(root, khoa);
    match std::fs::read_to_string(&p) {
        Ok(s) => doc_dich(&s).with_context(|| format!("đọc {}", p.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Dich::default()),
        Err(e) => Err(e).with_context(|| format!("đọc {}", p.display())),
    }
}

/// Số viết bằng chữ Hán hoặc chữ số toàn khổ trong nguyên văn, từ 2 trở lên. Bỏ số 1 vì 一 nằm
/// trong quá nhiều từ thường (一部, 同一, 一般).
fn so_trong_nhat(s: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let mut wari: Option<u64> = None;
    let (mut tong, mut khoi, mut so, mut co) = (0u64, 0u64, 0u64, false);
    for c in s.chars().chain(std::iter::once(' ')) {
        let don = match c {
            '〇' | '０' => Some(0),
            '一' | '１' => Some(1),
            '二' | '２' => Some(2),
            '三' | '３' => Some(3),
            '四' | '４' => Some(4),
            '五' | '５' => Some(5),
            '六' | '６' => Some(6),
            '七' | '７' => Some(7),
            '八' | '８' => Some(8),
            '九' | '９' => Some(9),
            _ => None,
        };
        let bac = match c {
            '十' => Some(10),
            '百' => Some(100),
            '千' => Some(1000),
            _ => None,
        };
        if let Some(d) = don {
            so = so * 10 + d;
            co = true;
        } else if let Some(b) = bac {
            khoi += so.max(1) * b;
            so = 0;
            co = true;
        } else if co && (c == '万' || c == '億') {
            tong += (khoi + so) * if c == '万' { 10_000 } else { 100_000_000 };
            (khoi, so) = (0, 0);
        } else if co && c == '割' {
            // 二割五分 là 25%, 八割 là 80%.
            wari = Some(so);
            (tong, khoi, so, co) = (0, 0, 0, false);
        } else if co {
            let v = match wari.take() {
                Some(w) if c == '分' => w * 10 + so,
                w => {
                    out.extend(w.map(|w| w * 10));
                    tong + khoi + so
                }
            };
            if v >= 2 {
                out.push(v);
            }
            (tong, khoi, so, co) = (0, 0, 0, false);
        } else if let Some(w) = wari.take() {
            out.push(w * 10);
        }
    }
    out
}

/// Số trong bản dịch: chữ số (bỏ dấu chấm hàng nghìn) và số đếm viết bằng chữ.
fn so_trong_viet(s: &str) -> HashSet<u64> {
    const CHU: [(&str, u64); 11] = [
        ("hai", 2),
        ("ba", 3),
        ("bốn", 4),
        ("tư", 4),
        ("năm", 5),
        ("sáu", 6),
        ("bảy", 7),
        ("tám", 8),
        ("chín", 9),
        ("mười", 10),
        ("đôi", 2),
    ];
    let mut out = HashSet::new();
    let s = s.to_lowercase();
    for w in s.split(|c: char| !c.is_alphanumeric() && c != '.') {
        if let Some((_, v)) = CHU.iter().find(|(t, _)| *t == w) {
            out.insert(*v);
        }
        // "300.000" là một số; "20.2" (điểm trong mã) thì tách.
        let p: Vec<&str> = w.trim_matches('.').split('.').collect();
        if p.len() > 1 && p[1..].iter().all(|x| x.len() == 3) {
            out.extend(p.concat().parse::<u64>());
        }
        for x in p {
            let so: String = x.chars().take_while(char::is_ascii_digit).collect();
            out.extend(so.parse::<u64>());
        }
    }
    out
}

/// Số có trong nguyên văn mà bản dịch không có. Phần trăm viết 百分の二十五 nên bỏ qua số 100.
pub fn so_thieu(nhat: &str, viet: &str) -> Vec<u64> {
    let co = so_trong_viet(viet);
    let mut t: Vec<u64> = so_trong_nhat(nhat)
        .into_iter()
        .filter(|n| !co.contains(n) && !(*n == 100 && nhat.contains("百分の")))
        .collect();
    t.sort_unstable();
    t.dedup();
    t
}

#[derive(Debug, Default)]
pub struct KetQuaSoat {
    pub dieu_da_dich: usize,
    pub tong_dieu: usize,
    /// Sai cấu trúc: thiếu dòng, thừa dòng, điều không có trong luật. Phải sửa.
    pub loi: Vec<String>,
    /// Nguyên văn đã đổi sau khi dịch: trang vẫn hiện, kèm cảnh báo.
    pub cu: Vec<String>,
    /// Số có trong nguyên văn mà không thấy ở bản dịch: cần người đọc lại.
    pub ngo: Vec<String>,
}

/// Soát bản dịch với nguyên văn đang có trong kho.
pub fn soat(root: &Path) -> Result<KetQuaSoat> {
    let dm = doc_danh_muc(root)?;
    let mut k = KetQuaSoat::default();
    let mut co_dieu: HashMap<String, HashSet<String>> = HashMap::new();
    for m in &dm.luat {
        let l = doc_luat(root, &m.khoa)?;
        let d = doc_dich_file(root, &m.khoa)?;
        let dieu: HashMap<&str, &Dieu> = l.dieu().map(|x| (x.khoa.as_str(), x)).collect();
        k.tong_dieu += dieu.len();
        k.dieu_da_dich += d.dieu.len();
        co_dieu.insert(m.khoa.clone(), dieu.keys().map(|x| x.to_string()).collect());
        for (so, dd) in &d.dieu {
            let ten = format!("{}#{so}", m.khoa);
            let Some(goc) = dieu.get(so.as_str()) else {
                k.cu.push(format!("{ten}: không còn trong nguyên văn"));
                continue;
            };
            if dd.dau != goc.dau() {
                k.cu.push(format!("{ten}: nguyên văn khác lúc dịch"));
                continue;
            }
            if dd.ten.is_empty() {
                k.loi.push(format!("{ten}: thiếu tên điều"));
            }
            let khoa: HashSet<&str> = goc.dong.iter().map(|x| x.khoa.as_str()).collect();
            for x in dd.dong.keys().filter(|x| !khoa.contains(x.as_str())) {
                k.loi.push(format!("{ten}: thừa dòng {x}"));
            }
            for g in &goc.dong {
                let Some(v) = dd.dong.get(&g.khoa) else {
                    k.loi.push(format!("{ten}: thiếu dòng {}", g.khoa));
                    continue;
                };
                if g.chu.matches(O_BANG).count() != v.matches(O_BANG).count() {
                    k.loi.push(format!("{ten} dòng {}: khác số ô bảng", g.khoa));
                }
                let t = so_thieu(&g.chu, v);
                if !t.is_empty() {
                    k.ngo
                        .push(format!("{ten} dòng {}: không thấy số {t:?}", g.khoa));
                }
            }
        }
    }
    for t in &dm.tinh_huong {
        for x in &t.dieu {
            let co = x
                .split_once('#')
                .is_some_and(|(l, d)| co_dieu.get(l).is_some_and(|s| s.contains(d)));
            if !co {
                k.loi
                    .push(format!("tình huống {:?}: không có điều {x}", t.hoi));
            }
        }
    }
    k.loi.sort();
    Ok(k)
}

/// Ghi dấu nguyên văn hiện tại vào các điều chưa có dấu trong file dịch (điều vừa dịch xong). Điều
/// đã có dấu thì giữ, để không vô tình che việc nguyên văn đã đổi.
pub fn ghi_dau(root: &Path) -> Result<usize> {
    let mut n = 0;
    for m in &doc_danh_muc(root)?.luat {
        let p = file_dich(root, &m.khoa);
        let Ok(s) = std::fs::read_to_string(&p) else {
            continue;
        };
        let l = doc_luat(root, &m.khoa)?;
        let dau: HashMap<&str, String> = l.dieu().map(|d| (d.khoa.as_str(), d.dau())).collect();
        let mut out = String::with_capacity(s.len());
        for d in s.lines() {
            match d.trim_end().strip_prefix("@ ").and_then(|k| dau.get(k)) {
                Some(h) => {
                    n += 1;
                    let _ = writeln!(out, "{} {h}", d.trim_end());
                }
                None => {
                    let _ = writeln!(out, "{d}");
                }
            }
        }
        crate::store::write_if_changed(&p, out.as_bytes())?;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn n(tag: &str, attr: Value, con: Vec<Value>) -> Value {
        json!({"tag": tag, "attr": attr, "children": con})
    }
    fn cau(s: &str) -> Value {
        n("Sentence", json!({}), vec![json!(s)])
    }

    fn mau() -> Value {
        n(
            "Law",
            json!({}),
            vec![n(
                "LawBody",
                json!({}),
                vec![
                    n(
                        "MainProvision",
                        json!({}),
                        vec![n(
                            "Chapter",
                            json!({"Num": "1"}),
                            vec![
                                n("ChapterTitle", json!({}), vec![json!("第一章　総則")]),
                                n(
                                    "Article",
                                    json!({"Num": "36_2"}),
                                    vec![
                                        n("ArticleCaption", json!({}), vec![json!("（時間外）")]),
                                        n("ArticleTitle", json!({}), vec![json!("第三十六条の二")]),
                                        n(
                                            "Paragraph",
                                            json!({"Num": "1"}),
                                            vec![
                                                n("ParagraphNum", json!({}), vec![]),
                                                n(
                                                    "ParagraphSentence",
                                                    json!({}),
                                                    vec![
                                                        cau("甲は"),
                                                        n(
                                                            "Ruby",
                                                            json!({}),
                                                            vec![
                                                                json!("乙"),
                                                                n(
                                                                    "Rt",
                                                                    json!({}),
                                                                    vec![json!("おつ")],
                                                                ),
                                                            ],
                                                        ),
                                                    ],
                                                ),
                                                n(
                                                    "Item",
                                                    json!({"Num": "1"}),
                                                    vec![
                                                        n(
                                                            "ItemTitle",
                                                            json!({}),
                                                            vec![json!("一")],
                                                        ),
                                                        n(
                                                            "ItemSentence",
                                                            json!({}),
                                                            vec![
                                                                n(
                                                                    "Column",
                                                                    json!({}),
                                                                    vec![cau("丙")],
                                                                ),
                                                                n(
                                                                    "Column",
                                                                    json!({}),
                                                                    vec![cau("丁")],
                                                                ),
                                                            ],
                                                        ),
                                                    ],
                                                ),
                                            ],
                                        ),
                                    ],
                                ),
                            ],
                        )],
                    ),
                    n(
                        "SupplProvision",
                        json!({}),
                        vec![
                            n("SupplProvisionLabel", json!({}), vec![json!("附　則")]),
                            n(
                                "Article",
                                json!({"Num": "29"}),
                                vec![
                                    n("ArticleTitle", json!({}), vec![json!("第二十九条")]),
                                    n(
                                        "Paragraph",
                                        json!({"Num": "1"}),
                                        vec![
                                            n("ParagraphNum", json!({}), vec![]),
                                            n("ParagraphSentence", json!({}), vec![cau("戊")]),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    n(
                        "SupplProvision",
                        json!({"AmendLawNum": "x"}),
                        vec![n("Khac", json!({}), vec![])],
                    ),
                ],
            )],
        )
    }

    #[test]
    fn doc_cay_van_ban() {
        let nut = doc_than(&mau()).unwrap();
        let d: Vec<&Dieu> = nut
            .iter()
            .filter_map(|n| match n {
                Nut::Dieu(d) => Some(d),
                _ => None,
            })
            .collect();
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].khoa.as_str(), d[0].ten.as_str()), ("36-2", "時間外"));
        assert_eq!(d[0].dong[0].chu, "甲は乙");
        assert_eq!(d[0].dong[1].khoa, "1.1");
        assert_eq!(d[0].dong[1].chu, "丙　丁");
        assert_eq!(d[1].khoa, "f29");
        // Trích một điều vẫn giữ tên chương chứa nó.
        let t = cat_trich(nut.clone(), &["36-2".into()]).unwrap();
        assert_eq!(t.len(), 2);
        assert!(cat_trich(nut, &["99".into()]).is_err());
    }

    #[test]
    fn the_la_thi_bao_loi() {
        let v = n(
            "Law",
            json!({}),
            vec![n(
                "LawBody",
                json!({}),
                vec![n(
                    "MainProvision",
                    json!({}),
                    vec![n(
                        "Article",
                        json!({"Num": "1"}),
                        vec![n("La", json!({}), vec![])],
                    )],
                )],
            )],
        );
        assert!(doc_than(&v).is_err());
    }

    #[test]
    fn doc_file_dich() {
        let d = doc_dich("// x\n~ 第一章　総則 = Chương I. Chung\n@ 36-2 abc\n# Làm thêm\n1: Bên A: bên B\n1.1: C\n").unwrap();
        assert_eq!(d.muc["第一章　総則"], "Chương I. Chung");
        assert_eq!(d.dieu["36-2"].dau, "abc");
        assert_eq!(d.dieu["36-2"].dong["1"], "Bên A: bên B");
        assert!(doc_dich("1: a").is_err());
        assert!(doc_dich("@ 1\n1: a\n1: b").is_err());
    }

    #[test]
    fn soat_so() {
        assert!(so_thieu("百分の二十五以上", "từ 25% trở lên").is_empty());
        assert!(so_thieu("三十万円以下の罰金", "phạt tiền đến 300.000 yên").is_empty());
        assert!(so_thieu("二十歳未満", "dưới 20 tuổi").is_empty());
        assert_eq!(so_thieu("三十日前", "trước 20 ngày"), vec![30]);
        assert!(so_thieu("二割五分以上五割以下", "từ 25% đến 50%").is_empty());
        assert_eq!(so_thieu("八割以上", "từ 90%"), vec![80]);
        assert!(so_thieu("前二項", "hai khoản trên").is_empty());
    }
}
