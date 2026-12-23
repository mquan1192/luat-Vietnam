//! Khôi phục dấu tiếng Việt bị đổi phông nhầm trong bản đã trích sẵn ("khụng" → "không").
//!
//! Trước 22/12/2026, `luat build` có lúc coi đoạn Unicode có tiêu đề in hoa ("CỘNG HÒA XÃ HỘI") là
//! chữ TCVN3 rồi đổi mã những từ chỉ có dấu Latin-1 (không, pháp, có...). Mã đã sửa ở src/tcvn3.rs,
//! nhưng bản trích sẵn (data/van-ban, goi/data/van-ban) của máy không có file gốc vẫn mang chữ sai.
//! Công cụ này đảo phép đổi: mỗi từ có hai cách đọc (giữ nguyên, đảo lại), chọn theo tần suất từ và
//! cặp từ của các đoạn lành trong kho. Phép đổi cũ chạy trên từng đoạn hoặc từng ô bảng: đã chạm vào
//! thì mọi từ đủ điều kiện đều bị đổi. Vì vậy đoạn còn một từ như "có", "không" nguyên vẹn là đoạn
//! lành, chỉ được sửa những tiếng không có nghĩa ("khụng"); nếu không, chữ đúng như "vỡ", "tỏi" sẽ
//! bị sửa nhầm thành "vì", "tái".

use crate::chung::{doc_json, so_nhan, song_song};
use anyhow::{Context, Result};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Chữ Latin-1 → chữ mà bảng mã TCVN3 đọc ra.
const MA: [(char, char); 25] = [
    ('È', 'ẩ'),
    ('É', 'ẫ'),
    ('Ê', 'ấ'),
    ('Ì', 'è'),
    ('Ò', 'ề'),
    ('Ó', 'ể'),
    ('Ô', 'ễ'),
    ('Õ', 'ế'),
    ('Ý', 'í'),
    ('á', 'ỏ'),
    ('â', 'õ'),
    ('ã', 'ó'),
    ('è', 'ố'),
    ('é', 'ộ'),
    ('ê', 'ờ'),
    ('ì', 'ỡ'),
    ('í', 'ớ'),
    ('ñ', 'ủ'),
    ('ò', 'ũ'),
    ('ó', 'ú'),
    ('ô', 'ụ'),
    ('õ', 'ừ'),
    ('ù', 'ự'),
    ('ú', 'ỳ'),
    ('ý', 'ý'),
];
static TU: LazyLock<HashMap<char, char>> = LazyLock::new(|| MA.into());
static DAO_THUONG: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    MA.iter()
        .filter(|(k, _)| k.is_lowercase() && *k != 'ý')
        .map(|(k, v)| (*v, *k))
        .collect()
});
static DAO_HOA: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    MA.iter()
        .filter(|(k, _)| k.is_uppercase())
        .map(|(k, v)| (*v, *k))
        .collect()
});
/// Chữ TCVN3 còn sót: từ ba chữ như vậy trong một đoạn là đoạn hỏng.
const DAU_HIEU: &str = "¡¢£¤¥¦§¨©ª«¬\u{ad}®µ¶·¸¹»¼½¾ÆÇÈÉÊËÌÎÏÐÑÒÓÔÕÖ×ØÜÝÞßäåæçëîïñö÷øûüþ";
static NGHI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:khụng|phỏp|cỏc|phỳc|thỡ|hỡnh|trỡnh|cỏ nhõn|sỏch|nhõn|toỏn|khỏc|cụng ty|cụng tỏc|cụng trỡnh|thỏng|thụng|trờn|viờn|chớnh|tớnh|xó hội|kốm|bỏo|phộp|tiờu|yờu)\b|[ñð]|CỄNG|HỀA|PHỀNG|THỄNG|VIẤN|QUYẪT",
    )
    .unwrap()
});
const CAU_GHI_CHU: &str =
    "Một phần dấu tiếng Việt do máy khôi phục, đối chiếu bản gốc khi trích dẫn.";

/// Chữ riêng của Unicode tiếng Việt, bảng mã Latin-1 không có.
fn chu_viet(c: char) -> bool {
    "ĂăĐđƠơƯư".contains(c) || ('\u{1ea0}'..='\u{1ef9}').contains(&c)
}

