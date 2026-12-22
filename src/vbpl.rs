//! Dữ liệu từ bản sao công khai của Cơ sở dữ liệu quốc gia về pháp luật (vbpl.vn), do
//! `tools/vbpl_nap.py` nạp: tình trạng hiệu lực (`data/vbpl/tinh-trang.tsv`) và toàn văn HTML của
//! văn bản kho chưa có (`raw/vbpl/<mã>/noi-dung.html`).

use crate::build::VanBan;
use crate::docx::Block;
use anyhow::{Context, Result};
use chrono::NaiveDate;
use scraper::{ElementRef, Html, Node as HNode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

pub const SOURCE: &str = "vbpl";
pub const DIR: &str = "data/vbpl";
const TSV: &str = "tinh-trang.tsv";

pub const GHI_CHU: &str = "Nội dung lấy từ bản sao công khai của CSDL quốc gia về pháp luật (vbpl.vn), không phải bản gốc đăng Công báo; có thể thiếu phụ lục đính kèm. Đối chiếu bản gốc trước khi trích dẫn.";

/// Tình trạng hiệu lực mà vbpl.vn ghi cho một văn bản, theo bản chụp `ngay_chup`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HieuLuc {
    /// con | het_mot_phan | het | chua | ngung | ngung_mot_phan | khong_phu_hop
    pub ma: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub het_tu: Option<NaiveDate>,
    pub ngay_chup: NaiveDate,
    /// Mã văn bản trên vbpl.vn.
    pub vbpl: String,
}

impl HieuLuc {
    pub fn nhan(&self) -> &'static str {
        match self.ma.as_str() {
            "con" => "Còn hiệu lực",
            "het_mot_phan" => "Hết hiệu lực một phần",
            "het" => "Hết hiệu lực toàn bộ",
            "chua" => "Chưa có hiệu lực",
            "ngung" => "Ngưng hiệu lực",
            "ngung_mot_phan" => "Ngưng hiệu lực một phần",
            "khong_phu_hop" => "Không còn phù hợp",
            _ => "Chưa rõ",
        }
    }
}

/// Cùng quy tắc với `chuan_so` trong tools/vbpl_nap.py: in hoa, bỏ khoảng trắng, bỏ số 0 đầu.
fn chuan_so(s: &str) -> String {
    let s: String = crate::thieu::norm(s)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let bo = s.trim_start_matches('0');
    if bo.starts_with(|c: char| c.is_ascii_digit()) {
        bo.to_string()
    } else {
        s
    }
}

/// Bảng tình trạng, khóa là (số hiệu, ngày ban hành). Không có file thì bảng rỗng.
#[derive(Default)]
pub struct Bang(HashMap<(String, NaiveDate), HieuLuc>);

impl Bang {
    pub fn doc(root: &Path) -> Result<Self> {
        let dir = root.join(DIR);
        let p = dir.join(TSV);
        if !p.exists() {
            return Ok(Self::default());
        }
        let nguon: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("nguon.json"))?)?;
        let ngay_chup: NaiveDate = nguon["ngay_cap_nhat"]
            .as_str()
            .unwrap_or("")
            .parse()
            .context("data/vbpl/nguon.json thiếu ngay_cap_nhat")?;
        Ok(Self::tu_tsv(&std::fs::read_to_string(&p)?, ngay_chup))
    }

    fn tu_tsv(s: &str, ngay_chup: NaiveDate) -> Self {
        let mut m = HashMap::new();
        for l in s.lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = l.split('\t').collect();
            let [so, ngay, ma, het, id] = c[..] else {
                continue;
            };
            let Ok(ngay) = ngay.parse::<NaiveDate>() else {
                continue;
            };
            m.insert(
                (chuan_so(so), ngay),
                HieuLuc {
                    ma: ma.into(),
                    het_tu: het.parse().ok(),
                    ngay_chup,
                    vbpl: id.into(),
                },
            );
        }
        Bang(m)
    }

    fn tra(&self, d: &VanBan) -> Option<&HieuLuc> {
        if d.loai == "Văn bản hợp nhất" {
            return None;
        }
        self.0.get(&(chuan_so(&d.so_ky_hieu), d.ngay_ban_hanh?))
    }

    /// Ghi tình trạng của vbpl.vn vào từng văn bản và bù cho tình trạng kho tự suy.
    ///
    /// Kho suy "hết hiệu lực" từ điều thi hành của văn bản khác, nên sót khi văn bản thay thế chưa có
    /// trong kho hoặc chỉ bãi bỏ chung chung. vbpl.vn ghi hết toàn bộ thì theo vbpl.vn: hết hiệu lực
    /// không đảo ngược, bản chụp cũ vẫn đúng. Chiều ngược lại (kho thấy hết, vbpl.vn còn) thì giữ kết
    /// quả của kho, vì văn bản thay thế có thể ra sau bản chụp.
    pub fn ap_dung(&self, docs: &mut [VanBan], moc: Option<NaiveDate>) {
        for d in docs {
            let Some(h) = self.tra(d).cloned() else {
                d.hieu_luc_vbpl = None;
                continue;
            };
            let da_het = h.ma == "het" && h.het_tu.is_none_or(|t| moc.is_none_or(|m| t <= m));
            if da_het {
                d.tinh_trang = "het_hieu_luc".into();
            } else if d.tinh_trang.is_empty() && matches!(h.ma.as_str(), "con" | "het_mot_phan") {
                d.tinh_trang = "con_hieu_luc".into();
            }
            d.hieu_luc_vbpl = Some(h);
        }
    }
}

