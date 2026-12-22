//! "Thay đổi gì?": với văn bản sửa đổi, đặt điều cũ cạnh điều mới.
//!
//! Kho giữ bản gốc của từng văn bản, không giữ bản đã gộp. Muốn có đúng chữ cũ ngay trước một lần
//! sửa thì phải áp lần lượt các lần sửa đứng trước đó (xem `sua_doi`). Văn bản sửa đổi thường kể
//! các lần sửa trước ("đã được sửa đổi, bổ sung một số điều theo Luật số ..."): so danh sách đó với
//! các lần đã áp để biết còn thiếu lần nào và nói rõ với người đọc.

use crate::build::VanBan;
use crate::sua_doi::{self, gap, BanGoc, Nhom, ThayDoi};
use chrono::NaiveDate;
use regex::Regex;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Thông tin tối thiểu của một văn bản trong danh mục.
#[derive(Debug, Clone)]
pub struct Muc {
    pub id: String,
    pub so: String,
    pub loai: String,
    pub ten: String,
    pub ngay: Option<NaiveDate>,
    pub so_dieu: usize,
}

impl Muc {
    fn la_luat(&self) -> bool {
        matches!(self.loai.as_str(), "Luật" | "Bộ luật" | "Pháp lệnh")
    }
}

/// Khóa số hiệu của luật và nghị định: "41/2024/QH", chịu được lỗi OCR ở đuôi ("QHI5", "QHi15").
fn khoa_so(s: &str) -> Vec<(usize, String)> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(r"(?i)\b(\d{1,4})\s?[/⁄]\s?((?:19|20)\d{2})\s?[/⁄]\s?(QH|N[ĐD]|UBTVQH|PL)")
            .expect("biểu thức chính quy viết sẵn")
    });
    r.captures_iter(s)
        .map(|c| {
            let so = c[1].trim_start_matches('0').to_string();
            let duoi = c[3].to_uppercase().replace('D', "Đ");
            (
                c.get(0).map_or(0, |m| m.start()),
                format!("{so}/{}/{duoi}", &c[2]),
            )
        })
        .collect()
}

/// Tra văn bản theo số hiệu hoặc tên luật nhắc trong một câu.
#[derive(Debug, Default)]
pub struct TraLuat {
    so: HashMap<String, String>,
    /// Tên luật đã gập dấu → các bản (ngày ban hành, mã), cũ trước. Xếp tên dài trước để "Luật Đầu
    /// tư công" không bị nhận thành "Luật Đầu tư".
    ten: Vec<(String, Vec<(Option<NaiveDate>, String)>)>,
    thong_tin: HashMap<String, Muc>,
}

