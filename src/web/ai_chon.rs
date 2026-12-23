//! Khối "AI chọn": mô hình AI đọc các điều đầu của kết quả tìm, đưa 3 điều hợp câu hỏi nhất lên
//! đầu trang. Có hai cách:
//!
//! - Đọc kỹ (`crate::xep_xa` hoặc mô hình tại chỗ ở `<mô hình>/doc-ky`): mô hình lớn chuyên tiếng
//!   Việt đọc 20 điều đầu trang và các điều gần nghĩa nhất của cả kho, khoảng 30 điều, mất vài
//!   giây.
//! - Đọc nhanh (`<mô hình>/xep-lai`): mô hình nhỏ đọc 20 điều đầu trang trong khoảng 1 giây. Dùng
//!   khi không có mô hình lớn, hoặc khi mô hình lớn đang lỗi hay hàng chờ đã dài (kết quả hai
//!   trường hợp sau chỉ nhớ tạm).
//!
//! Trang `/tim` trả ngay kết quả tìm nhanh và một khung giữ chỗ; trình duyệt gọi `/tim/ai` để lấy
//! khối này. Đo trên 115 câu có đáp án (22/12/2026), điều đúng đứng đầu và trong 3 điều đầu: tìm
//! nhanh 49 và 61 (đo 21/12), đọc nhanh 61 và 73, đọc kỹ 71 và 87.

use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::hang_cho::{HangCho, Muc};
use super::search::{Filt, Hit, Results, Search};

/// Số điều đầu của trang kết quả đưa cho mô hình chấm lại.
pub const SO_UNG_VIEN: usize = 20;
/// Số điều hiện trong khối.
pub const SO_CHON: usize = 3;
/// Hằng số trộn hạng (RRF), cùng giá trị với `search::NGHIA_K`.
const K: f32 = 10.0;
/// Đọc kỹ: xét thêm chừng này điều gần nghĩa nhất của kho.
pub const SO_GAN: usize = 40;
/// Câu hỏi tiếng Anh, tiếng Nhật: điều đúng thường nằm xa hơn, nên lấy đủ chừng này điều khác nhau
/// trong `SO_XA` điều gần nghĩa nhất.
const SO_GAN_NGOAI: usize = 60;
const SO_XA: usize = 400;
/// Trọng số của hạng theo mô hình lớn khi trộn với hạng trên trang và hạng gần nghĩa.
const KY_TRONG_SO: f32 = 2.0;
/// Mô hình lớn đọc một cửa sổ chừng này ký tự của điều, chỗ có nhiều từ của câu hỏi nhất.
const CUA_SO: usize = 900;
/// Trích dẫn của điều ngoài trang đầu, tối đa chừng này ký tự (như trang kết quả).
const TRICH: usize = 240;
/// Tên văn bản đứng trước cửa sổ, tối đa chừng này ký tự.
const TEN_VB: usize = 160;
/// Mỗi điều đưa vào mô hình nhỏ tối đa chừng này ký tự (mô hình còn cắt ở `XEP_LAI_TOKEN`).
const KY_TU: usize = 2500;
/// Điểm cao nhất (logit) dưới mức này: mô hình thấy không điều nào hợp, ghi nhật ký "kem".
/// Đo 22/12/2026: 4 câu kho không có đáp án đều từ -2,02 trở xuống; 95% câu AI chọn đúng từ -2,0 trở lên.
pub const DIEM_KEM: f32 = -2.0;

/// Mô hình lớn cho điểm cao nhất từ mức này (xác suất 0,95): ghi "Khớp cao". Đo 115 câu: 72 câu đạt
/// mức này, 61 câu có điều đúng trong 3 điều chọn.
const KY_CAO: f32 = 2.944;
/// Dưới mức này (xác suất 0,2): "AI chưa chắc", ghi nhật ký "kem".
const KY_KEM: f32 = -1.386;

