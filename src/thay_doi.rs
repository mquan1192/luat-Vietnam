//! "Thay đổi gì?": với văn bản sửa đổi, đặt điều cũ cạnh điều mới.
//!
//! Kho giữ bản gốc của từng văn bản, không giữ bản đã gộp. Muốn có đúng chữ cũ ngay trước một lần
//! sửa thì phải áp lần lượt các lần sửa đứng trước đó (xem `sua_doi`). Văn bản sửa đổi thường kể
//! các lần sửa trước ("đã được sửa đổi, bổ sung một số điều theo Luật số ..."): so danh sách đó với
//! các lần đã áp để biết còn thiếu lần nào và nói rõ với người đọc.

use crate::build::VanBan;
use crate::sua_doi::{self, gap, BanGoc, Nhom, ThayDoi};
use crate::thay_the;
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

    pub fn la_nghi_dinh(&self) -> bool {
        self.loai == "Nghị định"
    }

    /// Hai văn bản cùng cấp: luật với luật, nghị định với nghị định.
    fn cung_loai(&self, k: &Muc) -> bool {
        self.la_luat() == k.la_luat() && self.la_nghi_dinh() == k.la_nghi_dinh()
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

/// Các bản của một tên luật: (ngày ban hành, mã), cũ trước.
type CacBan = Vec<(Option<NaiveDate>, String)>;

/// Tra văn bản theo số hiệu hoặc tên luật nhắc trong một câu.
#[derive(Debug, Default)]
pub struct TraLuat {
    so: HashMap<String, String>,
    /// Tên luật đã gập dấu → các bản (ngày ban hành, mã), cũ trước. Xếp tên dài trước để "Luật Đầu
    /// tư công" không bị nhận thành "Luật Đầu tư".
    ten: Vec<(String, CacBan)>,
    thong_tin: HashMap<String, Muc>,
}

impl TraLuat {
    pub fn tu(ds: impl IntoIterator<Item = Muc>) -> Self {
        let mut t = TraLuat::default();
        let mut ten: HashMap<String, CacBan> = HashMap::new();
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
                let g = if g.starts_with("luat ")
                    || g.starts_with("bo luat ")
                    || g.starts_with("phap lenh ")
                {
                    g
                } else {
                    format!("{} {g}", gap(&m.loai))
                };
                if !g.contains("sua đoi")
                    && !g.contains("bo sung mot so")
                    && g.chars().count() <= 110
                {
                    ten.entry(g).or_default().push((m.ngay, m.id.clone()));
                }
            }
            t.thong_tin.insert(m.id.clone(), m);
        }
        t.ten = ten.into_iter().collect();
        t.ten
            .sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(&b.0)));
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

/// Một luật mới thay cả một luật cũ, đã đủ dữ liệu để so.
#[derive(Debug, Clone)]
pub struct CapThay {
    pub moi: String,
    pub cu: String,
    /// Số điều mới có điều cũ tương ứng, và tổng số điều của luật mới.
    pub ghep: usize,
    pub tong: usize,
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
    /// Luật mới thay luật cũ, mới trước.
    cap_thay: Vec<CapThay>,
}

/// So sánh của một văn bản sửa đổi với một văn bản gốc.
#[derive(Debug, Clone)]
pub struct SoSanh {
    pub goc: String,
    pub muc: Vec<ThayDoi>,
    /// Lần sửa trước được văn bản sửa đổi nhắc tới mà kho không có hoặc không đọc được (số hiệu).
    pub thieu_lan: Vec<String>,
    /// Lần sửa trước mà chính nó về sau lại bị sửa: (văn bản sửa trước, văn bản sửa tiếp nó). Máy chưa
    /// tính lần sửa tiếp đó vào chữ cũ.
    pub sua_tiep: Vec<(String, String)>,
}

/// Văn bản ít điều hơn thì so cả luật không có ích.
const DIEU_TOI_THIEU: usize = 8;