impl TraLuat {
    pub fn tu(ds: impl IntoIterator<Item = Muc>) -> Self {
        let mut t = TraLuat::default();
        let mut ten: HashMap<String, Vec<(Option<NaiveDate>, String)>> = HashMap::new();
        let mut ds: Vec<Muc> = ds
            .into_iter()
            .filter(|m| m.la_luat() || m.loai == "Nghị định")
            .collect();
        // Cùng số hiệu có nhiều bản: giữ bản tách được nhiều điều nhất; Công báo trước.
        ds.sort_by(|a, b| {
            (b.so_dieu.min(1), b.id.starts_with("congbao"), b.so_dieu)
                .cmp(&(a.so_dieu.min(1), a.id.starts_with("congbao"), a.so_dieu))
                .then(a.id.cmp(&b.id))
        });
        for m in ds {
            if let Some((_, k)) = khoa_so(&m.so).into_iter().next() {
                if t.so.contains_key(&k) {
                    continue;
                }
                t.so.insert(k, m.id.clone());
            }
            if m.la_luat() {
                let g = gap(m.ten.trim().trim_end_matches('.'));
                let g = if g.starts_with("luat ") || g.starts_with("bo luat ") || g.starts_with("phap lenh ") {
                    g
                } else {
                    format!("{} {g}", gap(&m.loai))
                };
                if !g.contains("sua đoi") && !g.contains("bo sung mot so") && g.chars().count() <= 110 {
                    ten.entry(g).or_default().push((m.ngay, m.id.clone()));
                }
            }
            t.thong_tin.insert(m.id.clone(), m);
        }
        t.ten = ten.into_iter().collect();
        t.ten.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(&b.0)));
        for (_, v) in &mut t.ten {
            v.sort();
        }
        t
    }

    pub fn muc(&self, id: &str) -> Option<&Muc> {
        self.thong_tin.get(id)
    }

    /// Mã văn bản mang số hiệu này (chỉ luật và nghị định).
    pub fn theo_so(&self, so: &str) -> Option<&str> {
        let k = khoa_so(so).into_iter().next()?.1;
        self.so.get(&k).map(String::as_str)
    }

    /// Các văn bản nhắc trong `s`, theo thứ tự xuất hiện. `truoc`: chỉ lấy bản ban hành không sau
    /// ngày này; `tru`: mã phải bỏ qua. Tên luật đi liền số hiệu thì lấy theo số hiệu.
    pub fn tim(&self, s: &str, truoc: Option<NaiveDate>, tru: &str) -> Vec<String> {
        let g = gap(s);
        let mut thay: Vec<(usize, usize, Option<String>)> = Vec::new();
        for (ten, ban) in &self.ten {
            for (i, m) in g.match_indices(ten.as_str()) {
                let het = i + m.len();
                let chu = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
                if chu(g[..i].chars().next_back())
                    || chu(g[het..].chars().next())
                    || thay.iter().any(|(a, b, _)| i < *b && het > *a)
                {
                    continue;
                }
                let id = ban
                    .iter()
                    .rev()
                    .find(|(n, id)| id != tru && (truoc.is_none() || n.is_none() || *n <= truoc))
                    .map(|x| x.1.clone());
                thay.push((i, het, id));
            }
        }
        for (i, k) in khoa_so(&g.to_uppercase()) {
            let id = self.so.get(&k).cloned();
            // "Luật Đầu tư số 143/2025/QH15": số hiệu quyết định, bỏ kết quả theo tên ngay trước.
            // Nhưng số hiệu trỏ tới văn bản mang tên khác thì số đã bị đọc sai (OCR "95" thành
            // "93"): tin tên luật, hoặc bỏ qua nếu tên đó kho không có.
            let ten_ngay_truoc = thay
                .iter()
                .position(|(_, b, _)| *b <= i && g[*b..i].trim().trim_end_matches('.') == "so");
            let lech = id.as_deref().and_then(|x| self.muc(x)).is_some_and(|m| {
                let ten = gap(m.ten.trim().trim_end_matches('.'));
                let truoc = g[..i].rsplit("luat ").next().unwrap_or("").trim();
                m.la_luat()
                    && !g.contains(&ten)
                    && !truoc.is_empty()
                    && !matches!(truoc.trim_end_matches('.'), "so" | "nay so")
                    && truoc.ends_with("so")
            });
            if lech {
                continue;
            }
            if let Some(p) = ten_ngay_truoc {
                thay.remove(p);
            }
            thay.push((i, i, id));
        }
        thay.sort_by_key(|x| x.0);
        thay.into_iter()
            .filter_map(|x| x.2)
            .filter(|id| id != tru)
            .collect()
    }
}

/// Một văn bản sửa đổi đã đọc.
#[derive(Debug, Clone)]
pub struct LanSua {
    pub id: String,
    pub ngay: Option<NaiveDate>,
    pub nhom: Vec<Nhom>,
    /// Đoạn "Quốc hội ban hành Luật sửa đổi ... đã được sửa đổi, bổ sung theo Luật số ...".
    can_cu: String,
}

/// Mọi lần sửa đổi trong kho.
#[derive(Debug, Default)]
pub struct KhoSua {
    pub tra: TraLuat,
    /// Cũ trước.
    lan: Vec<LanSua>,
    /// Mã văn bản sửa đổi → vị trí trong `lan`.
    theo_id: HashMap<String, usize>,
    /// Mã văn bản gốc → các lần sửa nó, cũ trước.
    theo_goc: HashMap<String, Vec<usize>>,
}

/// So sánh của một văn bản sửa đổi với một văn bản gốc.
#[derive(Debug, Clone)]
pub struct SoSanh {
    pub goc: String,
    pub muc: Vec<ThayDoi>,
    /// Lần sửa trước được văn bản sửa đổi nhắc tới mà kho không có hoặc không đọc được (số hiệu).
    pub thieu_lan: Vec<String>,
}