/// Hàng chờ của khối này: một lượt chấm mỗi lúc, tối đa 30 câu đứng chờ, nhớ 2.000 câu gần nhất.
/// Kết quả nhớ trong bộ nhớ của tiến trình, nên dữ liệu đổi (máy chủ chạy lại) thì tính lại.
const HANG: Muc = Muc {
    cho: 30,
    nho: 2000,
    bo_sau: Duration::from_secs(10),
    nho_loi: Duration::from_secs(30),
};
/// Còn hơn chừng này câu đứng chờ thì lượt này dùng mô hình nhỏ (nhanh gấp ba), để người sau không
/// phải chờ hàng phút.
const DONG: usize = 8;
/// Mỗi lần trình duyệt hỏi, máy chủ giữ kết nối tối đa chừng này để chờ kết quả.
pub const GIU_KET_NOI: Duration = Duration::from_secs(2);
/// Như trên, khi còn câu khác đứng trước: trả lời sớm để trang hiện số thứ tự.
pub const GIU_KHI_XEP: Duration = Duration::from_millis(300);

/// Hai điều cùng số có tỷ lệ từ chung từ mức này trở lên là một điều (luật và văn bản hợp nhất).
const TRUNG: f32 = 0.8;

/// Một điều được chọn.
#[derive(Debug, Clone)]
pub struct Chon {
    pub hit: Hit,
    /// Điểm của mô hình (logit; càng cao càng hợp).
    pub diem: f32,
    /// Hạng của điều này trong danh sách tìm nhanh (từ 1); None = điều ngoài trang đầu.
    pub hang_cu: Option<usize>,
}

/// Khối này được chọn bằng cách nào.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cach {
    /// Mô hình lớn.
    Ky,
    /// Mô hình nhỏ (trang không có mô hình lớn).
    Nhanh,
    /// Mô hình nhỏ làm thay vì mô hình lớn đang lỗi hoặc hàng chờ đã dài.
    DuPhong,
}

/// AI chắc tới đâu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chac {
    Cao,
    Thuong,
    Kem,
}

/// Kết quả một lượt chọn.
#[derive(Debug, Clone)]
pub struct KetQua {
    pub chon: Vec<Chon>,
    /// Thời gian chấm (mili giây), không tính lượt tìm.
    pub ms: u128,
    /// Số điều đã chấm.
    pub so_cham: usize,
    pub cach: Cach,
    pub chac: Chac,
    /// Điểm cao nhất trong các điều đã chấm.
    pub diem_cao: f32,
    /// Lượt này thiếu một phần nguồn (không so nghĩa được, câu gắn sẵn chưa nạp xong): chỉ nhớ một
    /// lúc như kết quả của mô hình dự phòng.
    pub tam: bool,
}

/// Hàm chấm: câu hỏi và các đoạn, trả điểm từng đoạn.
pub type Cham = crate::xep_xa::Cham;

pub struct AiChon {
    nhanh: Option<Cham>,
    ky: Option<Cham>,
    pub hang: HangCho<Arc<KetQua>>,
}

/// Các điều theo thứ tự trên trang kết quả (văn bản đầu nhóm, rồi từng điều trong đó).
pub fn ung_vien(r: &Results) -> Vec<Hit> {
    let tu_nhom = r.nhom.iter().flat_map(|n| n.dau.hits.iter());
    let ds: Vec<&Hit> = if r.nhom.is_empty() {
        r.hits.iter().collect()
    } else {
        tu_nhom.collect()
    };
    ds.into_iter()
        .filter(|h| h.kind == "dieu" && !h.anchor.is_empty())
        .take(SO_UNG_VIEN)
        .cloned()
        .collect()
}

/// Các văn bản đã đọc trong một lượt chọn.
type Kho = HashMap<String, crate::build::VanBan>;