/// Bản trong kho thiếu nhiều điều, hoặc bị cụt đuôi: so sẽ báo nhầm "điều mới", "điều bỏ".
fn ban_hong(b: &BanGoc) -> bool {
    thay_the::dieu_hut(&b.dieu).len() * 20 > b.dieu.len() || thay_the::cut_duoi(&b.dieu)
}

impl KhoSua {
    /// Đọc mọi văn bản có thể sửa luật khác. `mo` nạp toàn văn theo mã.
    pub fn dung(ds: Vec<Muc>, mo: impl Fn(&str) -> Option<VanBan> + Sync) -> Self {
        let tra = TraLuat::tu(ds);
        let mut ung: Vec<&Muc> = tra
            .thong_tin
            .values()
            .filter(|m| m.so_dieu > 0 || m.la_luat())
            .filter(|m| {
                let g = gap(&m.ten);
                g.contains("sua đoi")
                    || (m.la_luat() && m.ngay >= NaiveDate::from_ymd_opt(2005, 1, 1))
            })
            .collect();
        ung.sort_by(|a, b| a.ngay.cmp(&b.ngay).then(a.id.cmp(&b.id)));
        let mut lan: Vec<LanSua> = Vec::new();
        let mut da: HashMap<(Option<NaiveDate>, String), usize> = HashMap::new();
        for m in ung {
            let Some(d) = mo(&m.id) else { continue };
            let nhom = sua_doi::doc(&d, &|s| {
                // Nghị định không sửa được luật: luật nhắc trong câu chỉ là luật mà nghị định gốc
                // hướng dẫn. Chiều ngược lại cũng vậy.
                tra.tim(s, d.ngay_ban_hanh, &d.id)
                    .into_iter()
                    .find(|id| tra.muc(id).is_some_and(|x| x.cung_loai(m)))
            });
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
        kho.tim_cap_thay(&mo);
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
                let sua_tiep = da_ap[2..]
                    .iter()
                    .flat_map(|t| {
                        self.sua_van_ban(t)
                            .filter(|c| c.id != l.id && c.ngay <= l.ngay)
                            // Sửa cả văn bản gốc nữa thì phần đó đã được áp.
                            .filter(|c| !da_ap.contains(&c.id.as_str()))
                            .map(|c| (t.to_string(), c.id.clone()))
                    })
                    .collect();
                Some(SoSanh {
                    sua_tiep,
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

    /// Luật cũ `cu` với chữ ngay trước khi luật mới `moi` ra đời, và luật mới đúng như lúc ban hành.
    pub fn hai_ban(&self, moi: &VanBan, cu: &VanBan) -> (BanGoc, BanGoc) {
        let truoc = moi.ngay_ban_hanh.and_then(|n| n.pred_opt());
        (self.gop_den(cu, truoc), BanGoc::tu(moi))
    }

    pub fn cap_thay(&self) -> &[CapThay] {
        &self.cap_thay
    }

    pub fn co_cap_thay(&self, moi: &str, cu: &str) -> bool {
        self.cap_thay.iter().any(|c| c.moi == moi && c.cu == cu)
    }

    /// Tìm các cặp văn bản mới thay văn bản cũ cùng cấp. Bỏ cặp mà một bên thiếu nhiều điều hoặc hai
    /// văn bản gần như không chung điều nào (quan hệ thay thế trong kho cũng do máy nhận, có thể nhầm).
    fn tim_cap_thay(&mut self, mo: &(impl Fn(&str) -> Option<VanBan> + Sync)) {
        let mut ung: Vec<&Muc> = self
            .tra
            .thong_tin
            .values()
            .filter(|m| (m.la_luat() || m.la_nghi_dinh()) && m.so_dieu >= DIEU_TOI_THIEU)
            .collect();
        ung.sort_by(|a, b| b.ngay.cmp(&a.ngay).then(a.id.cmp(&b.id)));
        // Hơn một nghìn cặp, mỗi cặp phải ghép từng điều: chia cho vài luồng, giữ nguyên thứ tự.
        let luong = std::thread::available_parallelism()
            .map_or(1, usize::from)
            .min(4);
        let kho = &*self;
        let ke = std::sync::atomic::AtomicUsize::new(0);
        let mut out: Vec<(usize, Vec<CapThay>)> = std::thread::scope(|s| {
            let viec: Vec<_> = (0..luong)
                .map(|_| {
                    s.spawn(|| {
                        let mut v = Vec::new();
                        loop {
                            let i = ke.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(m) = ung.get(i) else { return v };
                            v.push((i, kho.cap_cua(m, mo)));
                        }
                    })
                })
                .collect();
            viec.into_iter()
                .flat_map(|h| h.join().expect("luồng ghép văn bản bị dừng"))
                .collect()
        });
        out.sort_by_key(|x| x.0);
        self.cap_thay = out.into_iter().flat_map(|x| x.1).collect();
    }

    /// Các văn bản cũ mà `m` thay, so được từng điều.
    fn cap_cua(&self, m: &Muc, mo: &impl Fn(&str) -> Option<VanBan>) -> Vec<CapThay> {
        let mut out = Vec::new();
        let Some(d) = mo(&m.id) else { return out };
        let mut da: Vec<&str> = Vec::new();
        for q in d.quan_he.iter().filter(|q| q.loai == "thay_the") {
            // Kho có thể giữ hai bản của một số hiệu: dùng bản mà `TraLuat` đã chọn.
            let Some(cu) = self
                .tra
                .theo_so(&q.so_ky_hieu)
                .or(q.id.as_deref())
                .and_then(|i| self.tra.muc(i))
                .filter(|c| c.cung_loai(m) && c.id != m.id && !da.contains(&c.id.as_str()))
                // 02/1997/QHIX (hợp tác xã) và 02/1997/QH10 (tổ chức tín dụng) trùng khóa số hiệu.
                .filter(|c| c.so.contains("QHI") == q.so_ky_hieu.contains("QHI"))
                .filter(|c| c.so_dieu >= DIEU_TOI_THIEU && !gap(&c.ten).contains("sua đoi"))
            else {
                continue;
            };
            da.push(&cu.id);
            let Some(goc) = mo(&cu.id) else { continue };
            let (a, b) = self.hai_ban(&d, &goc);
            if ban_hong(&a) || ban_hong(&b) {
                continue;
            }
            let (n, tong) = (thay_the::ghep(&a.dieu, &b.dieu).so_cap(), b.dieu.len());
            // Nghị định lớn hay gom nhiều nghị định nhỏ: khi chỉ một phần nhỏ có điều cũ tương ứng thì
            // trang so sánh gần như toàn "chưa thấy", không giúp người đọc.
            let du = if m.la_nghi_dinh() {
                n * 4 >= tong
            } else {
                n * 5 >= tong.min(a.dieu.len())
            };
            if du {
                out.push(CapThay {
                    moi: m.id.clone(),
                    cu: cu.id.clone(),
                    ghep: n,
                    tong,
                });
            }
        }
        out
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
                // Chữ giữa chữ "Luật" gần nhất và số hiệu là tên luật; chỉ có "số" là một lần sửa.
                let g = gap(&l.can_cu[..*p]);
                let ten = ["luat ", "nghi đinh ", "phap lenh "]
                    .iter()
                    .filter_map(|k| g.rfind(k).map(|i| i + k.len()))
                    .max()
                    .map_or("", |i| g[i..].trim());
                !matches!(ten.trim_end_matches('.'), "so" | "") && !ten.contains(['/', ',', ';'])
            })
            .map_or(ds.len(), |p| i + 1 + p);
        ds[i + 1..het]
            .iter()
            .filter(|(_, k)| k.ends_with("/QH") || k.ends_with("/NĐ"))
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

/// Dựng `KhoSua` từ thư mục dữ liệu, gồm luật và nghị định.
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
        .filter(|m| m.la_luat() || m.la_nghi_dinh())
        .collect();
    Ok(KhoSua::dung(ds, |id| {
        crate::web::search::load_doc(root, id).ok()
    }))
}

/// Văn bản hợp nhất chính thức có trong kho: (mã, trích yếu, ngày). Của Văn phòng Quốc hội (luật) và
/// của các bộ (nghị định, thông tư).
pub fn hop_nhat(
    root: &std::path::Path,
) -> anyhow::Result<Vec<(String, String, Option<NaiveDate>)>> {
    Ok(doc_danh_muc(root)?
        .into_iter()
        .filter(|m| m.loai == "Văn bản hợp nhất" && m.so_dieu > 0)
        .map(|m| (m.id, m.trich_yeu, m.ngay_ban_hanh))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sua_doi::Viec;

    fn vb(
        id: &str,
        so: &str,
        loai: &str,
        ten: &str,
        ngay: &str,
        can_cu: &str,
        dieu: &[(&str, &str, &[&str])],
    ) -> VanBan {
        let mut ct = vec![
            serde_json::json!({"kind": "mo_dau", "so": "", "tieu_de": "", "noi_dung": [can_cu]}),
        ];
        for (so, ten, dong) in dieu {
            ct.push(
                serde_json::json!({"kind": "dieu", "so": so, "tieu_de": ten, "noi_dung": dong}),
            );
        }
        serde_json::from_value(serde_json::json!({
            "id": id, "so_ky_hieu": so, "loai": loai, "co_quan": "QUỐC HỘI",
            "ngay_ban_hanh": ngay, "trich_yeu": ten,
            "nguon": {"ten": "Công báo", "url": "https://example.invalid/", "fetched_at": "2026-12-13T05:00:00Z", "page_sha256": "ab", "files": []},
            "kb_path": "kb/x.md", "so_dieu": dieu.len(), "cau_truc": ct
        }))
        .expect("văn bản mẫu")
    }

    fn kho(ds: &[VanBan]) -> KhoSua {
        let muc = ds
            .iter()
            .map(|d| Muc {
                id: d.id.clone(),
                so: d.so_ky_hieu.clone(),
                loai: d.loai.clone(),
                ten: d.trich_yeu.clone(),
                ngay: d.ngay_ban_hanh,
                so_dieu: d.so_dieu,
            })
            .collect();
        KhoSua::dung(muc, |id| ds.iter().find(|d| d.id == id).cloned())
    }

    fn goc() -> VanBan {
        vb(
            "goc",
            "10/2015/QH13",
            "Luật",
            "Luật Du lịch",
            "2015-06-01",
            "",
            &[
                (
                    "1",
                    "Phạm vi điều chỉnh",
                    &["Luật này quy định về du lịch."],
                ),
                (
                    "5",
                    "Chính sách",
                    &[
                        "1. Nhà nước hỗ trợ du lịch.",
                        "2. Bộ Du lịch có trách nhiệm:",
                        "a) Lập quy hoạch;",
                        "b) Kiểm tra cơ sở lưu trú.",
                        "3. Khen thưởng.",
                    ],
                ),
            ],
        )
    }

    /// Lần sửa sau phải thấy chữ của lần sửa trước, không phải chữ của bản gốc.
    #[test]
    fn chu_cu_la_chu_ngay_truoc_lan_sua() {
        let ds = [
            goc(),
            vb("s1", "20/2018/QH14", "Luật", "Luật Sửa đổi, bổ sung một số điều của Luật Du lịch", "2018-06-01", "", &[(
                "1",
                "Sửa đổi, bổ sung một số điều của Luật Du lịch",
                &["1. Sửa đổi, bổ sung khoản 1 Điều 5 như sau:", "“1. Nhà nước ưu tiên du lịch.”."],
            )]),
            vb("s2", "30/2020/QH14", "Luật", "Luật Sửa đổi, bổ sung một số điều của Luật Du lịch", "2020-06-01",
               "Quốc hội ban hành Luật sửa đổi, bổ sung một số điều của Luật Du lịch số 10/2015/QH13 đã được sửa đổi, bổ sung một số điều theo Luật số 20/2018/QH14 và Luật số 25/2019/QH14; Luật Đầu tư theo phương thức đối tác công tư số 64/2020/QH14.",
               &[(
                "1",
                "Sửa đổi, bổ sung một số điều của Luật Du lịch",
                &[
                    "1. Sửa đổi, bổ sung khoản 1 Điều 5 như sau:",
                    "“1. Nhà nước ưu tiên du lịch xanh.”.",
                    "2. Bãi bỏ điểm b khoản 2 Điều 5.",
                    "3. Thay thế cụm từ “Bộ Du lịch” bằng cụm từ “Bộ Văn hóa” tại khoản 2 Điều 5.",
                    "4. Bãi bỏ Điều 99.",
                ],
            )]),
        ];
        let k = kho(&ds);
        let mo = |id: &str| ds.iter().find(|d| d.id == id).cloned();
        let s = k.so_sanh("s2", mo);
        assert_eq!(s.len(), 1);
        let m = &s[0].muc;
        assert_eq!(s[0].goc, "goc");
        assert_eq!(
            m[0].cu.as_deref(),
            Some(&["1. Nhà nước ưu tiên du lịch.".to_string()][..])
        );
        assert_eq!(
            m[0].moi.as_deref(),
            Some(&["1. Nhà nước ưu tiên du lịch xanh.".to_string()][..])
        );
        assert_eq!(m[0].da_sua, ["s1"]);
        assert_eq!(m[1].lenh.viec, Viec::BaiBo);
        assert_eq!(
            m[1].cu.as_deref(),
            Some(&["b) Kiểm tra cơ sở lưu trú.".to_string()][..])
        );
        assert!(
            m[2].moi
                .iter()
                .flatten()
                .any(|l| l.contains("Bộ Văn hóa có trách nhiệm")),
            "{:?}",
            m[2]
        );
        // Điều không có trong bản gốc: giữ câu lệnh và nói lý do, không lặng lẽ bỏ qua.
        assert!(m[3].loi.is_some());
        // Lần sửa được nhắc tới mà kho không có.
        assert_eq!(s[0].thieu_lan, ["25/2019/QH14"]);
    }

    /// Luật được nêu tên không có trong kho thì không gán câu lệnh sang luật khác.
    #[test]
    fn khong_gan_nham_luat() {
        let ds = [
            goc(),
            vb(
                "s",
                "20/2018/QH14",
                "Luật",
                "Luật Sửa đổi, bổ sung một số điều của Luật Du lịch, Luật Thể thao",
                "2018-06-01",
                "",
                &[
                    (
                        "1",
                        "Sửa đổi, bổ sung một số điều của Luật Thể thao",
                        &["1. Bãi bỏ Điều 5."],
                    ),
                    (
                        "2",
                        "Sửa đổi, bổ sung một số điều của Luật Du lịch",
                        &["1. Bãi bỏ Điều 1."],
                    ),
                ],
            ),
        ];
        let k = kho(&ds);
        let l = k.theo_id("s").expect("đọc được");
        assert_eq!(l.nhom.len(), 1);
        assert_eq!(l.nhom[0].lenh.len(), 1);
        assert_eq!(l.nhom[0].lenh[0].vi_tri.dieu, "1");
    }

    const TEN_ND: &str = "Quy định về du lịch";

    fn nghi_dinh_goc() -> VanBan {
        vb(
            "goc",
            "10/2015/NĐ-CP",
            "Nghị định",
            TEN_ND,
            "2015-06-01",
            "",
            &[
                ("1", "Phạm vi", &["Nghị định này quy định về du lịch."]),
                (
                    "3",
                    "Hồ sơ",
                    &[
                        "1. Đơn đề nghị nộp tại phường.",
                        "2. Tài liệu kèm theo:",
                        "a) Bản sao giấy phép;",
                        "b) Bản vẽ mặt bằng.",
                        "3. Trả kết quả trong 10 ngày.",
                    ],
                ),
                ("5", "Kiểm tra", &["1. Kiểm tra tại phường."]),
            ],
        )
    }

    fn nghi_dinh_sua(
        id: &str,
        so: &str,
        ngay: &str,
        ten: &str,
        dieu: &[(&str, &str, &[&str])],
    ) -> VanBan {
        vb(id, so, "Nghị định", ten, ngay, "", dieu)
    }

    fn so_voi(ds: &[VanBan], id: &str) -> Vec<SoSanh> {
        kho(ds).so_sanh(id, |i| ds.iter().find(|d| d.id == i).cloned())
    }

    const SUA_10: &str = "Sửa đổi, bổ sung một số điều của Nghị định số 10/2015/NĐ-CP";

    /// Điều, khoản kể trong "(được sửa đổi tại ...)" không phải chỗ bị sửa lần này, kể cả ở dòng cha.
    #[test]
    fn dong_cha_bo_phan_ke_lich_su() {
        let ds = [
            nghi_dinh_goc(),
            nghi_dinh_sua("s", "20/2020/NĐ-CP", "2020-01-01", SUA_10, &[(
                "1",
                SUA_10,
                &[
                    "1. Sửa đổi, bổ sung một số khoản của Điều 3 (được sửa đổi, bổ sung tại khoản 7 Điều 9 Nghị định số 12/2018/NĐ-CP) như sau:",
                    "a) Sửa đổi khoản 1 như sau:",
                    "“1. Đơn đề nghị nộp qua mạng.”;",
                    "b) Bãi bỏ khoản 3.",
                ],
            )]),
        ];
        let s = so_voi(&ds, "s");
        let v: Vec<_> = s[0]
            .muc
            .iter()
            .map(|m| (m.lenh.vi_tri.nhan(), m.loi))
            .collect();
        assert_eq!(
            v,
            [
                ("khoản 1 Điều 3".to_string(), None),
                ("khoản 3 Điều 3".to_string(), None)
            ]
        );
        assert_eq!(
            s[0].muc[0].moi.as_deref(),
            Some(&["1. Đơn đề nghị nộp qua mạng.".to_string()][..])
        );
    }

    /// Một câu bãi bỏ ở hai nghị định: mỗi chỗ về đúng nghị định đứng ngay sau nó.
    #[test]
    fn mot_cau_hai_nghi_dinh() {
        let mut khac = nghi_dinh_goc();
        khac.id = "khac".into();
        khac.so_ky_hieu = "11/2015/NĐ-CP".into();
        khac.trich_yeu = "Quy định về lưu trú".into();
        let ten = "Sửa đổi, bổ sung một số điều của các Nghị định về du lịch";
        let ds = [
            nghi_dinh_goc(),
            khac,
            nghi_dinh_sua("s", "20/2020/NĐ-CP", "2020-01-01", ten, &[(
                "1",
                "Bãi bỏ một số quy định",
                &["1. Bãi bỏ khoản 3 Điều 3 của Nghị định số 10/2015/NĐ-CP và khoản 1 Điều 5 của Nghị định số 11/2015/NĐ-CP."],
            )]),
        ];
        let mut v: Vec<_> = so_voi(&ds, "s")
            .into_iter()
            .map(|x| {
                (
                    x.goc,
                    x.muc[0].lenh.vi_tri.nhan(),
                    x.muc.len(),
                    x.muc[0].loi,
                )
            })
            .collect();
        v.sort();
        assert_eq!(
            v,
            [
                ("goc".to_string(), "khoản 3 Điều 3".to_string(), 1, None),
                ("khac".to_string(), "khoản 1 Điều 5".to_string(), 1, None)
            ]
        );
    }

    /// Nghị định không sửa được luật: luật nhắc trong câu chỉ là luật được hướng dẫn.
    #[test]
    fn nghi_dinh_khong_sua_luat() {
        let ten =
            "Sửa đổi, bổ sung một số điều của Nghị định số 99/2016/NĐ-CP hướng dẫn Luật Du lịch";
        let ds = [
            goc(),
            nghi_dinh_sua(
                "s",
                "20/2020/NĐ-CP",
                "2020-01-01",
                ten,
                &[("1", ten, &["1. Bãi bỏ khoản 3 Điều 5."])],
            ),
        ];
        assert!(so_voi(&ds, "s").is_empty());
    }

    /// Lần sửa trước về sau lại bị sửa mà không đụng văn bản gốc: phải nói ra, vì chữ cũ có thể sai.
    #[test]
    fn bao_lan_sua_truoc_bi_sua_tiep() {
        let sua = |id: &str, so: &str, ngay: &str, cua: &str, lenh: &[&str]| {
            let ten = format!("Sửa đổi, bổ sung một số điều của Nghị định số {cua}");
            nghi_dinh_sua(id, so, ngay, &ten, &[("1", &ten, lenh)])
        };
        let ds = [
            nghi_dinh_goc(),
            sua(
                "s1",
                "12/2016/NĐ-CP",
                "2016-01-01",
                "10/2015/NĐ-CP",
                &["1. Bãi bỏ khoản 3 Điều 3."],
            ),
            sua(
                "s2",
                "14/2018/NĐ-CP",
                "2018-01-01",
                "12/2016/NĐ-CP",
                &["1. Bãi bỏ khoản 1 Điều 1."],
            ),
            sua(
                "s3",
                "20/2020/NĐ-CP",
                "2020-01-01",
                "10/2015/NĐ-CP",
                &["1. Bãi bỏ khoản 1 Điều 5."],
            ),
        ];
        let s = so_voi(&ds, "s3");
        assert_eq!(s[0].sua_tiep, [("s1".to_string(), "s2".to_string())]);
        assert!(so_voi(&ds, "s1")[0].sua_tiep.is_empty(), "s2 ra sau s1");
    }

    /// Đổi cụm từ ở cả nghị định: mỗi điều có cụm đó là một chỗ sửa. Phụ lục đếm riêng.
    #[test]
    fn doi_cum_tu_ca_nghi_dinh_va_phu_luc() {
        let ds = [
            nghi_dinh_goc(),
            nghi_dinh_sua("s", "20/2020/NĐ-CP", "2020-01-01", SUA_10, &[(
                "1",
                SUA_10,
                &[
                    "1. Thay thế cụm từ “phường” bằng cụm từ “xã” tại Nghị định số 10/2015/NĐ-CP.",
                    "2. Thay thế Phụ lục I ban hành kèm theo Nghị định số 10/2015/NĐ-CP.",
                ],
            )]),
        ];
        let s = so_voi(&ds, "s");
        let v: Vec<_> = s[0]
            .muc
            .iter()
            .filter(|m| m.loi.is_none())
            .map(|m| m.lenh.vi_tri.dieu.as_str())
            .collect();
        assert_eq!(v, ["3", "5"]);
        assert_eq!(s[0].muc.iter().filter(|m| m.la_phu_luc()).count(), 1);
    }

    #[test]
    fn so_hieu_ocr() {
        assert_eq!(khoa_so("Luật số 041/2024/QHI5")[0].1, "41/2024/QH");
        assert_eq!(khoa_so("Nghị định 168/2024/NĐ-CP")[0].1, "168/2024/NĐ");
    }
}