impl KhoSua {
    /// Đọc mọi văn bản có thể sửa luật khác. `mo` nạp toàn văn theo mã.
    pub fn dung(ds: Vec<Muc>, mo: impl Fn(&str) -> Option<VanBan>) -> Self {
        let tra = TraLuat::tu(ds);
        let mut ung: Vec<&Muc> = tra
            .thong_tin
            .values()
            .filter(|m| m.so_dieu > 0 || m.la_luat())
            .filter(|m| {
                let g = gap(&m.ten);
                g.contains("sua đoi") || (m.la_luat() && m.ngay >= NaiveDate::from_ymd_opt(2005, 1, 1))
            })
            .collect();
        ung.sort_by(|a, b| a.ngay.cmp(&b.ngay).then(a.id.cmp(&b.id)));
        let mut lan: Vec<LanSua> = Vec::new();
        let mut da: HashMap<(Option<NaiveDate>, String), usize> = HashMap::new();
        for m in ung {
            let Some(d) = mo(&m.id) else { continue };
            let nhom = sua_doi::doc(&d, &|s| tra.tim(s, d.ngay_ban_hanh, &d.id).into_iter().next());
            if nhom.is_empty() {
                continue;
            }
            // Cùng một văn bản có hai bản ghi số hiệu khác nhau (bản scan đọc sai số): giữ một bản.
            let k = (m.ngay, gap(m.ten.trim().trim_end_matches('.')));
            let ocr = d.ghi_chu.as_deref().is_some_and(|g| g.contains("OCR"));
            let moi = LanSua {
                id: m.id.clone(),
                ngay: m.ngay,
                nhom,
                can_cu: d
                    .cau_truc
                    .iter()
                    .take_while(|n| n.kind != crate::structure::Kind::Dieu)
                    .flat_map(|n| n.noi_dung.iter())
                    .filter(|l| gap(l).contains("ban hanh"))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n"),
            };
            match da.get(&k) {
                Some(_) if ocr => {}
                Some(&i) => lan[i] = moi,
                None => {
                    da.insert(k, lan.len());
                    lan.push(moi);
                }
            }
        }
        let mut kho = KhoSua {
            tra,
            ..KhoSua::default()
        };
        for (i, l) in lan.iter().enumerate() {
            kho.theo_id.insert(l.id.clone(), i);
            for n in &l.nhom {
                let v = kho.theo_goc.entry(n.dich.clone()).or_default();
                if !v.contains(&i) {
                    v.push(i);
                }
            }
        }
        kho.lan = lan;
        kho
    }

    pub fn lan_sua(&self) -> &[LanSua] {
        &self.lan
    }

    pub fn theo_id(&self, id: &str) -> Option<&LanSua> {
        self.theo_id.get(id).map(|&i| &self.lan[i])
    }

    /// Các lần sửa một văn bản gốc, cũ trước.
    pub fn sua_van_ban(&self, goc: &str) -> impl Iterator<Item = &LanSua> {
        self.theo_goc
            .get(goc)
            .into_iter()
            .flatten()
            .map(|&i| &self.lan[i])
    }

    /// Đặt chữ cũ cạnh chữ mới cho từng văn bản gốc mà `id` sửa.
    pub fn so_sanh(&self, id: &str, mo: impl Fn(&str) -> Option<VanBan>) -> Vec<SoSanh> {
        let Some(l) = self.theo_id(id) else {
            return Vec::new();
        };
        l.nhom
            .iter()
            .filter_map(|n| {
                let goc = mo(&n.dich)?;
                let mut ban = BanGoc::tu(&goc);
                let mut da_ap = vec![l.id.as_str(), n.dich.as_str()];
                for t in self.sua_van_ban(&n.dich) {
                    if t.id == l.id {
                        break;
                    }
                    da_ap.push(&t.id);
                    for x in t.nhom.iter().filter(|x| x.dich == n.dich) {
                        ban.ap(&t.id, &x.lenh);
                    }
                }
                Some(SoSanh {
                    goc: n.dich.clone(),
                    muc: ban.ap(&l.id, &n.lenh),
                    thieu_lan: self.thieu_lan(l, &n.dich, &da_ap),
                })
            })
            .collect()
    }

