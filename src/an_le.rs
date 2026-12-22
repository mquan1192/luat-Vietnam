//! Án lệ của Tòa án nhân dân tối cao (anle.toaan.gov.vn). Danh sách ghi số, tên, ngày thông qua,
//! ngày áp dụng, trạng thái; toàn văn là PDF, phần lớn là bản scan nên phải nhận dạng chữ
//! (`luat ocr`). Lưu ở `raw/anle/<mã>/` như các nguồn khác.

use crate::http::Fetcher;
use crate::store::{sha256_hex, FileRef, Manifest, RawMeta, Store};
use anyhow::{bail, Result};
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub const SOURCE: &str = "anle";
pub const LOAI: &str = "Án lệ";
const BASE: &str = "https://anle.toaan.gov.vn";
const TEN_NGUON: &str = "Trang tin điện tử về án lệ, Tòa án nhân dân tối cao (anle.toaan.gov.vn)";

#[derive(Debug, Clone, PartialEq)]
pub struct Dong {
    pub ma: String,
    pub so: String,
    pub ten: String,
    pub thong_qua: String,
    pub ap_dung: String,
    pub cong_bo: String,
    pub linh_vuc: String,
    pub trang_thai: String,
}

fn chu(html: &str) -> String {
    let t: String = scraper::Html::parse_fragment(html)
        .root_element()
        .text()
        .collect::<Vec<_>>()
        .join(" ");
    crate::build::nfc(&t.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Một trang danh sách (20 án lệ), và tổng số án lệ trang nguồn công bố.
pub fn parse_list(html: &str) -> (Vec<Dong>, Option<usize>) {
    static DAU: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"<tr>\s*<td>\s*<a href=['"][^'"]*chitietanle\?dDocName=(\w+)['"]>\s*(\d+/\d{4}/AL)\s*</a>"#).unwrap()
    });
    static TEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?s)<span class="">(.*?)</span>"#).unwrap());
    static TONG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"đã công bố\s*:\s*(\d+)").unwrap());
    let vt: Vec<_> = DAU.captures_iter(html).collect();
    let mut out = Vec::new();
    for (i, c) in vt.iter().enumerate() {
        let tu = c.get(0).unwrap().start();
        let den = vt
            .get(i + 1)
            .map_or(html.len(), |n| n.get(0).unwrap().start());
        let khuc = &html[tu..den];
        let t = chu(khuc);
        // Bảng thuộc tính xếp "nhãn giá trị" liền nhau; giá trị kết thúc ở nhãn kế tiếp.
        const NHAN: [&str; 8] = [
            "Ngày thông qua",
            "Lĩnh vực",
            "Ngày áp dụng",
            "Trạng thái",
            "Ngày công bố",
            "Văn bản liên quan",
            "Tải về",
            "Số án lệ",
        ];
        let lay = |n: &str| -> String {
            let Some(p) = t.find(n) else {
                return String::new();
            };
            let sau = &t[p + n.len()..];
            let het = NHAN
                .iter()
                .filter_map(|x| sau.find(x))
                .min()
                .unwrap_or(sau.len());
            sau[..het].trim_matches([' ', ':']).to_string()
        };
        let ten = TEN.captures(khuc).map(|c| chu(&c[1])).unwrap_or_default();
        if ten.is_empty() {
            continue;
        }
        out.push(Dong {
            ma: c[1].to_string(),
            so: c[2].to_string(),
            ten: ten_gon(&ten),
            thong_qua: lay("Ngày thông qua"),
            ap_dung: lay("Ngày áp dụng"),
            cong_bo: lay("Ngày công bố"),
            linh_vuc: lay("Lĩnh vực"),
            trang_thai: lay("Trạng thái"),
        });
    }
    let tong = TONG.captures(&chu(html)).and_then(|c| c[1].parse().ok());
    (out, tong)
}