fn la_chu(c: char) -> bool {
    c.is_alphanumeric() && !c.is_ascii_digit()
}

/// Các tiếng (chuỗi chữ cái liền nhau) kèm vị trí bắt đầu.
fn tach(s: &str) -> Vec<(usize, &str)> {
    let mut ra = Vec::new();
    let mut dau = None;
    for (i, c) in s.char_indices().chain([(s.len(), ' ')]) {
        match (la_chu(c), dau) {
            (true, None) => dau = Some(i),
            (false, Some(d)) => {
                ra.push((d, &s[d..i]));
                dau = None;
            }
            _ => {}
        }
    }
    ra
}

/// Cắt thành đoạn, ô bảng; dấu ngăn ("\n", " | ") cũng là một phần tử.
fn cat_doan(s: &str) -> Vec<&str> {
    let mut ra = Vec::new();
    let mut tu = 0;
    while let Some((i, n)) = [
        s[tu..].find('\n').map(|i| (i, 1)),
        s[tu..].find(" | ").map(|i| (i, 3)),
    ]
    .into_iter()
    .flatten()
    .min()
    {
        ra.push(&s[tu..tu + i]);
        ra.push(&s[tu + i..tu + i + n]);
        tu += i + n;
    }
    ra.push(&s[tu..]);
    ra
}

/// Có chữ cái phân biệt hoa thường và tất cả đều hoa.
fn in_hoa(s: &str) -> bool {
    s.chars().any(char::is_uppercase) && !s.chars().any(char::is_lowercase)
}

/// Phép đổi sai cũ trên một đoạn Unicode: từ nào không có chữ riêng của Unicode Việt thì đổi mã.
fn hong(doan: &str) -> String {
    let doi = |w: &str| -> String {
        if w.chars().any(chu_viet) || !w.chars().any(|c| TU.contains_key(&c)) {
            return w.to_string();
        }
        let w2: String = w.chars().map(|c| *TU.get(&c).unwrap_or(&c)).collect();
        let a: Vec<char> = w.chars().filter(char::is_ascii_alphabetic).collect();
        let hoa = a.iter().filter(|c| c.is_ascii_uppercase()).count();
        if a.len() >= 2 && hoa * 10 >= a.len() * 7 {
            w2.to_uppercase()
        } else {
            w2
        }
    };
    doan.split(' ').map(doi).collect::<Vec<_>>().join(" ")
}

/// "ñ" còn sót: "đ" nếu đứng đầu tiếng trước nguyên âm, còn lại là "ủ" (ñy ban, chñ).
fn d_ngoai(w: &str) -> String {
    let w = w.replace(['ð', 'Ñ'], "Đ");
    if !w.contains('ñ') {
        return w;
    }
    let c: Vec<char> = w.chars().collect();
    (0..c.len())
        .map(|i| {
            if c[i] != 'ñ' {
                return c[i];
            }
            let dau_tieng = i == 0 || !la_chu(c[i - 1]);
            let truoc_nguyen_am = c
                .get(i + 1)
                .is_some_and(|x| la_chu(*x) && !"nNyY".contains(*x));
            if dau_tieng && truoc_nguyen_am {
                'đ'
            } else {
                'ủ'
            }
        })
        .collect()
}

