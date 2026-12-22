//! Gộp nghị định sửa đổi vào nghị định gốc ở mức khoản, điểm.
//!
//! Đọc các câu chỉ dẫn sửa đổi viết theo khuôn quen thuộc ("Sửa đổi, bổ sung điểm b khoản 8 như
//! sau:", "Bổ sung khoản 1a vào trước khoản 1 như sau:", "Thay thế cụm từ ... bằng cụm từ ... tại
//! ...", "Bãi bỏ điểm d khoản 17 Điều 32") rồi áp vào cây điều, khoản, điểm của văn bản gốc.
//!
//! Nguyên tắc: câu nào nhắm vào điều trong phạm vi mà không đọc được, hoặc không tìm thấy chỗ cần
//! sửa, thì báo lỗi. Không lặng lẽ bỏ qua, vì kết quả dùng để hiện mức phạt.

use crate::structure::{Kind, Node};
use anyhow::{bail, Context, Result};
use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq)]
pub struct Diem {
    pub so: String,
    pub chu: String,
    /// Số điều của văn bản sửa đổi đã động tới điểm này (trống = nguyên bản gốc).
    pub sua: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Khoan {
    pub so: String,
    /// Lời dẫn của khoản (không gồm số khoản).
    pub chu: String,
    pub diem: Vec<Diem>,
    /// Như `Diem::sua`, cho lời dẫn hoặc cả khoản.
    pub sua: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dieu {
    pub so: String,
    pub tieu_de: String,
    pub khoan: Vec<Khoan>,
}

/// Một chỗ trong văn bản: Điều, khoản, điểm (khoản hoặc điểm trống = cả điều, cả khoản).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Cho {
    pub dieu: String,
    pub khoan: String,
    pub diem: String,
}

fn re(o: &'static OnceLock<Regex>, s: &str) -> &'static Regex {
    o.get_or_init(|| Regex::new(s).expect("regex cố định"))
}

/// "12. Phạt tiền..." → ("12", "Phạt tiền...").
fn dau_khoan(l: &str) -> Option<(&str, &str)> {
    static R: OnceLock<Regex> = OnceLock::new();
    let c = re(&R, r"^(\d+[a-z]?)\.\s+(.+)$").captures(l)?;
    Some((c.get(1)?.as_str(), c.get(2)?.as_str()))
}

/// "đ) Dừng xe..." → ("đ", "Dừng xe...").
fn dau_diem(l: &str) -> Option<(&str, &str)> {
    static R: OnceLock<Regex> = OnceLock::new();
    let c = re(&R, r"^([a-zđ]\d?)\)\s+(.+)$").captures(l)?;
    Some((c.get(1)?.as_str(), c.get(2)?.as_str()))
}

/// Tách các dòng của một điều (hoặc của một khoản được trích) thành khoản, điểm.
fn tach(dong: &[String], sua: &str) -> Result<Vec<Khoan>> {
    let mut ra: Vec<Khoan> = Vec::new();
    for l in dong {
        if let Some((so, chu)) = dau_khoan(l) {
            ra.push(Khoan {
                so: so.into(),
                chu: chu.into(),
                diem: Vec::new(),
                sua: sua.into(),
            });
            continue;
        }
        // Điều chỉ có một đoạn, không đánh số khoản.
        if ra.is_empty() {
            ra.push(Khoan {
                so: String::new(),
                chu: String::new(),
                diem: Vec::new(),
                sua: sua.into(),
            });
        }
        let k = ra.last_mut().context("vừa thêm ở trên")?;
        if let Some((so, chu)) = dau_diem(l) {
            k.diem.push(Diem {
                so: so.into(),
                chu: chu.into(),
                sua: sua.into(),
            });
        } else {
            let o = match k.diem.last_mut() {
                Some(d) => &mut d.chu,
                None => &mut k.chu,
            };
            if !o.is_empty() {
                o.push(' ');
            }
            o.push_str(l);
        }
    }
    Ok(ra)
}

/// Các điều của một văn bản, đã tách khoản, điểm.
pub fn doc_dieu(nodes: &[Node]) -> Result<Vec<Dieu>> {
    nodes
        .iter()
        .filter(|n| n.kind == Kind::Dieu)
        .map(|n| {
            Ok(Dieu {
                so: n.so.clone(),
                tieu_de: n.tieu_de.clone(),
                khoan: tach(&n.noi_dung, "")?,
            })
        })
        .collect()
}

/// Đọc cụm dẫn chiếu kiểu "điểm a, điểm b khoản 3; khoản 5; điểm e khoản 1 Điều 7". `dieu` là điều
/// dùng khi cụm không nêu số điều (hoặc ghi "Điều này"); `khoan` tương tự cho khoản.
pub fn dan_chieu(s: &str, dieu: &str, khoan: &str) -> Vec<Cho> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = re(
        &R,
        r"(điểm|khoản|Khoản|Điểm|Điều)\s+(\d+[a-z]?|[a-zđ]\d?|này)(?:[^\p{L}\p{N}]|$)",
    );
    let mut ra: Vec<Cho> = Vec::new();
    // Các điểm chờ gặp khoản, và các chỗ chờ gặp điều.
    let mut cho_khoan: Vec<String> = Vec::new();
    let mut cho_dieu: Vec<(String, String)> = Vec::new();
    let mut vi = 0;
    while let Some(c) = r.captures_at(s, vi) {
        let (loai, so) = (c[1].to_lowercase(), c[2].to_string());
        vi = c.get(2).map_or(s.len(), |m| m.end());
        match loai.as_str() {
            "điểm" => cho_khoan.push(so),
            "khoản" => {
                let so = if so == "này" { khoan.to_string() } else { so };
                if cho_khoan.is_empty() {
                    cho_dieu.push((so, String::new()));
                } else {
                    cho_dieu.extend(cho_khoan.drain(..).map(|d| (so.clone(), d)));
                }
            }
            _ => {
                let so = if so == "này" { dieu.to_string() } else { so };
                cho_dieu.extend(cho_khoan.drain(..).map(|d| (khoan.to_string(), d)));
                if cho_dieu.is_empty() {
                    ra.push(Cho {
                        dieu: so,
                        ..Cho::default()
                    });
                } else {
                    ra.extend(cho_dieu.drain(..).map(|(khoan, diem)| Cho {
                        dieu: so.clone(),
                        khoan,
                        diem,
                    }));
                }
            }
        }
    }
    cho_dieu.extend(cho_khoan.drain(..).map(|d| (khoan.to_string(), d)));
    ra.extend(cho_dieu.drain(..).map(|(khoan, diem)| Cho {
        dieu: dieu.to_string(),
        khoan,
        diem,
    }));
    ra
}

/// Bỏ ngoặc kép bao ngoài đoạn được trích và dấu chấm, chấm phẩy sau ngoặc đóng.
fn bo_ngoac(dong: &[String]) -> Vec<String> {
    let mut v: Vec<String> = dong.to_vec();
    if let Some(a) = v.first_mut() {
        *a = a.trim_start_matches(['"', '“']).to_string();
    }
    if let Some(z) = v.last_mut() {
        if let Some(i) = z.rfind(['"', '”']) {
            if z[i..].chars().count() <= 2 {
                z.truncate(i);
            }
        }
    }
    v
}

fn het_trich(l: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(&R, r#"["”][.;]?$"#).is_match(l)
}

fn la_chi_dan(l: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    re(
        &R,
        r"^(?:\d+\.|[a-zđ]\))\s+(?:Sửa đổi|Bổ sung|Bãi bỏ|Thay thế|Bỏ)\b",
    )
    .is_match(l)
}

struct Gop<'a> {
    dieu: Vec<Dieu>,
    trong_pham_vi: &'a dyn Fn(&str) -> bool,
    /// Số điều của văn bản sửa đổi đang áp.
    nguon: String,
}

impl Gop<'_> {
    fn dieu(&mut self, so: &str) -> Result<&mut Dieu> {
        self.dieu
            .iter_mut()
            .find(|d| d.so == so)
            .with_context(|| format!("không có Điều {so}"))
    }