/// Mười án lệ đầu (2016) nguồn ghi tên bằng cả đoạn mô tả bản án, kèm họ tên, địa chỉ đương sự. Rút
/// về dạng "Về vụ án “Giết người”": đủ để tra, không đưa thông tin cá nhân lên tiêu đề.
fn ten_gon(ten: &str) -> String {
    static VU: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"về (vụ án[^“"]{0,60}[“"][^”"]+[”"])"#).unwrap());
    match VU.captures(ten) {
        Some(c) if ten.starts_with("Quyết định") => format!("Về {}", &c[1]),
        _ => ten.to_string(),
    }
}

/// Trạng thái nguồn ghi cho biết án lệ không còn được áp dụng.
pub fn da_bai_bo(trang_thai: &str) -> bool {
    let t = trang_thai.to_lowercase();
    ["hủy bỏ", "huỷ bỏ", "bãi bỏ", "thay thế"]
        .iter()
        .any(|x| t.contains(x))
}

fn attrs(d: &Dong) -> BTreeMap<String, String> {
    [
        ("Số, ký hiệu", d.so.as_str()),
        ("Loại văn bản", LOAI),
        ("Cơ quan ban hành", "Tòa án nhân dân tối cao"),
        ("Trích yếu", &d.ten),
        ("Ngày ban hành", &d.thong_qua),
        ("Ngày công bố", &d.cong_bo),
        ("Ngày hiệu lực", &d.ap_dung),
        ("Lĩnh vực án lệ", &d.linh_vuc),
        ("Trạng thái", &d.trang_thai),
        ("Nguồn", TEN_NGUON),
    ]
    .into_iter()
    .filter(|(_, v)| !v.is_empty())
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect()
}

#[derive(Default)]
pub struct Stats {
    pub tong: usize,
    pub moi: usize,
    pub doi: usize,
    pub errors: Vec<String>,
}