/// Văn bản và điều ứng với (mã, neo); None khi không đọc được hoặc không có điều đó.
fn tim_dieu<'a>(
    data_root: &Path,
    id: &str,
    anchor: &str,
    kho: &'a mut Kho,
) -> Option<(&'a crate::build::VanBan, &'a crate::structure::Node)> {
    if !kho.contains_key(id) {
        let d = super::search::load_doc(data_root, id).ok()?;
        kho.insert(id.to_string(), d);
    }
    let d = kho.get(id)?;
    let n = d.cau_truc.iter().find(|n| {
        n.kind == crate::structure::Kind::Dieu && super::search::anchor_of(&n.so) == anchor
    })?;
    Some((d, n))
}

/// Từ để hỏi, không giúp chọn đoạn.
const TU_HOI: [&str; 21] = [
    "bao", "nhiêu", "thế", "nào", "có", "không", "được", "thì", "là", "và", "của", "cho", "khi",
    "bị", "phải", "làm", "sao", "gì", "ở", "đâu", "mấy",
];

/// Cắt điều thành các cửa sổ `CUA_SO` ký tự theo dòng, lấy cửa sổ chứa nhiều từ và cặp từ liền
/// nhau của câu hỏi nhất. Điều dài (mức phạt, danh mục) thì phần trả lời thường nằm xa đầu điều.
fn cua_so(q: &str, dong: &[String]) -> String {
    let q = q.to_lowercase();
    let tu: Vec<&str> = q
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty() && *w != "như" && !TU_HOI.contains(w))
        .collect();
    let cap: Vec<String> = tu.windows(2).map(|x| x.join(" ")).collect();
    let mut so: Vec<String> = Vec::new();
    let (mut nay, mut dai) = (String::new(), 0usize);
    for d in dong {
        let n = d.chars().count();
        if dai > 0 && dai + n > CUA_SO {
            so.push(std::mem::take(&mut nay));
            dai = 0;
        }
        nay.push(' ');
        nay.extend(d.chars().take(CUA_SO));
        dai += 1 + n.min(CUA_SO);
    }
    if !nay.is_empty() {
        so.push(nay);
    }
    let mut hay: (usize, String) = (0, String::new());
    for (i, s) in so.into_iter().enumerate() {
        let thuong = s.to_lowercase();
        let diem = tu.iter().filter(|w| thuong.contains(**w)).count()
            + 2 * cap.iter().filter(|c| thuong.contains(c.as_str())).count();
        if i == 0 || diem > hay.0 {
            hay = (diem, s);
        }
    }
    hay.1.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Chữ của một điều đưa cho mô hình nhỏ: "Điều N. Tên. Nội dung…".
fn van_dieu(data_root: &Path, id: &str, anchor: &str, kho: &mut Kho) -> String {
    tim_dieu(data_root, id, anchor, kho)
        .map(|(_, n)| {
            let s = format!(
                "Điều {}. {}. {}",
                n.so,
                n.tieu_de.trim(),
                n.noi_dung.join(" ")
            );
            let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
            s.chars().take(KY_TU).collect()
        })
        .unwrap_or_default()
}

/// Trộn hạng cũ (vị trí `i`) với hạng theo điểm mô hình; trả chỉ số theo thứ tự mới.
pub fn tron(diem: &[f32]) -> Vec<usize> {
    let mut theo_diem: Vec<usize> = (0..diem.len()).collect();
    theo_diem.sort_by(|&a, &b| diem[b].total_cmp(&diem[a]).then(a.cmp(&b)));
    let mut hang_moi = vec![0usize; diem.len()];
    for (r, &i) in theo_diem.iter().enumerate() {
        hang_moi[i] = r;
    }
    let mut tong: Vec<(f32, usize)> = (0..diem.len())
        .map(|i| {
            (
                1.0 / (K + i as f32 + 1.0) + 1.0 / (K + hang_moi[i] as f32 + 1.0),
                i,
            )
        })
        .collect();
    tong.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    tong.into_iter().map(|x| x.1).collect()
}

/// Một điều đưa cho mô hình lớn đọc.
struct UngVien {
    hit: Hit,
    /// Hạng trên trang kết quả, hạng gần nghĩa trong kho (từ 0).
    trang: Option<usize>,
    gan: Option<usize>,
    /// Chữ đưa cho mô hình.
    doc: String,
    /// Chữ của cả điều, để nhận ra điều trùng.
    van: String,
}