/// Các cách đảo lại một tiếng; rỗng nếu không đảo được.
fn dao(tieng: &str) -> Vec<String> {
    if tieng.is_ascii() {
        return vec![];
    }
    let c: Vec<char> = tieng.chars().collect();
    let hoa = in_hoa(tieng) && c.len() > 1;
    let mut kq: Vec<String> = Vec::new();
    if !hoa {
        // Chữ thường: có → cú; "đ" đầu tiếng từng là "ñ" nên thành "ủ".
        let thuong: Option<String> = c
            .iter()
            .enumerate()
            .map(|(i, x)| {
                if i == 0 && *x == 'ủ' && c.len() > 1 && !"nyNY".contains(c[1]) {
                    Some('đ')
                } else if let Some(d) = DAO_THUONG.get(x) {
                    Some(*d)
                } else {
                    (x.is_ascii() || matches!(x, 'à' | 'ý')).then_some(*x)
                }
            })
            .collect();
        kq.extend(thuong);
        // Chữ hoa đầu tiếng: Ông → ễng, Úy không đổi.
        if let Some(d) = DAO_HOA.get(&c[0]) {
            if c[1..].iter().all(char::is_ascii) {
                kq.push(std::iter::once(d).chain(&c[1..]).collect());
            }
        }
        if c[0].is_uppercase() && c[1..].iter().any(|x| DAO_HOA.contains_key(x)) {
            let s: Vec<char> = c.iter().map(|x| *DAO_HOA.get(x).unwrap_or(x)).collect();
            if s.iter()
                .all(|x| x.is_uppercase() && (x.is_ascii() || DAO_HOA.values().any(|h| h == x)))
            {
                kq.push(s.iter().collect());
            }
        }
    }
    let so_hoa = c.iter().filter(|x| x.is_uppercase()).count();
    if hoa || tieng.to_uppercase() == tieng || so_hoa * 2 >= c.len() {
        let s: Vec<char> = c
            .iter()
            .map(|x| {
                let thuong = x.to_lowercase().next().unwrap_or(*x);
                *DAO_HOA.get(&thuong).unwrap_or(x)
            })
            .collect();
        if s.iter()
            .all(|x| x.is_ascii() || "ÀÁÂÃÈÉÊÌÍÒÓÔÕÙÚÝ".contains(*x))
        {
            kq.push(s.iter().collect::<String>().to_uppercase());
        }
    }
    let mut ra: Vec<String> = Vec::new();
    for x in kq {
        if x != tieng && !ra.contains(&x) {
            ra.push(x);
        }
    }
    ra
}

/// Tần suất tiếng và cặp tiếng liền nhau trong các văn bản lành.
#[derive(Default)]
struct Dem {
    so: HashMap<String, u32>,
    mot: Vec<u32>,
    doi: HashMap<(u32, u32), u32>,
    n: u64,
}

/// Mã riêng cho đầu đoạn, cuối đoạn và tiếng chưa gặp.
const DAU: u32 = u32::MAX;
const CUOI: u32 = u32::MAX - 1;
const LA: u32 = u32::MAX - 2;

impl Dem {
    fn ma(&self, thuong: &str) -> u32 {
        self.so.get(thuong).copied().unwrap_or(LA)
    }

    fn gap(&self, ma: u32) -> u32 {
        self.mot.get(ma as usize).copied().unwrap_or(0)
    }

    fn so_lan(&self, w: &str) -> u32 {
        self.gap(self.ma(&w.to_lowercase()))
    }

    fn them(&mut self, doan: &str) {
        let mut truoc = DAU;
        for (_, w) in tach(doan) {
            let w = w.to_lowercase();
            let moi = self.mot.len() as u32;
            let ma = *self.so.entry(w).or_insert(moi);
            if ma == moi {
                self.mot.push(0);
            }
            self.mot[ma as usize] += 1;
            self.n += 1;
            *self.doi.entry((truoc, ma)).or_default() += 1;
            truoc = ma;
        }
        *self.doi.entry((truoc, CUOI)).or_default() += 1;
    }

    /// Log xác suất tiếng `b` đứng sau tiếng `a`.
    fn p(&self, a: u32, b: u32) -> f64 {
        let ca = self.gap(a);
        let nen = (f64::from(self.gap(b)) + 0.02) / (self.n + 1) as f64;
        if ca == 0 {
            return nen.ln();
        }
        let doi = self.doi.get(&(a, b)).copied().unwrap_or(0);
        (0.8 * f64::from(doi) / f64::from(ca) + 0.2 * nen).ln()
    }
}