    fn khoan(&mut self, dieu: &str, so: &str) -> Result<&mut Khoan> {
        self.dieu(dieu)?
            .khoan
            .iter_mut()
            .find(|k| k.so == so)
            .with_context(|| format!("không có khoản {so} Điều {dieu}"))
    }

    /// Áp một chỉ dẫn "... như sau:" cùng đoạn được trích.
    fn trich(&mut self, chi_dan: &str, dong: &[String], dieu: &str, khoan: &str) -> Result<()> {
        static VT: OnceLock<Regex> = OnceLock::new();
        let vi_tri = re(
            &VT,
            r"vào (trước|sau) (?:(?:điểm)\s+([a-zđ]\d?)(?:\s+khoản\s+(\d+[a-z]?))?|khoản\s+(\d+[a-z]?))",
        )
        .captures(chi_dan);
        let dong = bo_ngoac(dong);
        let dau = dong.first().context("đoạn trích trống")?;
        let them = vi_tri.is_some();
        let nhin = match chi_dan.find(" vào ") {
            Some(i) if them => &chi_dan[..i],
            _ => chi_dan,
        };
        let dich = dan_chieu(nhin, dieu, khoan);
        if dau_khoan(dau).is_some() {
            let moi = tach(&dong, &self.nguon)?;
            if moi.len() != dich.len() || moi.iter().zip(&dich).any(|(m, c)| m.so != c.khoan) {
                bail!("số khoản trong đoạn trích khác chỉ dẫn");
            }
            if let Some(c) = vi_tri {
                let moc = c.get(4).context("chỉ dẫn thêm khoản thiếu mốc")?.as_str();
                let ds = &mut self.dieu(dieu)?.khoan;
                let i = ds
                    .iter()
                    .position(|k| k.so == moc)
                    .with_context(|| format!("không có khoản {moc}"))?;
                let i = if &c[1] == "sau" { i + 1 } else { i };
                ds.splice(i..i, moi);
            } else {
                for m in moi {
                    let so = m.so.clone();
                    *self.khoan(dieu, &so)? = m;
                }
            }
            return Ok(());
        }
        // Đoạn trích là các điểm.
        let moi: Vec<Diem> = tach(&dong, &self.nguon)?
            .into_iter()
            .flat_map(|k| k.diem)
            .collect();
        if moi.is_empty() || moi.len() != dich.iter().filter(|c| !c.diem.is_empty()).count() {
            bail!("số điểm trong đoạn trích khác chỉ dẫn");
        }
        if let Some(c) = vi_tri {
            let moc = c.get(2).context("chỉ dẫn thêm điểm thiếu mốc")?.as_str();
            let kh = c.get(3).map_or(khoan, |m| m.as_str());
            let k = self.khoan(dieu, kh)?;
            let i = k
                .diem
                .iter()
                .position(|d| d.so == moc)
                .with_context(|| format!("không có điểm {moc} khoản {kh}"))?;
            let i = if &c[1] == "sau" { i + 1 } else { i };
            k.diem.splice(i..i, moi);
        } else {
            for (m, c) in moi.into_iter().zip(dich) {
                if m.so != c.diem {
                    bail!("điểm trong đoạn trích khác chỉ dẫn");
                }
                let k = self.khoan(&c.dieu, &c.khoan)?;
                let d = k
                    .diem
                    .iter_mut()
                    .find(|d| d.so == m.so)
                    .with_context(|| format!("không có điểm {} khoản {}", c.diem, c.khoan))?;
                *d = m;
            }
        }
        Ok(())
    }