pub fn thu(
    f: &mut Fetcher,
    store: &Store,
    manifest: &mut Manifest,
    limit: Option<usize>,
) -> Result<Stats> {
    let mut st = Stats::default();
    let mut ds: Vec<Dong> = Vec::new();
    let mut tong = usize::MAX;
    for trang in 1..=50 {
        if ds.len() >= tong {
            break;
        }
        let html = f.get_text(&format!(
            "{BASE}/webcenter/portal/anle/anle?selectedPage={trang}"
        ))?;
        let (rows, t) = parse_list(&html);
        if let Some(t) = t {
            tong = t;
        }
        let truoc = ds.len();
        for r in rows {
            if !ds.iter().any(|x| x.ma == r.ma) {
                ds.push(r);
            }
        }
        if ds.len() == truoc {
            break;
        }
    }
    if ds.is_empty() {
        bail!("không đọc được án lệ nào (trang nguồn đổi cấu trúc?)");
    }
    if tong != usize::MAX && ds.len() < tong {
        st.errors.push(format!(
            "nguồn ghi {tong} án lệ, danh sách chỉ đọc được {}",
            ds.len()
        ));
    }
    st.tong = ds.len();
    for d in &ds {
        if store.has_raw(SOURCE, &d.ma) {
            // Trạng thái có thể đổi về sau (án lệ bị bãi bỏ): cập nhật thuộc tính, giữ file cũ.
            let p = store.raw_dir(SOURCE, &d.ma).join("meta.json");
            let mut m: RawMeta = serde_json::from_slice(&std::fs::read(&p)?)?;
            let a = attrs(d);
            if m.attrs != a {
                m.attrs = a;
                store.write_raw_meta(&m)?;
                st.doi += 1;
            }
            continue;
        }
        if limit.is_some_and(|l| st.moi >= l) {
            break;
        }
        let url = format!("{BASE}/webcenter/ShowProperty?nodeId=/UCMServer/{}", d.ma);
        let r = match f.get(&url) {
            Ok(r) => r,
            Err(e) => {
                st.errors.push(format!("{}: {e:#}", d.so));
                continue;
            }
        };
        let duoi = match &r.body[..r.body.len().min(8)] {
            [b'%', b'P', b'D', b'F', ..] => "pdf",
            [b'P', b'K', ..] => "docx",
            [0xD0, 0xCF, 0x11, 0xE0, ..] => "doc",
            _ => {
                st.errors
                    .push(format!("{}: file tải về không phải PDF hay Word", d.so));
                continue;
            }
        };
        let name = format!("{}.{duoi}", d.so.replace('/', "-"));
        let path = store.write_raw_file(SOURCE, &d.ma, &name, &r.body)?;
        store.write_raw_meta(&RawMeta {
            source: SOURCE.into(),
            id: d.ma.clone(),
            url: format!("{BASE}/webcenter/portal/anle/chitietanle?dDocName={}", d.ma),
            fetched_at: chrono::Utc::now(),
            page_sha256: sha256_hex(&r.body),
            attrs: attrs(d),
            cong_bao_url: None,
            cong_bao_title: None,
            files: vec![FileRef {
                name,
                url,
                path: Some(path),
                sha256: Some(sha256_hex(&r.body)),
                bytes: Some(r.body.len() as u64),
                content_type: Some(r.content_type),
            }],
        })?;
        st.moi += 1;
        eprintln!("  + Án lệ {} {}", d.so, d.ten);
    }
    // Chỉ ghi lần chạy, không ghi "checked_at": mốc "tổng hợp đến" của kho là mốc của văn bản quy
    // phạm, nguồn đọc hằng tuần này không được kéo lùi mốc đó.
    // Đọc lại ngay trước khi ghi: lệnh thu khác có thể vừa ghi manifest.
    *manifest = store.load_manifest()?;
    let e = manifest
        .sources
        .entry(SOURCE.into())
        .or_default()
        .entry("an-le".into())
        .or_default();
    e.ten = LOAI.into();
    e.last_run = Some(chrono::Utc::now());
    e.complete = st.errors.is_empty() && limit.is_none();
    store.save_manifest(manifest)?;
    Ok(st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_danh_sach() {
        let h = r#"<i>T&#7893;ng s&#7889; &Aacute;n l&#7879; &#273;&atilde; c&ocirc;ng b&#7889;: <span>90</span> &aacute;n l&#7879;</i>
<table><tbody><tr><td><a href='http://anle.toaan.gov.vn/webcenter/portal/anle/chitietanle?dDocName=TAND377340'>90/2026/AL</a></td>
<td><p><a href="x"><span class="">V&#7873; th&#7849;m quy&#7873;n </span></a></p><div><table><tbody><tr> <td>Số án lệ</td><td><span> 90/2026/AL</span></td><td>Ngày thông qua</td><td><span>21/05/2026</span></td></tr>
<tr><td>Lĩnh vực</td><td> Hành chính </td><td>Ngày áp dụng</td><td>01/07/2026</td></tr><tr><td>Trạng thái </td><td>Đang có hiệu lực</td><td>Ngày công bố</td><td>29/05/2026</td></tr></tbody></table></div></td></tr></table>"#;
        let (r, tong) = parse_list(h);
        assert_eq!(tong, Some(90));
        assert_eq!(r.len(), 1);
        let d = &r[0];
        assert_eq!((d.ma.as_str(), d.so.as_str()), ("TAND377340", "90/2026/AL"));
        assert_eq!(d.ten, "Về thẩm quyền");
        assert_eq!(d.thong_qua, "21/05/2026");
        assert_eq!(d.ap_dung, "01/07/2026");
        assert_eq!(d.cong_bo, "29/05/2026");
        assert_eq!(d.linh_vuc, "Hành chính");
        assert_eq!(d.trang_thai, "Đang có hiệu lực");
        assert_eq!(
            ten_gon("Quyết định giám đốc thẩm số 04/2014/HS-GĐT ngày 16-4-2014 về vụ án “Giết người” đối với bị cáo A"),
            "Về vụ án “Giết người”"
        );
        assert!(!da_bai_bo(&d.trang_thai));
        assert!(da_bai_bo("Đã bị hủy bỏ, thay thế"));
    }
}