/// (đoạn sau sửa, số từ sửa, điểm tăng) theo Viterbi trên hai cách đọc của từng tiếng.
fn tot(dem: &Dem, doan: &str) -> (String, usize, f64) {
    struct O {
        diem: f64,
        tu: usize,
        ma: u32,
        chu: String,
    }
    let vt = tach(doan);
    let lop: Vec<Vec<String>> = vt
        .iter()
        .map(|(_, w)| {
            let mut x = vec![w.to_string()];
            x.extend(dao(w));
            x
        })
        .collect();
    if lop.iter().all(|x| x.len() == 1) {
        return (doan.to_string(), 0, 0.0);
    }
    let mut goc = 0.0;
    let mut truoc_goc = DAU;
    let mut bang: Vec<Vec<O>> = Vec::with_capacity(lop.len());
    for x in lop {
        let nay: Vec<O> = x
            .into_iter()
            .map(|w| {
                let ma = dem.ma(&w.to_lowercase());
                let (mut diem, mut tu) = (f64::NEG_INFINITY, 0);
                match bang.last() {
                    None => diem = dem.p(DAU, ma),
                    Some(t) => {
                        for (i, o) in t.iter().enumerate() {
                            let d = o.diem + dem.p(o.ma, ma);
                            if d > diem {
                                (diem, tu) = (d, i);
                            }
                        }
                    }
                }
                O {
                    diem,
                    tu,
                    ma,
                    chu: w,
                }
            })
            .collect();
        // Ô đầu của mỗi lớp là cách đọc giữ nguyên.
        goc += dem.p(truoc_goc, nay[0].ma);
        truoc_goc = nay[0].ma;
        bang.push(nay);
    }
    let cuoi = bang.last().map_or(&[][..], |x| &x[..]);
    let mut i = 0;
    for (k, o) in cuoi.iter().enumerate() {
        if o.diem > cuoi[i].diem {
            i = k;
        }
    }
    let diem = cuoi[i].diem;
    let mut duong = Vec::with_capacity(bang.len());
    for lop in bang.iter().rev() {
        duong.push(lop[i].chu.as_str());
        i = lop[i].tu;
    }
    duong.reverse();
    let n = vt.iter().zip(&duong).filter(|((_, a), b)| a != *b).count();
    (ghep(doan, &vt, &duong), n, diem - goc)
}

/// Thay từng tiếng của `doan`, giữ nguyên phần ở giữa.
fn ghep(doan: &str, vt: &[(usize, &str)], thay: &[&str]) -> String {
    let mut ra = String::with_capacity(doan.len() + 8);
    let mut i = 0;
    for ((d, w), t) in vt.iter().zip(thay) {
        ra.push_str(&doan[i..*d]);
        ra.push_str(t);
        i = d + w.len();
    }
    ra.push_str(&doan[i..]);
    ra
}

fn dai(w: &str) -> usize {
    w.chars().count()
}

/// Từ đáng ra đã bị đổi nếu đoạn hỏng, mà vẫn đúng chính tả: dấu hiệu đoạn lành.
fn nguyen(dem: &Dem, w: &str) -> bool {
    dai(w) > 1
        && !w.chars().any(chu_viet)
        && w.chars().any(|c| TU.contains_key(&c))
        && dem.so_lan(w) >= 200
}

/// Từ in hoa, kể cả "Mễ", "Lí": mã cũ để lại nguyên âm thường sau phụ âm hoa.
fn chu_hoa(w: &str) -> bool {
    dai(w) > 1 && w.chars().filter(char::is_ascii).all(char::is_uppercase)
}

/// Tiếng a gần như không có trong văn bản lành, còn b thì thường gặp.
fn vo_nghia(dem: &Dem, a: &str, b: &str) -> bool {
    let (n, m) = (dem.so_lan(a), dem.so_lan(b));
    n < 40 && m >= 50 * (n + 1) || m >= (if chu_hoa(a) { 100 } else { 1000 }) * (n + 1)
}

/// Cách sửa một đoạn (hoặc ô bảng) và chứng cứ kèm theo.
struct Xet {
    /// Đoạn sau sửa; không có thì chỉ mang chứng cứ đoạn lành.
    sua: Option<String>,
    manh: usize,
    lanh: bool,
    lanh_hoa: bool,
    du: bool,
}