/// Trang HTML cũ có khi lưu bằng UTF-16 hoặc windows-1258; mặc định là UTF-8.
pub fn giai_ma_html(b: &[u8]) -> String {
    let u16s = |le: bool| -> String {
        let v: Vec<u16> = b[2..]
            .chunks_exact(2)
            .map(|c| {
                if le {
                    u16::from_le_bytes([c[0], c[1]])
                } else {
                    u16::from_be_bytes([c[0], c[1]])
                }
            })
            .collect();
        String::from_utf16_lossy(&v)
    };
    match b {
        [0xFF, 0xFE, ..] => u16s(true),
        [0xFE, 0xFF, ..] => u16s(false),
        _ => String::from_utf8_lossy(b).into_owned(),
    }
}

const KHOI: [&str; 13] = [
    "p", "div", "li", "h1", "h2", "h3", "h4", "h5", "h6", "table", "ul", "ol", "center",
];

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Chữ của trang HTML thành các đoạn, dòng bảng; cùng dạng với bộ đọc .docx để dùng chung bộ tách điều.
pub fn khoi_html(html: &str) -> Vec<Block> {
    let doc = Html::parse_document(html);
    let mut out = Vec::new();
    let mut dong = String::new();
    di(doc.root_element(), &mut out, &mut dong);
    xa(&mut out, &mut dong);
    out
}

fn xa(out: &mut Vec<Block>, dong: &mut String) {
    let l = gon(dong);
    if !l.is_empty() {
        out.push(Block::Para(l));
    }
    dong.clear();
}

fn di(e: ElementRef, out: &mut Vec<Block>, dong: &mut String) {
    for c in e.children() {
        match c.value() {
            HNode::Text(t) => dong.push_str(t),
            HNode::Element(x) => {
                let Some(ce) = ElementRef::wrap(c) else {
                    continue;
                };
                match x.name() {
                    "script" | "style" | "head" | "title" => {}
                    "br" => xa(out, dong),
                    "tr" => {
                        xa(out, dong);
                        let o: Vec<String> = ce
                            .children()
                            .filter_map(ElementRef::wrap)
                            .map(|td| gon(&td.text().collect::<Vec<_>>().join(" ")))
                            .collect();
                        // Bảng một ô chỉ để dàn trang: giữ từng đoạn bên trong.
                        if o.iter().filter(|s| !s.is_empty()).count() <= 1 {
                            di(ce, out, dong);
                            xa(out, dong);
                        } else {
                            out.push(Block::Row(o));
                        }
                    }
                    n if KHOI.contains(&n) => {
                        xa(out, dong);
                        di(ce, out, dong);
                        xa(out, dong);
                    }
                    _ => di(ce, out, dong),
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_html() {
        let h = "<html><head><title>x</title></head><body><div><p><b>Điều 1.</b>\n Phạm vi</p>\
            dòng lẻ<br>dòng hai<table><tr><td><p>A</p></td><td>B</td></tr><tr><td><p>một</p><p>hai</p></td></tr></table></div></body></html>";
        let p = |s: &str| Block::Para(s.into());
        assert_eq!(
            khoi_html(h),
            vec![
                p("Điều 1. Phạm vi"),
                p("dòng lẻ"),
                p("dòng hai"),
                Block::Row(vec!["A".into(), "B".into()]),
                p("một"),
                p("hai"),
            ]
        );
    }

    #[test]
    fn bang_tinh_trang() {
        let ngay = |s: &str| s.parse::<NaiveDate>().unwrap();
        let b = Bang::tu_tsv(
            "# đầu\n9/2012/TT-BXD\t2012-11-28\thet\t2018-01-01\t30312\nhỏng\n",
            ngay("2026-08-08"),
        );
        let h = &b.0[&(chuan_so("09/2012/TT-BXD"), ngay("2012-11-28"))];
        assert_eq!(h.ma, "het");
        assert_eq!(h.het_tu, Some(ngay("2018-01-01")));
        assert_eq!(h.nhan(), "Hết hiệu lực toàn bộ");
        assert_eq!(chuan_so("007/CP"), "7/CP");
    }
}