    /// Các ô chữ thuộc một chỗ (điểm; hoặc lời dẫn và mọi điểm của khoản).
    fn sua_chu(&mut self, c: &Cho, f: &dyn Fn(&str) -> Option<String>) -> Result<bool> {
        let mut co = false;
        let nguon = self.nguon.clone();
        let k = self.khoan(&c.dieu, &c.khoan)?;
        if c.diem.is_empty() {
            if let Some(s) = f(&k.chu) {
                k.chu = s;
                k.sua = nguon.clone();
                co = true;
            }
        }
        let mut thay = false;
        for d in &mut k.diem {
            if c.diem.is_empty() || d.so == c.diem {
                thay = true;
                if let Some(s) = f(&d.chu) {
                    d.chu = s;
                    d.sua = nguon.clone();
                    co = true;
                }
            }
        }
        if !c.diem.is_empty() && !thay {
            bail!("không có điểm {} khoản {} Điều {}", c.diem, c.khoan, c.dieu);
        }
        Ok(co)
    }

    /// Áp một câu đổi cụm từ hoặc bãi bỏ (không kèm đoạn trích).
    fn cum_tu(&mut self, cau: &str) -> Result<()> {
        static THEM: OnceLock<Regex> = OnceLock::new();
        static THAY: OnceLock<Regex> = OnceLock::new();
        static BO: OnceLock<Regex> = OnceLock::new();
        static BAI: OnceLock<Regex> = OnceLock::new();
        let cau = cau.trim_end_matches('.');
        let ap = |g: &mut Self, noi: &str, f: &dyn Fn(&str) -> Option<String>| -> Result<()> {
            for c in dan_chieu(noi, "", "") {
                if (g.trong_pham_vi)(&c.dieu) && !g.sua_chu(&c, f)? {
                    bail!(
                        "không thấy cụm từ ở điểm {} khoản {} Điều {}",
                        c.diem,
                        c.khoan,
                        c.dieu
                    );
                }
            }
            Ok(())
        };
        if let Some(c) = re(
            &THEM,
            r#"^Bổ sung cụm từ "([^"]+)" vào (sau|trước) cụm từ "([^"]+)" tại ([^"]+)$"#,
        )
        .captures(cau)
        {
            let (moi, sau, moc) = (&c[1], &c[2] == "sau", &c[3]);
            return ap(self, &c[4], &|s: &str| {
                let i = s.find(moc)?;
                let (i, cach) = if sau {
                    // Cụm mốc nằm cuối một đoạn trong ngoặc kép: chèn sau ngoặc đóng.
                    let j = i + moc.len();
                    let dong = s[j..].chars().next().filter(|c| *c == '”');
                    (j + dong.map_or(0, char::len_utf8), [" ", ""])
                } else {
                    (i, ["", " "])
                };
                let truoc = if moi.starts_with([',', ';']) {
                    ""
                } else {
                    cach[0]
                };
                Some(format!("{}{truoc}{moi}{}{}", &s[..i], cach[1], &s[i..]))
            });
        }
        if let Some(c) = re(
            &THAY,
            r#"^Thay thế cụm từ "([^"]+)" bằng cụm từ "([^"]+)" tại ([^"]+)$"#,
        )
        .captures(cau)
        {
            let (cu, moi) = (&c[1], &c[2]);
            return ap(self, &c[3], &|s: &str| {
                s.contains(cu).then(|| s.replace(cu, moi))
            });
        }
        if cau.starts_with("Bỏ cụm từ ") {
            let r = re(&BO, r#"cụm từ "([^"]+)" tại ([^"]+?)(?:, cụm từ|$)"#);
            let mut vi = 0;
            let mut so = 0;
            while let Some(c) = r.captures_at(cau, vi) {
                vi = c.get(2).map_or(cau.len(), |m| m.end());
                so += 1;
                let cu = &c[1];
                ap(self, &c[2], &|s: &str| {
                    s.contains(cu).then(|| {
                        let s = s.replace(cu, " ");
                        let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
                        s.replace(" ,", ",").replace(" ;", ";").replace(",,", ",")
                    })
                })?;
            }
            if so == 0 {
                bail!("không đọc được câu bỏ cụm từ");
            }
            return Ok(());
        }
        if let Some(c) = re(&BAI, r"^Bãi bỏ (.+)$").captures(cau) {
            for c in dan_chieu(&c[1], "", "") {
                if !(self.trong_pham_vi)(&c.dieu) {
                    continue;
                }
                if c.khoan.is_empty() {
                    self.dieu.retain(|d| d.so != c.dieu);
                } else if c.diem.is_empty() {
                    self.khoan(&c.dieu, &c.khoan)?;
                    self.dieu(&c.dieu)?.khoan.retain(|k| k.so != c.khoan);
                } else {
                    let k = self.khoan(&c.dieu, &c.khoan)?;
                    let n = k.diem.len();
                    k.diem.retain(|d| d.so != c.diem);
                    if k.diem.len() == n {
                        bail!("không có điểm {} khoản {} để bãi bỏ", c.diem, c.khoan);
                    }
                }
            }
            return Ok(());
        }
        // Câu lạ: chỉ bỏ qua khi mọi điều nó nhắc tới đều ngoài phạm vi.
        static DIEU: OnceLock<Regex> = OnceLock::new();
        let cuoi = cau.rfind(" tại ").map_or(cau, |i| &cau[i..]);
        let ds: Vec<String> = re(&DIEU, r"Điều (\d+[a-z]?)")
            .captures_iter(cuoi)
            .map(|c| c[1].to_string())
            .collect();
        if ds.is_empty() || ds.iter().any(|d| (self.trong_pham_vi)(d)) {
            bail!("câu sửa đổi chưa đọc được");
        }
        Ok(())
    }
}

/// Gộp `sua` vào `goc`, chỉ với các điều mà `trong_pham_vi` nhận. Điều ngoài phạm vi giữ nguyên bản
/// gốc và không được dùng (hàm trả lại chỉ các điều trong phạm vi).
pub fn gop(goc: &[Node], sua: &[Node], trong_pham_vi: &dyn Fn(&str) -> bool) -> Result<Vec<Dieu>> {
    let mut g = Gop {
        dieu: doc_dieu(goc)?,
        trong_pham_vi,
        nguon: String::new(),
    };
    for n in sua.iter().filter(|n| n.kind == Kind::Dieu) {
        let td = n.tieu_de.as_str();
        g.nguon = n.so.clone();
        let la_sua = ["Sửa đổi", "Bổ sung", "Thay thế", "Bãi bỏ", "Bỏ"]
            .iter()
            .any(|x| td.starts_with(x));
        if !la_sua {
            continue;
        }
        let o = |e: anyhow::Error, l: &str| e.context(format!("Điều {} ({td}): {l}", n.so));
        // Chỗ mà tiêu đề điều nhắm tới; không nêu điều nào thì là các câu đổi cụm từ.
        let dich = dan_chieu(td, "", "");
        let Some(dich) = dich.last().filter(|c| !c.dieu.is_empty()) else {
            for l in &n.noi_dung {
                let cau = dau_khoan(l).map_or(l.as_str(), |x| x.1);
                g.cum_tu(cau).map_err(|e| o(e, l))?;
            }
            continue;
        };
        if !trong_pham_vi(&dich.dieu) {
            continue;
        }
        let dong = &n.noi_dung;
        if !dong.first().is_some_and(|l| la_chi_dan(l)) {
            // Cả điều là một đoạn trích, chỉ dẫn nằm ở tiêu đề.
            g.trich(td, dong, &dich.dieu, "").map_err(|e| o(e, td))?;
            continue;
        }
        let mut khoan = dich.khoan.clone();
        let mut i = 0;
        while i < dong.len() {
            let l = &dong[i];
            if !la_chi_dan(l) {
                return Err(o(anyhow::anyhow!("dòng nằm ngoài chỉ dẫn"), l));
            }
            i += 1;
            // Chỉ dẫn cấp khoản đặt khoản mặc định cho các chỉ dẫn con a), b)...
            if dau_khoan(l).is_some() {
                khoan = dan_chieu(l, &dich.dieu, "")
                    .last()
                    .map(|c| c.khoan.clone())
                    .filter(|k| !k.is_empty())
                    .unwrap_or_else(|| dich.khoan.clone());
            }
            if dong.get(i).is_some_and(|x| la_chi_dan(x)) && l.ends_with("như sau:") {
                continue;
            }
            let dau = i;
            while i < dong.len() {
                i += 1;
                if het_trich(&dong[i - 1]) {
                    break;
                }
            }
            g.trich(l, &dong[dau..i], &dich.dieu, &khoan)
                .map_err(|e| o(e, l))?;
        }
    }
    g.dieu.retain(|d| trong_pham_vi(&d.so));
    Ok(g.dieu)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dieu(so: &str, td: &str, dong: &[&str]) -> Node {
        Node {
            kind: Kind::Dieu,
            so: so.into(),
            tieu_de: td.into(),
            vi_tri: String::new(),
            noi_dung: dong.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn c(d: &str, k: &str, e: &str) -> Cho {
        Cho {
            dieu: d.into(),
            khoan: k.into(),
            diem: e.into(),
        }
    }

    fn goc() -> Vec<Node> {
        vec![
            dieu(
                "6",
                "Xử phạt",
                &[
                    "1. Phạt tiền đối với:",
                    "a) Chuyển làn sai;",
                    "b) Bấm còi.",
                    "2. Phạt nặng hơn.",
                ],
            ),
            dieu("50", "Thẩm quyền", &["1. Một."]),
        ]
    }

    #[test]
    fn dan_chieu_nhieu_kieu() {
        assert_eq!(
            dan_chieu(
                "điểm a, điểm đ khoản 3; khoản 5 Điều này; điểm k1 khoản 9a Điều 7",
                "6",
                ""
            ),
            [
                c("6", "3", "a"),
                c("6", "3", "đ"),
                c("6", "5", ""),
                c("7", "9a", "k1")
            ]
        );
        assert_eq!(dan_chieu("điểm l", "3", "8"), [c("3", "8", "l")]);
        assert_eq!(dan_chieu("Điều 55", "", ""), [c("55", "", "")]);
    }

    #[test]
    fn gop_du_kieu() {
        let sua = [
            dieu(
                "1",
                "Sửa đổi, bổ sung một số điểm, khoản của Điều 6",
                &[
                    "1. Bổ sung khoản 1a vào trước khoản 1 như sau:",
                    "\"1a. Cảnh cáo.\".",
                    "2. Sửa đổi, bổ sung một số điểm của khoản 1 như sau:",
                    "a) Sửa đổi, bổ sung điểm b như sau:",
                    "\"b) Bấm còi ban đêm;\";",
                    "b) Bổ sung điểm c vào sau điểm b như sau:",
                    "c) Rú ga.\".",
                ],
            ),
            dieu(
                "2",
                "Bổ sung, thay thế, bãi bỏ một số cụm từ, điểm, khoản, điều",
                &[
                    "1. Bổ sung cụm từ \"hoặc quá gần\" vào sau cụm từ \"Chuyển làn\" tại điểm a khoản 1 Điều 6.",
                    "2. Thay thế cụm từ \"nặng\" bằng cụm từ \"rất nặng\" tại khoản 2 Điều 6.",
                    "3. Bỏ cụm từ \"Một\" tại khoản 1 Điều 50.",
                ],
            ),
        ];
        let d = gop(&goc(), &sua, &|s| s == "6").unwrap();
        assert_eq!(d.len(), 1);
        let k = &d[0].khoan;
        assert_eq!(
            k.iter().map(|k| k.so.as_str()).collect::<Vec<_>>(),
            ["1a", "1", "2"]
        );
        assert_eq!(k[1].diem[0].chu, "Chuyển làn hoặc quá gần sai;");
        assert_eq!(k[1].diem[1].chu, "Bấm còi ban đêm;");
        assert_eq!(k[1].diem[2].chu, "Rú ga.");
        assert_eq!(k[2].chu, "Phạt rất nặng hơn.");
        assert_eq!((k[2].sua.as_str(), k[1].sua.as_str()), ("2", ""));
        assert_eq!(
            (k[1].diem[0].sua.as_str(), k[1].diem[1].sua.as_str()),
            ("2", "1")
        );
    }

    #[test]
    fn khong_bo_qua_cau_la() {
        let ap = |td: &str, l: &[&str]| gop(&goc(), &[dieu("1", td, l)], &|s| s == "6");
        // Cụm từ không có ở chỗ được nêu.
        assert!(ap(
            "Bãi bỏ, thay thế",
            &["1. Thay thế cụm từ \"x\" bằng cụm từ \"y\" tại khoản 2 Điều 6."]
        )
        .is_err());
        // Câu ngoài khuôn nhắm vào điều trong phạm vi.
        assert!(ap("Bãi bỏ, thay thế", &["1. Đảo thứ tự các khoản tại Điều 6."]).is_err());
        // Điểm không tồn tại.
        assert!(ap("Sửa đổi, bổ sung điểm h khoản 1 Điều 6", &["\"h) Mới.\"."]).is_err());
        assert!(ap("Bãi bỏ một số điểm", &["1. Bãi bỏ điểm h khoản 1 Điều 6."]).is_err());
    }
}