fn xet(dem: &Dem, o: &str) -> Option<Xet> {
    let (r, n, tang) = tot(dem, o);
    let (a, b) = (tach(o), tach(&r));
    let cap = || a.iter().zip(&b).map(|(x, y)| (x.1, y.1));
    let giu: Vec<&str> = cap()
        .filter(|(x, y)| x == y && nguyen(dem, x))
        .map(|(x, _)| x)
        .collect();
    let lanh = giu.iter().any(|x| !in_hoa(x));
    let lanh_hoa = giu.iter().any(|x| in_hoa(x));
    if n == 0 || tang < f64::max(4.0, 1.5 * n as f64) {
        return (!giu.is_empty()).then_some(Xet {
            sua: None,
            manh: 0,
            lanh,
            lanh_hoa,
            du: false,
        });
    }
    let manh = cap().filter(|(x, y)| x != y && vo_nghia(dem, x, y)).count();
    let du = r.chars().filter(|c| DAU_HIEU.contains(*c)).count() >= 3;
    Some(Xet {
        manh,
        lanh,
        lanh_hoa,
        du,
        sua: Some(r),
    })
}

/// Vị trí nằm trong vùng mà mã cũ coi cả file là TCVN3: quanh đó có nhiều đoạn hỏng dù ít dấu hiệu, và
/// gần như không có đoạn lành. Văn bản ghép nhiều file nên xét theo vùng, không theo cả bản.
fn ca_vung(xets: &[Option<Xet>]) -> Vec<bool> {
    const K: usize = 12;
    let dau: Vec<(usize, bool)> = xets
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            let x = x.as_ref()?;
            if x.manh > 0 && !x.lanh && !x.du {
                Some((i, true))
            } else {
                (x.lanh && x.manh == 0).then_some((i, false))
            }
        })
        .collect();
    let mut j = 0;
    (0..xets.len())
        .map(|i| {
            while j < dau.len() && dau[j].0 < i {
                j += 1;
            }
            let gan = &dau[j.saturating_sub(K / 2)..dau.len().min(j + K / 2)];
            let hong = gan.iter().filter(|(_, h)| *h).count();
            gan.len() >= 6 && hong as f64 >= 0.9 * gan.len() as f64
        })
        .collect()
}

/// (đoạn sau sửa, số tiếng sửa) theo chứng cứ của đoạn.
fn ap(dem: &Dem, o: &str, x: Option<&Xet>, vung: bool) -> (String, usize) {
    let Some((x, r)) = x.and_then(|x| Some((x, x.sua.as_deref()?))) else {
        return (o.to_string(), 0);
    };
    let ca_doan = x.manh > 0 || x.du || vung;
    let (goc, moi) = (tach(o), tach(r));
    let mut n = 0;
    let thay: Vec<&str> = goc
        .iter()
        .zip(&moi)
        .enumerate()
        .map(|(j, ((_, g), (_, w)))| {
            // "Kí hiệu" giữa câu thường, không phải tiêu đề in hoa.
            let canh_hoa = || {
                [j.checked_sub(1), Some(j + 1)]
                    .into_iter()
                    .flatten()
                    .filter_map(|k| goc.get(k))
                    .any(|(_, x)| chu_hoa(x))
            };
            if g == w || in_hoa(w) && !in_hoa(g) && !canh_hoa() {
                return *g;
            }
            let hoa = in_hoa(g) && dai(g) > 1;
            if vo_nghia(dem, g, w) || ca_doan && !x.lanh && !(hoa && x.lanh_hoa) {
                n += 1;
                w
            } else {
                g
            }
        })
        .collect();
    (ghep(o, &goc, &thay), n)
}

/// Sửa một đoạn đứng riêng (không biết vùng quanh nó).
fn sua_doan(dem: &Dem, doan: &str) -> (String, usize) {
    let mut ra = (String::new(), 0);
    for o in cat_doan(doan) {
        let (s, n) = ap(dem, o, xet(dem, o).as_ref(), false);
        ra.0.push_str(&s);
        ra.1 += n;
    }
    ra
}