/// Trộn hạng theo mô hình lớn (nặng gấp `KY_TRONG_SO`) với hạng trên trang và hạng gần nghĩa.
fn tron_ky(uv: &[UngVien], diem: &[f32]) -> Vec<usize> {
    let mut theo_diem: Vec<usize> = (0..diem.len()).collect();
    theo_diem.sort_by(|&a, &b| diem[b].total_cmp(&diem[a]).then(a.cmp(&b)));
    let phan = |h: Option<usize>| h.map_or(0.0, |h| 1.0 / (K + h as f32 + 1.0));
    let mut tong: Vec<(f32, usize)> = theo_diem
        .iter()
        .enumerate()
        .map(|(r, &i)| {
            let d = KY_TRONG_SO * phan(Some(r)) + phan(uv[i].trang) + phan(uv[i].gan);
            (d, i)
        })
        .collect();
    tong.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    tong.into_iter().map(|x| x.1).collect()
}

/// Tỷ lệ từ chung của hai đoạn (Jaccard trên tập từ), 0..1.
fn giong(a: &str, b: &str) -> f32 {
    let tap = |s: &str| -> std::collections::HashSet<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(String::from)
            .collect()
    };
    let (a, b) = (tap(a), tap(b));
    let chung = a.intersection(&b).count();
    let tat_ca = a.len() + b.len() - chung;
    if tat_ca == 0 {
        0.0
    } else {
        chung as f32 / tat_ca as f32
    }
}

/// Đi theo thứ tự `thu_tu`, lấy `SO_CHON` điều có chữ và không trùng nhau.
fn lay(thu_tu: Vec<usize>, neo: &[&str], van: &[&str]) -> Vec<usize> {
    let mut giu: Vec<usize> = Vec::with_capacity(SO_CHON);
    for i in thu_tu {
        if giu.len() == SO_CHON {
            break;
        }
        let trung = giu
            .iter()
            .any(|&j| neo[i] == neo[j] && giong(van[i], van[j]) >= TRUNG);
        if !van[i].is_empty() && !trung {
            giu.push(i);
        }
    }
    giu
}

impl AiChon {
    /// Tạo khối với mô hình nhỏ và (hoặc) mô hình lớn; cần ít nhất một.
    pub fn voi(nhanh: Option<Cham>, ky: Option<Cham>) -> Result<Self> {
        anyhow::ensure!(nhanh.is_some() || ky.is_some(), "không có mô hình nào");
        Ok(AiChon {
            nhanh,
            ky,
            hang: HangCho::mo_voi("ai-chon", HANG, |kq: &Arc<KetQua>| {
                kq.tam || kq.cach == Cach::DuPhong
            })?,
        })
    }

    /// Có mô hình lớn không (khung chờ báo lâu hơn).
    pub fn doc_ky(&self) -> bool {
        self.ky.is_some()
    }

    /// Chọn các điều hợp câu hỏi nhất: `r` là trang đầu của kết quả tìm nhanh, `q` là câu đã thêm
    /// dấu, `fl` là bộ lọc của lượt tìm.
    pub fn chon(
        &self,
        data_root: &Path,
        search: &Search,
        q: &str,
        fl: &Filt,
        r: &Results,
    ) -> Result<KetQua> {
        let trang = ung_vien(r);
        let mut kho = Kho::new();
        // Lượt tìm gần nghĩa tự viết đủ chữ viết tắt; hai mô hình chấm nhận câu đã viết đủ.
        let hoi = super::tu_dien::dien_viet_tat(q);
        let cach = match &self.ky {
            Some(_) if self.nhanh.is_some() && self.hang.so_cho() > DONG => Cach::DuPhong,
            Some(cham) => {
                let ngoai = r.tieng.is_some();
                let gan = search.dieu_gan(q, fl, if ngoai { SO_XA } else { SO_GAN });
                let san = search.dieu_hoi(q, fl);
                let rong = search.dieu_hoi_rong(q, fl);
                let nguon = Nguon {
                    trang: trang.clone(),
                    gan,
                    san,
                    rong,
                    ngoai,
                };
                match chon_ky(cham, data_root, &hoi, nguon, &mut kho) {
                    Ok(kq) => return Ok(kq),
                    Err(e) if self.nhanh.is_none() => return Err(e),
                    Err(e) => eprintln!("AI chọn: mô hình lớn lỗi, dùng mô hình nhỏ ({e:#})."),
                }
                Cach::DuPhong
            }
            None => Cach::Nhanh,
        };
        let cham = self
            .nhanh
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("không có mô hình nhỏ"))?;
        chon_nhanh(cham, data_root, &hoi, trang, cach, &mut kho)
    }
}