    /// Bản gốc sau khi áp mọi lần sửa ban hành không sau `den`; dùng để đối chiếu với văn bản hợp nhất.
    pub fn gop_den(&self, goc: &VanBan, den: Option<NaiveDate>) -> BanGoc {
        let mut ban = BanGoc::tu(goc);
        for t in self.sua_van_ban(&goc.id).filter(|t| t.ngay <= den) {
            for x in t.nhom.iter().filter(|x| x.dich == goc.id) {
                ban.ap(&t.id, &x.lenh);
            }
        }
        ban
    }

    /// Các lần sửa trước mà văn bản sửa đổi có nhắc nhưng chưa được áp.
    fn thieu_lan(&self, l: &LanSua, goc: &str, da_ap: &[&str]) -> Vec<String> {
        let Some(k) = self.tra.muc(goc).and_then(|m| khoa_so(&m.so).pop()) else {
            return Vec::new();
        };
        // Luật trước 2005 có số hiệu kiểu cũ không vào đây; khi đó không kết luận được gì.
        let ds = khoa_so(&l.can_cu);
        let Some(i) = ds.iter().position(|x| x.1 == k.1) else {
            return Vec::new();
        };
        // Danh sách của văn bản gốc này kéo tới tên luật tiếp theo ("..., Luật Du lịch số ...").
        let het = ds[i + 1..]
            .iter()
            .position(|(p, _)| {
                let truoc = &l.can_cu[..*p];
                let g = gap(truoc);
                let ve: String = g.rsplit([',', ';']).next().unwrap_or("").to_string();
                let ve = ve.rsplit(" va ").next().unwrap_or("").trim().to_string();
                !matches!(ve.trim_end_matches('.'), "luat so" | "so" | "" | "nghi đinh so")
                    && !ve.contains("theo")
                    && !ve.contains("boi")
            })
            .map_or(ds.len(), |p| i + 1 + p);
        ds[i + 1..het]
            .iter()
            .filter(|(_, k)| {
                k.ends_with("/QH") || k.ends_with("/NĐ")
            })
            .filter(|(_, k)| {
                self.tra
                    .so
                    .get(k)
                    .is_none_or(|id| !da_ap.contains(&id.as_str()))
            })
            // Trả số hiệu đúng như văn bản viết ("41/2024/QH15"), không phải khóa tra.
            .map(|(p, _)| {
                l.can_cu[*p..]
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || matches!(c, '/' | '-'))
                    .collect()
            })
            .collect()
    }
}

#[derive(serde::Deserialize)]
struct MucDanhMuc {
    id: String,
    so_ky_hieu: String,
    loai: String,
    trich_yeu: String,
    ngay_ban_hanh: Option<NaiveDate>,
    so_dieu: usize,
}

fn doc_danh_muc(root: &std::path::Path) -> anyhow::Result<Vec<MucDanhMuc>> {
    #[derive(serde::Deserialize)]
    struct C {
        van_ban: Vec<MucDanhMuc>,
    }
    let c: C = serde_json::from_slice(&std::fs::read(root.join("data/catalog.json"))?)?;
    Ok(c.van_ban)
}

/// Dựng `KhoSua` từ thư mục dữ liệu (dùng cho lệnh `luat thay-doi`).
pub fn nap(root: &std::path::Path) -> anyhow::Result<KhoSua> {
    let ds = doc_danh_muc(root)?
        .into_iter()
        .map(|m| Muc {
            id: m.id,
            so: m.so_ky_hieu,
            loai: m.loai,
            ten: m.trich_yeu,
            ngay: m.ngay_ban_hanh,
            so_dieu: m.so_dieu,
        })
        .collect();
    Ok(KhoSua::dung(ds, |id| {
        crate::web::search::load_doc(root, id).ok()
    }))
}

/// Văn bản hợp nhất của Văn phòng Quốc hội: (mã, trích yếu, ngày).
pub fn hop_nhat(
    root: &std::path::Path,
) -> anyhow::Result<Vec<(String, String, Option<NaiveDate>)>> {
    Ok(doc_danh_muc(root)?
        .into_iter()
        .filter(|m| m.loai == "Văn bản hợp nhất" && m.so_ky_hieu.contains("VPQH") && m.so_dieu > 0)
        .map(|m| (m.id, m.trich_yeu, m.ngay_ban_hanh))
        .collect())
}