/// Gọi `f` cho từng chuỗi lời văn trong cây; khóa kind, so là mã, không phải lời văn.
fn chuoi(v: &mut Value, f: &mut impl FnMut(&mut String)) {
    match v {
        Value::String(s) => f(s),
        Value::Array(a) => a.iter_mut().for_each(|x| chuoi(x, f)),
        Value::Object(m) => m
            .iter_mut()
            .filter(|(k, _)| !matches!(k.as_str(), "kind" | "so"))
            .for_each(|(_, x)| chuoi(x, f)),
        _ => {}
    }
}

/// Băm chuỗi (FNV-1a) để chọn mẫu: chạy lại thì chọn đúng các file, đoạn đó.
fn bam(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Chọn khoảng `phan_nghin` phần nghìn số chuỗi.
fn trung_mau(s: &str, phan_nghin: u64) -> bool {
    (bam(s) >> 20) % 1000 < phan_nghin
}

#[derive(Default)]
struct KetQua {
    vung: usize,
    tieng: usize,
    doan: usize,
    van_ban: usize,
    vi_du: Vec<(String, String, String)>,
}

fn sua_file(f: &Path, dem: &Dem, ghi: bool) -> Result<KetQua> {
    let mut kq = KetQua::default();
    let t = std::fs::read_to_string(f).with_context(|| format!("đọc {}", f.display()))?;
    // Chỉ đụng tới văn bản chắc chắn có đoạn hỏng.
    if !NGHI.is_match(&t) {
        return Ok(kq);
    }
    let mut d: Value = serde_json::from_str(&t).with_context(|| format!("đọc {}", f.display()))?;
    let id = d["id"].as_str().unwrap_or("").to_string();
    let mut xets = Vec::new();
    chuoi(&mut d["cau_truc"], &mut |s| {
        xets.extend(cat_doan(&d_ngoai(s)).into_iter().map(|o| xet(dem, o)));
    });
    let vung = ca_vung(&xets);
    kq.vung = usize::from(vung.contains(&true));
    let mut vi_tri = xets.iter().zip(vung);
    chuoi(&mut d["cau_truc"], &mut |s| {
        let mut moi = String::with_capacity(s.len());
        for o in cat_doan(&d_ngoai(s)) {
            let (x, v) = vi_tri.next().expect("hai lượt đi qua cùng số đoạn");
            let (o, n) = ap(dem, o, x.as_ref(), v);
            kq.tieng += n;
            moi.push_str(&o);
        }
        if moi != *s {
            kq.doan += 1;
            if trung_mau(s, 4) {
                let dau = |s: &str| s.chars().take(260).collect::<String>();
                kq.vi_du.push((id.clone(), dau(s), dau(&moi)));
            }
            *s = moi;
        }
    });
    if kq.doan > 0 {
        kq.van_ban = 1;
        let g = d["ghi_chu"].as_str().unwrap_or("");
        if !g.contains(CAU_GHI_CHU) {
            d["ghi_chu"] = format!("{g} {CAU_GHI_CHU}").trim().into();
        }
        if ghi {
            let mut s = serde_json::to_string_pretty(&d)?;
            if t.ends_with('\n') {
                s.push('\n');
            }
            std::fs::write(f, s).with_context(|| format!("ghi {}", f.display()))?;
        }
    }
    Ok(kq)
}

fn cham(dem: &Dem, mau: &[String]) {
    let [mut tong, mut hong_, mut con, mut nhan, mut nham] = [0usize; 5];
    let mut sai: BTreeMap<(String, String, String), usize> = BTreeMap::new();
    for s in mau {
        nham += sua_doan(dem, s).1;
        let h = hong(s);
        if h == *s {
            continue;
        }
        let (r, n) = sua_doan(dem, &h);
        nhan += usize::from(n > 0);
        let (a, b, c) = (tach(s), tach(&h), tach(&r));
        tong += a.len();
        hong_ += a.iter().zip(&b).filter(|(x, y)| x.1 != y.1).count();
        for ((x, y), z) in a.iter().zip(&b).zip(&c).filter(|((x, _), z)| x.1 != z.1) {
            con += 1;
            *sai.entry((x.1.into(), y.1.into(), z.1.into())).or_default() += 1;
        }
    }
    println!(
        "{} đoạn, {tong} tiếng; hỏng {hong_}; sau sửa còn sai {con}; nhận ra {nhan} đoạn; tiếng ở đoạn lành bị sửa nhầm {nham}",
        mau.len()
    );
    let mut sai: Vec<_> = sai.into_iter().collect();
    sai.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    for ((dung, bi_hong, sau), n) in sai.iter().take(40) {
        println!("  {n} lần: {dung} → {bi_hong} → {sau}");
    }
}

pub fn chay(thu_muc: &[PathBuf], ghi: bool, do_thu: bool) -> Result<()> {
    let mut files = Vec::new();
    for d in thu_muc {
        let mut ds: Vec<PathBuf> = std::fs::read_dir(d)
            .with_context(|| format!("đọc {}", d.display()))?
            .map(|e| Ok(e?.path()))
            .collect::<Result<_>>()?;
        ds.retain(|p| p.extension().is_some_and(|x| x == "json"));
        ds.sort();
        files.extend(ds);
    }
    let mut dem = Dem::default();
    let mut mau = Vec::new();
    for f in &files {
        if !trung_mau(&f.file_name().unwrap_or_default().to_string_lossy(), 450) {
            continue;
        }
        let t = std::fs::read_to_string(f).with_context(|| format!("đọc {}", f.display()))?;
        if NGHI.is_match(&t) {
            continue;
        }
        let mut d: Value = doc_json(f)?;
        chuoi(&mut d["cau_truc"], &mut |s| {
            let n = dai(s);
            // Đoạn để đo thì không đưa vào mô hình.
            if do_thu && n > 15 && n < 1500 && trung_mau(s, 4) {
                mau.push(std::mem::take(s));
            } else if n > 15 {
                dem.them(s);
            }
        });
    }
    eprintln!(
        "mô hình: {} tiếng, {} tiếng khác nhau",
        dem.n,
        dem.mot.len()
    );
    if do_thu {
        cham(&dem, &mau);
        return Ok(());
    }
    let mut tong = KetQua::default();
    for k in song_song(&files, so_nhan(), |f| sua_file(f, &dem, ghi)) {
        let k = k?;
        tong.vung += k.vung;
        tong.tieng += k.tieng;
        tong.doan += k.doan;
        tong.van_ban += k.van_ban;
        tong.vi_du.extend(k.vi_du);
    }
    println!(
        "{} văn bản, {} đoạn, {} tiếng; {} văn bản có vùng hỏng cả file",
        tong.van_ban, tong.doan, tong.tieng, tong.vung
    );
    for (id, truoc, sau) in tong.vi_du.iter().take(25) {
        println!("-- {id}\n   {truoc}\n   {sau}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hong_roi_dao_lai() {
        assert_eq!(hong("không có pháp luật"), "khụng cú phỏp luật");
        assert_eq!(hong("CÔNG đồng"), "CỄNG đồng");
        assert_eq!(dao("khụng"), ["không"]);
        assert_eq!(dao("ủối"), ["đèi"]);
        assert_eq!(dao("ễng"), ["Ông"]);
        assert_eq!(dao("CỄNG"), ["CÔNG"]);
        assert!(dao("cong").is_empty());
    }

    #[test]
    fn chu_d_con_sot() {
        assert_eq!(d_ngoai("ñy ban chñ ñiều ðảng"), "ủy ban chủ điều Đảng");
    }

    #[test]
    fn cat_theo_doan_va_o() {
        assert_eq!(cat_doan("a\nb | c"), ["a", "\n", "b", " | ", "c"]);
        assert_eq!(cat_doan(""), [""]);
        assert_eq!(tach("Điều 1a, m²"), [(0, "Điều"), (9, "a"), (12, "m²")]);
    }

    #[test]
    fn sua_theo_ngu_canh() {
        let mut dem = Dem::default();
        for _ in 0..3000 {
            dem.them("người lao động không có hợp đồng theo quy định của pháp luật");
        }
        let (s, n) = sua_doan(&dem, "khụng cú hợp đồng theo phỏp luật");
        assert_eq!((s.as_str(), n), ("không có hợp đồng theo pháp luật", 3));
        // Đoạn lành thì giữ nguyên.
        assert_eq!(sua_doan(&dem, "không có pháp luật").1, 0);
    }
}