/// Mô hình nhỏ đọc 20 điều đầu trang.
fn chon_nhanh(
    cham: &Cham,
    data_root: &Path,
    q: &str,
    uv: Vec<Hit>,
    cach: Cach,
    kho: &mut Kho,
) -> Result<KetQua> {
    let van: Vec<String> = uv
        .iter()
        .map(|h| van_dieu(data_root, &h.id, &h.anchor, kho))
        .collect();
    let t = std::time::Instant::now();
    let diem = cham(q, &van)?;
    let ms = t.elapsed().as_millis();
    let diem_cao = diem.iter().copied().fold(f32::MIN, f32::max);
    let neo: Vec<&str> = uv.iter().map(|h| h.anchor.as_str()).collect();
    let chu: Vec<&str> = van.iter().map(String::as_str).collect();
    let chon = lay(tron(&diem), &neo, &chu)
        .into_iter()
        .map(|i| Chon {
            hit: uv[i].clone(),
            diem: diem[i],
            hang_cu: Some(i + 1),
        })
        .collect();
    Ok(KetQua {
        chon,
        ms,
        so_cham: uv.len(),
        cach,
        chac: if diem_cao < DIEM_KEM && !uv.is_empty() {
            Chac::Kem
        } else {
            Chac::Thuong
        },
        diem_cao,
        tam: false,
    })
}

/// Các điều đưa cho mô hình lớn.
struct Nguon {
    /// 20 điều đầu trang.
    trang: Vec<Hit>,
    /// Các điều gần nghĩa nhất: (mã văn bản, neo, hạng).
    gan: Vec<(String, String, usize)>,
    /// Điều có câu gắn sẵn giống câu hỏi: (mã văn bản, neo, câu gắn sẵn).
    san: Vec<(String, String, String)>,
    /// Điều có câu gắn sẵn gần câu hỏi nhưng chưa đạt ngưỡng: chỉ để mô hình đọc thêm.
    rong: Vec<(String, String, String)>,
    /// Câu hỏi tiếng nước ngoài: chỉ lấy `SO_GAN_NGOAI` điều đầu trong `gan`, hạng tính lại theo
    /// các điều được lấy.
    ngoai: bool,
}

