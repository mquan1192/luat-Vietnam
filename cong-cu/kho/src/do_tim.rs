//! Đo máy tìm QLaw: trang /tim ở cấp văn bản và cấp điều, khối "AI chọn".
//!
//! Cấp văn bản: hạng của nhóm kết quả đầu tiên có số hiệu đúng. Cấp điều: danh sách điều trong các nhóm,
//! theo thứ tự trên trang; trúng khi nhóm có số hiệu đúng và tên điều (gập dấu) bắt đầu bằng một tên
//! trong file nhãn. Tên nhãn từ 5 âm tiết trở lên thì không bắt buộc số hiệu (văn bản mới cùng nội
//! dung, vd. nghị định thay thế, vẫn tính là đúng). "Thẻ": thẻ Điều khớp nhất đúng điều.

use crate::chung::song_song;
use anyhow::{bail, Context, Result};
use regex::Regex;
use reqwest::blocking::{Client, Response};
use reqwest::StatusCode;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum Tieng {
    Vi,
    En,
    Ja,
}

macro_rules! re {
    ($ten:ident, $mau:expr) => {
        static $ten: LazyLock<Regex> = LazyLock::new(|| Regex::new($mau).unwrap());
    };
}
re!(SO, r#"class="num"[^>]*>([^<]*\d/[^<]*)<"#);
re!(
    TRUNG,
    r#"(?s)<li class="hit">.*?<h3><a [^>]*>(.*?)</a></h3>"#
);
re!(
    THE,
    r#"(?s)<section class="ddau".*?<h2><a [^>]*>Điều [^.]*\.\s*(.*?)</a></h2><p class="ddau-vb num"[^>]*>([^<]*)"#
);
re!(DIEM, r#"data-diem="([^"]*)""#);
re!(MUC, r"(?s)<li>(.*?)</li>");
re!(TEN, r"(?s)<h3>(.*?)</h3>");
re!(VAN_BAN, r#"(?s)aichon-vb num"[^>]*>(.*?)</p>"#);
re!(NHAN, "<[^>]+>");
re!(SO_DIEU, r"^Điều [^.]*\.\s*");

fn bo_html(s: &str) -> String {
    [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&#x27;", "'"),
        ("&nbsp;", " "),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(s.to_string(), |s, (a, b)| s.replace(a, b))
}

/// Chữ thường, bỏ dấu, dấu phẩy và khoảng trắng thừa.
fn gap(s: &str) -> String {
    let s: String = bo_html(s)
        .to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .map(|c| match c {
            'đ' => 'd',
            ',' => ' ',
            c => c,
        })
        .collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

struct Cau {
    bo: String,
    cau: String,
    /// Số hiệu đúng; rỗng là câu không có đáp án.
    dung: HashSet<String>,
}

struct Nhan {
    ten: Vec<String>,
    nhom: Option<String>,
}

fn doc(p: &Path) -> Result<String> {
    std::fs::read_to_string(p).with_context(|| format!("đọc {}", p.display()))
}

fn doc_nhan(p: &Path) -> Result<HashMap<String, Nhan>> {
    let mut ra = HashMap::new();
    for l in doc(p)?.lines() {
        if l.starts_with('#') || l.trim().is_empty() {
            continue;
        }
        let c: Vec<&str> = l.split('\t').collect();
        let [_, cau, ten, ..] = c[..] else {
            bail!("{}: dòng thiếu cột: {l}", p.display());
        };
        let nhan = Nhan {
            ten: ten
                .trim_end_matches([' ', '*'])
                .split(';')
                .map(gap)
                .collect(),
            nhom: c.get(3).map(|x| x.to_string()),
        };
        ra.insert(cau.to_string(), nhan);
    }
    Ok(ra)
}

fn doc_cau(p: &Path) -> Result<Vec<Cau>> {
    let bo = p.file_name().unwrap_or_default().to_string_lossy();
    Ok(doc(p)?
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let (dau, dung) = l.rsplit_once('\t')?;
            let cau = dau.rsplit('\t').next()?;
            Some(Cau {
                bo: bo.to_string(),
                cau: cau.to_string(),
                dung: if dung == "-" {
                    HashSet::new()
                } else {
                    dung.split('|').map(str::to_string).collect()
                },
            })
        })
        .collect())
}

/// Tên điều (đã gập dấu) có khớp nhãn không.
fn khop(nhan: Option<&Nhan>, dung_vb: bool, dieu: &str) -> bool {
    nhan.is_some_and(|n| {
        n.ten
            .iter()
            .any(|x| dieu.starts_with(x.as_str()) && (dung_vb || x.split(' ').count() >= 5))
    })
}

fn co_so(chu: &str, dung: &HashSet<String>) -> bool {
    bo_html(chu)
        .split_whitespace()
        .any(|t| dung.contains(t.trim_end_matches(':')))
}

/// Kết quả chấm một trang /tim.
#[derive(Debug, PartialEq)]
struct ChamTim {
    vb: Option<usize>,
    dieu: Option<usize>,
    /// Thẻ Điều khớp nhất đúng hay sai; không hiện thẻ thì không có.
    the: Option<bool>,
}

fn cham_tim(trang: &str, dung: &HashSet<String>, nhan: Option<&Nhan>) -> ChamTim {
    let mut vb = None;
    let mut dieu = None;
    let mut stt = 0;
    for (i, g) in trang.split(r#"<details class="grp""#).skip(1).enumerate() {
        let trung_vb = SO
            .captures_iter(g)
            .any(|m| bo_html(&m[1]).split(' ').any(|t| dung.contains(t)));
        if trung_vb && vb.is_none() {
            vb = Some(i + 1);
        }
        for h in TRUNG.captures_iter(g) {
            stt += 1;
            if dieu.is_none() && khop(nhan, trung_vb, &gap(&NHAN.replace_all(&h[1], ""))) {
                dieu = Some(stt);
            }
        }
    }
    let the = THE
        .captures(trang)
        .map(|m| khop(nhan, co_so(&m[2], dung), &gap(&m[1])));
    ChamTim { vb, dieu, the }
}

/// Số lần hạng nằm trong 1, 3, 10 và tổng nghịch đảo hạng.
#[derive(Default)]
struct Hang {
    n: [usize; 3],
    mrr: f64,
}

impl Hang {
    fn them(&mut self, hang: Option<usize>) {
        let Some(h) = hang else { return };
        for (o, k) in self.n.iter_mut().zip([1, 3, 10]) {
            *o += usize::from(h <= k);
        }
        self.mrr += 1.0 / h as f64;
    }

    fn in_ra(&self, n: usize) -> String {
        let [a, b, c] = self.n;
        format!("{a:2}/{b:2}/{c:2} MRR {:.2}", self.mrr / n.max(1) as f64)
    }
}

fn may() -> Result<Client> {
    Ok(Client::builder()
        .timeout(Duration::from_secs(300))
        .build()?)
}

fn hang_chu(h: Option<usize>) -> String {
    h.map_or("-".into(), |h| h.to_string())
}

/// Phần tử ở vị trí `p` (0..1) của dãy đã xếp, lùi `lui` bậc.
fn moc(x: &[f64], p: f64, lui: usize) -> f64 {
    x.get(((x.len() as f64 * p) as usize).saturating_sub(lui))
        .copied()
        .unwrap_or(f64::NAN)
}

pub fn tim(web: &str, nhan: &Path, bo: &[PathBuf], ra: Option<&Path>) -> Result<()> {
    let may = may()?;
    let nhan = doc_nhan(nhan)?;
    let lay = |cau: &str| -> Result<String> {
        let r = may.get(format!("{web}/tim")).query(&[("q", cau)]).send()?;
        Ok(r.error_for_status()?.text()?)
    };
    let mut dong = vec!["bộ\tcâu\thạng VB\thạng điều\tthẻ đúng".to_string()];
    let mut theo_nhom: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    let mut tg = Vec::new();
    for f in bo {
        let (mut vb, mut dieu) = (Hang::default(), Hang::default());
        let (mut n, mut the, mut co_the, mut trong, mut nham) = (0, 0, 0, 0, 0);
        let caus = doc_cau(f)?;
        for c in &caus {
            if c.dung.is_empty() {
                // Câu không có đáp án: chỉ đếm thẻ "Điều khớp nhất" hiện ra (báo nhầm).
                let sai = lay(&c.cau)?.contains(r#"class="ddau""#);
                trong += 1;
                nham += usize::from(sai);
                let chu = if sai { "the-nham" } else { "khong-the" };
                dong.push(format!("{}\t{}\t-\t-\t{chu}", c.bo, c.cau));
                continue;
            }
            let t = Instant::now();
            let trang = lay(&c.cau)?;
            tg.push(t.elapsed().as_secs_f64() * 1000.0);
            let nhan = nhan.get(&c.cau);
            let k = cham_tim(&trang, &c.dung, nhan);
            n += 1;
            vb.them(k.vb);
            dieu.them(k.dieu);
            co_the += usize::from(k.the.is_some());
            the += usize::from(k.the == Some(true));
            if let Some(g) = nhan.and_then(|x| x.nhom.as_deref()) {
                let o = theo_nhom.entry(g).or_default();
                o[0] += 1;
                o[1] += usize::from(k.dieu.is_some_and(|h| h <= 3));
                o[2] += usize::from(k.the == Some(true));
            }
            dong.push(format!(
                "{}\t{}\t{}\t{}\t{}",
                c.bo,
                c.cau,
                hang_chu(k.vb),
                hang_chu(k.dieu),
                k.the.map_or("", |x| if x { "1" } else { "0" })
            ));
        }
        let ten = f.file_name().unwrap_or_default().to_string_lossy();
        print!(
            "{ten:34} n={n:2} | VB top1/3/10 {} | ĐIỀU top1/3/10 {} | thẻ đúng {the}/{co_the}",
            vb.in_ra(n),
            dieu.in_ra(n)
        );
        if trong > 0 {
            print!(" | không đáp án: thẻ hiện nhầm {nham}/{trong}");
        }
        println!();
    }
    for (k, [n, top3, the]) in &theo_nhom {
        println!("   nhóm {k:12} n={n:2} điều top3 {top3:2} thẻ đúng {the:2}");
    }
    tg.sort_by(f64::total_cmp);
    println!(
        "thời gian một lượt tìm: p50 {:.0} ms, p95 {:.0} ms ({} lượt)",
        moc(&tg, 0.5, 0),
        moc(&tg, 0.95, 1),
        tg.len()
    );
    ghi_dong(ra, &dong)
}

fn ghi_dong(ra: Option<&Path>, dong: &[String]) -> Result<()> {
    if let Some(p) = ra {
        std::fs::write(p, dong.join("\n") + "\n")
            .with_context(|| format!("ghi {}", p.display()))?;
    }
    Ok(())
}

/// Hỏi /tim/ai. 202 là chưa xong, 503 là hàng chờ đầy: hỏi lại như trình duyệt.
fn hoi_ai(may: &Client, web: &str, cau: &str) -> Result<String> {
    let cho = |r: &Response, mac_dinh: u64| {
        let giay = r
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok()?.parse().ok())
            .unwrap_or(mac_dinh);
        std::thread::sleep(Duration::from_secs(giay));
    };
    loop {
        let r = may
            .get(format!("{web}/tim/ai"))
            .query(&[("q", cau)])
            .send()?;
        match r.status() {
            StatusCode::ACCEPTED => cho(&r, 0),
            StatusCode::SERVICE_UNAVAILABLE => cho(&r, 5),
            _ => return Ok(r.error_for_status()?.text()?),
        }
    }
}

/// (hạng điều đúng trong các điều AI chọn, điểm cao nhất)
fn cham_ai(
    trang: &str,
    dung: &HashSet<String>,
    nhan: Option<&Nhan>,
) -> (Option<usize>, Option<f64>) {
    let hang = MUC.captures_iter(trang).position(|li| {
        let (Some(ten), Some(vb)) = (TEN.captures(&li[1]), VAN_BAN.captures(&li[1])) else {
            return false;
        };
        let ten = NHAN.replace_all(&ten[1], "");
        let ten = gap(&SO_DIEU.replace(&ten, ""));
        khop(nhan, co_so(&NHAN.replace_all(&vb[1], " "), dung), &ten)
    });
    let diem = DIEM.captures(trang).and_then(|m| m[1].parse().ok());
    (hang.map(|h| h + 1), diem)
}

pub fn ai(
    web: &[&str],
    nhan: &Path,
    bo: &[PathBuf],
    ra: Option<&Path>,
    dich: Option<(&Path, Tieng)>,
) -> Result<()> {
    struct KetQua {
        hang: Option<usize>,
        diem: Option<f64>,
        ms: f64,
    }
    let may = may()?;
    let nhan = doc_nhan(nhan)?;
    let mut caus = Vec::new();
    for f in bo {
        caus.extend(doc_cau(f)?);
    }
    let mut ban_dich = HashMap::new();
    if let Some((p, tieng)) = dich {
        for l in doc(p)?.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = l.split('\t').collect();
            if let Some(t) = c.get(tieng as usize).filter(|_| c.len() > 1) {
                ban_dich.insert(c[0].to_string(), t.to_string());
            }
        }
        caus.retain(|c| ban_dich.contains_key(&c.cau));
    }
    // Mỗi server chỉ nhận một câu một lúc.
    let ranh = Mutex::new(web.to_vec());
    let kq = song_song(&caus, web.len(), |c| -> Result<KetQua> {
        let lay = || ranh.lock().expect("luồng khác đã hỏng");
        let w = lay().pop().expect("số luồng bằng số server");
        let t = Instant::now();
        let trang = hoi_ai(&may, w, ban_dich.get(&c.cau).unwrap_or(&c.cau));
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        lay().push(w);
        let (hang, diem) = cham_ai(&trang?, &c.dung, nhan.get(&c.cau));
        Ok(KetQua { hang, diem, ms })
    })
    .into_iter()
    .collect::<Result<Vec<_>>>()?;

    let co_dap_an = || caus.iter().zip(&kq).filter(|(c, _)| !c.dung.is_empty());
    let dem = |v: &[&KetQua]| {
        let top = |k| v.iter().filter(|x| x.hang.is_some_and(|h| h <= k)).count();
        format!("n={} top1 {} top3 {}", v.len(), top(1), top(3))
    };
    let mut ten_bo: Vec<&str> = caus.iter().map(|c| c.bo.as_str()).collect();
    ten_bo.dedup();
    for f in ten_bo {
        let v: Vec<_> = co_dap_an()
            .filter(|(c, _)| c.bo == f)
            .map(|(_, k)| k)
            .collect();
        println!("{f:34} {}", dem(&v));
    }
    println!(
        "TỔNG {}",
        dem(&co_dap_an().map(|(_, k)| k).collect::<Vec<_>>())
    );
    let phan_bo = |dung: bool| {
        let mut x: Vec<f64> = co_dap_an()
            .filter(|(_, k)| k.hang.is_some() == dung)
            .filter_map(|(_, k)| k.diem)
            .collect();
        x.sort_by(f64::total_cmp);
        if x.is_empty() {
            return String::new();
        }
        [0.0, 0.05, 0.1, 0.25, 0.5, 0.75]
            .map(|p| format!("{:.1}", moc(&x, p, 0)))
            .join(" ")
    };
    let diem_chu = |d: Option<f64>| d.map_or("-".into(), |d| d.to_string());
    let trong: Vec<String> = caus
        .iter()
        .zip(&kq)
        .filter(|(c, _)| c.dung.is_empty())
        .map(|(_, k)| diem_chu(k.diem))
        .collect();
    println!(
        "điểm (min,5,10,25,50,75%): đúng {} | trượt {} | không đáp án {}",
        phan_bo(true),
        phan_bo(false),
        trong.join(" ")
    );
    let mut tg: Vec<f64> = kq.iter().map(|k| k.ms).collect();
    tg.sort_by(f64::total_cmp);
    println!(
        "thời gian p50 {:.0} p95 {:.0} ms",
        moc(&tg, 0.5, 0),
        moc(&tg, 0.95, 1)
    );
    let mut dong = vec!["bộ\tcâu\tcó đáp án\thạng\tđiểm\tms".to_string()];
    dong.extend(caus.iter().zip(&kq).map(|(c, k)| {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{:.0}",
            c.bo,
            c.cau,
            u8::from(!c.dung.is_empty()),
            hang_chu(k.hang),
            diem_chu(k.diem),
            k.ms
        )
    }));
    ghi_dong(ra, &dong)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nhan(ten: &str) -> Nhan {
        Nhan {
            ten: ten.split(';').map(gap).collect(),
            nhom: None,
        }
    }

    #[test]
    fn gap_dau() {
        assert_eq!(
            gap("Ly hôn, theo yêu  cầu &amp; Đơn"),
            "ly hon theo yeu cau & don"
        );
    }

    #[test]
    fn cham_trang_tim() {
        let trang = r##"<section class="ddau"><h2><a href="#">Điều 56. Ly hôn theo yêu cầu</a></h2><p class="ddau-vb num" lang="vi">Luật 52/2014/QH13: x</p></section>
<details class="grp"><span class="num">Nghị định 1/2020/NĐ-CP</span><ul><li class="hit"><h3><a href="#">Ly hôn</a></h3></li></ul></details>
<details class="grp"><span class="num">Luật 52/2014/QH13</span><ul><li class="hit"><h3><a href="#">Kết hôn</a></h3></li>
<li class="hit"><h3><a href="#"><mark>Ly hôn</mark> theo yêu cầu</a></h3></li></ul></details>"##;
        let dung = HashSet::from(["52/2014/QH13".to_string()]);
        let k = cham_tim(trang, &dung, Some(&nhan("Ly hôn")));
        assert_eq!((k.vb, k.dieu, k.the), (Some(2), Some(3), Some(true)));
        // Tên nhãn dài thì điều cùng tên ở văn bản khác cũng tính.
        let dung = HashSet::from(["9/2099/QH20".to_string()]);
        let k = cham_tim(trang, &dung, Some(&nhan("Ly hôn theo yêu cầu")));
        assert_eq!((k.vb, k.dieu, k.the), (None, Some(3), Some(true)));
        assert_eq!(cham_tim(trang, &dung, None).dieu, None);
    }

    #[test]
    fn cham_khoi_ai() {
        let trang = r#"<ol data-diem="3.5"><li><h3>Điều 1. Khác</h3><p class="aichon-vb num">Luật 1/2020/QH14</p></li>
<li><h3><a>Điều 56. Ly hôn</a></h3><p class="aichon-vb num"><a>Luật</a> <b>52/2014/QH13:</b></p></li></ol>"#;
        let dung = HashSet::from(["52/2014/QH13".to_string()]);
        assert_eq!(
            cham_ai(trang, &dung, Some(&nhan("Ly hôn"))),
            (Some(2), Some(3.5))
        );
    }
}