/// Mô hình lớn đọc các điều của `nguon`, chọn `SO_CHON` điều.
fn chon_ky(cham: &Cham, data_root: &Path, q: &str, nguon: Nguon, kho: &mut Kho) -> Result<KetQua> {
    let Nguon {
        trang,
        gan,
        san,
        rong,
        ngoai,
    } = nguon;
    // Điều gần nghĩa đã có trên trang thì thôi: hạng trên trang đã tính cả nghĩa.
    let tren_trang: HashSet<(&str, &str)> = trang
        .iter()
        .map(|h| (h.id.as_str(), h.anchor.as_str()))
        .collect();
    // Điều có câu gắn sẵn đứng đầu danh sách gần nghĩa, để không bị cắt mất.
    let gan_san: Vec<(String, String, usize)> = san
        .iter()
        .enumerate()
        .map(|(i, (id, neo, _))| (id.clone(), neo.clone(), i))
        .collect();
    // Điều gắn sẵn chưa đạt ngưỡng cũng kèm câu của nó cho mô hình đọc: thiếu câu này thì mô hình
    // khó nhận ra điều luật viết bằng chữ khác hẳn câu hỏi.
    let la_san = |id: &str, neo: &str| san.iter().chain(&rong).find(|x| x.0 == id && x.1 == neo);
    // Điều gắn sẵn chưa đạt ngưỡng xếp sau mọi điều gần nghĩa: không được cộng hạng.
    let cuoi = gan.iter().map(|x| x.2 + 1).max().unwrap_or(0).max(SO_GAN) + 20;
    let rong_gan: Vec<(String, String, usize)> = rong
        .iter()
        .filter(|x| !san.iter().any(|s| s.0 == x.0 && s.1 == x.1))
        .filter(|x| !gan.iter().any(|g| g.0 == x.0 && g.1 == x.1))
        .enumerate()
        .map(|(i, x)| (x.0.clone(), x.1.clone(), cuoi + i))
        .collect();
    let gan = gan
        .into_iter()
        .filter(|x| san.iter().all(|s| !(s.0 == x.0 && s.1 == x.1)))
        .chain(rong_gan);
    let them: Vec<(Hit, usize)> = gan_san
        .into_iter()
        .chain(gan)
        .filter(|(id, neo, _)| !tren_trang.contains(&(id.as_str(), neo.as_str())))
        .map(|(id, anchor, hang)| {
            let hit = Hit {
                id,
                kind: "dieu".into(),
                anchor,
                title: String::new(),
                heading: String::new(),
                snippet_html: String::new(),
            };
            (hit, hang)
        })
        .collect();
    let tat_ca = trang
        .into_iter()
        .enumerate()
        .map(|(i, h)| (h, Some(i), None))
        .chain(them.into_iter().map(|(h, k)| (h, None, Some(k))));
    let mut da_co: HashSet<(String, String)> = HashSet::new();
    let mut uv: Vec<UngVien> = Vec::new();
    let mut so_gan = 0;
    for (mut hit, trang, mut gan) in tat_ca {
        if ngoai && so_gan == SO_GAN_NGOAI {
            break;
        }
        let Some((d, n)) = tim_dieu(data_root, &hit.id, &hit.anchor, kho) else {
            continue;
        };
        // Cùng số điều, cùng tên điều (luật và các bản hợp nhất): chỉ đọc một.
        let ten = n.tieu_de.trim();
        let moi = da_co.insert((hit.anchor.clone(), ten.to_lowercase()));
        if gan.is_some() && !moi && !ten.is_empty() {
            continue;
        }
        if gan.is_some() {
            gan = gan.map(|h| if ngoai { so_gan } else { h });
            so_gan += 1;
        }
        let doan = cua_so(q, &n.noi_dung);
        let vb: String = format!("{} {}", d.loai, d.trich_yeu)
            .chars()
            .take(TEN_VB)
            .collect();
        // Câu gắn sẵn cho mô hình biết điều này trả lời loại câu hỏi nào bằng lời thường.
        let cau = la_san(&hit.id, &hit.anchor).map_or(String::new(), |x| format!(" ({})", x.2));
        let doc = format!("{vb}. Điều {}. {ten}{cau}. {doan}", n.so);
        if gan.is_some() {
            hit.title = d.trich_yeu.clone();
            hit.heading = super::tu_dien::la_tinh(&n.heading()).into_owned();
            let mut trich: String = doan.chars().take(TRICH).collect();
            if doan.chars().count() > TRICH {
                trich.push('…');
            }
            hit.snippet_html = super::html::esc(&trich);
        }
        let van = van_dieu(data_root, &hit.id, &hit.anchor, kho);
        uv.push(UngVien {
            hit,
            trang,
            gan,
            doc,
            van,
        });
    }
    let t = std::time::Instant::now();
    let doc: Vec<String> = uv.iter().map(|u| u.doc.clone()).collect();
    let diem = cham(q, &doc)?;
    anyhow::ensure!(diem.len() == uv.len(), "mô hình lớn trả thiếu điểm");
    let ms = t.elapsed().as_millis();
    let diem_cao = diem.iter().copied().fold(f32::MIN, f32::max);
    let neo: Vec<&str> = uv.iter().map(|u| u.hit.anchor.as_str()).collect();
    let van: Vec<&str> = uv.iter().map(|u| u.van.as_str()).collect();
    let chon = lay(tron_ky(&uv, &diem), &neo, &van)
        .into_iter()
        .map(|i| Chon {
            hit: uv[i].hit.clone(),
            diem: diem[i],
            hang_cu: uv[i].trang.map(|h| h + 1),
        })
        .collect();
    let chac = if uv.is_empty() {
        Chac::Thuong
    } else if diem_cao >= KY_CAO {
        Chac::Cao
    } else if diem_cao < KY_KEM {
        Chac::Kem
    } else {
        Chac::Thuong
    };
    Ok(KetQua {
        chon,
        ms,
        so_cham: uv.len(),
        cach: Cach::Ky,
        chac,
        diem_cao,
        tam: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giong_nhan_ra_dieu_hop_nhat() {
        let luat = "Điều 56. Ly hôn theo yêu cầu của một bên. Khi vợ hoặc chồng yêu cầu ly hôn";
        let vbhn = "Điều 56. Ly hôn theo yêu cầu của một bên. Khi vợ hoặc chồng yêu cầu ly hôn [3]";
        assert!(giong(luat, vbhn) >= TRUNG);
        assert!(giong(luat, "Điều 56. Mức đóng bảo hiểm y tế của người lao động") < TRUNG);
        assert_eq!(giong("", ""), 0.0);
    }

    #[test]
    fn cua_so_lay_cho_co_tu_cua_cau_hoi() {
        let dong = vec![
            "Phạm vi điều chỉnh ".repeat(40),
            "Người lao động nữ sinh con được nghỉ thai sản 06 tháng.".to_string(),
            "Quy định khác ".repeat(60),
        ];
        let s = cua_so("Nghỉ thai sản được bao nhiêu tháng", &dong);
        assert!(s.contains("06 tháng"), "{s}");
        assert!(s.chars().count() <= CUA_SO + 1);
        assert_eq!(cua_so("gì", &[]), "");
        // Không từ nào khớp: lấy cửa sổ đầu.
        assert!(cua_so("xyz", &dong).starts_with("Phạm vi"));
    }

    #[test]
    fn tron_ky_cong_ba_hang() {
        let u = |trang, gan| UngVien {
            hit: Hit {
                id: String::new(),
                kind: "dieu".into(),
                anchor: String::new(),
                title: String::new(),
                heading: String::new(),
                snippet_html: String::new(),
            },
            trang,
            gan,
            doc: String::new(),
            van: String::new(),
        };
        let uv = [u(Some(0), None), u(Some(1), None), u(None, Some(0))];
        // Mô hình chấm điều ngoài trang cao nhất: lên đầu.
        assert_eq!(tron_ky(&uv, &[0.0, -5.0, 6.0]), [2, 0, 1]);
        assert_eq!(tron_ky(&uv, &[3.0, 2.0, 1.0]), [0, 1, 2]);
        assert!(tron_ky(&[], &[]).is_empty());
    }

    #[test]
    fn tron_giu_thu_tu_khi_mo_hinh_dong_y() {
        assert_eq!(tron(&[3.0, 2.0, 1.0]), [0, 1, 2]);
    }

    #[test]
    fn tron_dua_dieu_mo_hinh_cham_cao_len() {
        // Điều thứ 5 được mô hình chấm cao nhất: vượt các điều mô hình chấm thấp hơn nó.
        let d = [0.1, -1.0, -2.0, -3.0, 5.0];
        assert_eq!(tron(&d), [0, 1, 4, 2, 3]);
        assert!(tron(&[]).is_empty());
    }
}
