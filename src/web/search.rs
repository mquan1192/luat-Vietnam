//! Chỉ mục tìm kiếm Tantivy dựng từ `data/`: mỗi Điều là một mục, cộng một mục cho mỗi văn bản.
//! Tìm được cả khi gõ không dấu (trường *_kd gập dấu về ASCII).

use crate::build::VanBan;
use crate::structure::Kind;
use anyhow::{Context, Result};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use tantivy::collector::{Count, TopDocs};
use tantivy::query::{BooleanQuery, ConstScoreQuery, Occur, Query, QueryParser, TermQuery};
use tantivy::schema::{
    Field, IndexRecordOption, Schema, TextFieldIndexing, TextOptions, Value, STORED, STRING,
};
use tantivy::snippet::SnippetGenerator;
use tantivy::tokenizer::{
    AsciiFoldingFilter, LowerCaser, RemoveLongFilter, SimpleTokenizer, TextAnalyzer,
};
use tantivy::{doc, Index, IndexReader, ReloadPolicy, Searcher, TantivyDocument, Term};
use unicode_normalization::UnicodeNormalization;

/// Đổi số này khi đổi schema để chỉ mục tự dựng lại.
const SCHEMA_VERSION: &str = "2";

#[derive(Clone, Copy)]
pub struct Fields {
    id: Field,
    kind: Field,
    anchor: Field,
    title: Field,
    heading: Field,
    heading_kd: Field,
    body: Field,
    body_kd: Field,
    vb: Field,
    vb_kd: Field,
    loai: Field,
    nam: Field,
    /// Lĩnh vực (mỗi nhóm một giá trị; "-" = chưa xếp loại).
    lv: Field,
    /// Tình trạng hiệu lực ("-" = chưa rõ).
    tt: Field,
}

pub struct Search {
    index: Index,
    reader: IndexReader,
    f: Fields,
    /// Mọi giá trị loại và năm có trong chỉ mục, để đếm theo từng giá trị khi lọc.
    loai_vals: Vec<String>,
    nam_vals: Vec<String>,
    lv_vals: Vec<String>,
}

/// Loại văn bản được đẩy lên khi chọn "Ưu tiên luật trước".
pub const LOAI_LUAT: [&str; 4] = ["Luật", "Bộ luật", "Hiến pháp", "Văn bản hợp nhất"];

pub struct Hit {
    pub id: String,
    pub kind: String,
    pub anchor: String,
    pub title: String,
    pub heading: String,
    /// HTML đã thoát ký tự, có <b> quanh từ khớp.
    pub snippet_html: String,
}

pub struct Results {
    pub total: usize,
    pub hits: Vec<Hit>,
    /// Số kết quả theo từng loại (đã áp bộ lọc năm), chỉ các loại có kết quả.
    pub loai: Vec<(String, usize)>,
    /// Số kết quả theo từng năm (đã áp bộ lọc loại), năm mới trước.
    pub nam: Vec<(String, usize)>,
    /// Số kết quả theo lĩnh vực (đã áp các bộ lọc khác); "-" = chưa xếp loại.
    pub lv: Vec<(String, usize)>,
    /// Số kết quả theo tình trạng hiệu lực (đã áp các bộ lọc khác).
    pub tt: Vec<(String, usize)>,
}

/// Bộ lọc của trang tìm; chuỗi rỗng = không lọc.
#[derive(Clone, Copy, Default)]
pub struct Filt<'a> {
    pub loai: &'a str,
    pub nam: &'a str,
    pub lv: &'a str,
    pub tt: &'a str,
}

pub const TINH_TRANG: [&str; 3] = ["con_hieu_luc", "het_hieu_luc", "chua_co_hieu_luc"];

fn term_values(searcher: &Searcher, field: Field) -> Result<Vec<String>> {
    let mut set = BTreeSet::new();
    for seg in searcher.segment_readers() {
        let inv = seg.inverted_index(field)?;
        let mut st = inv.terms().stream()?;
        while st.advance() {
            if let Ok(v) = std::str::from_utf8(st.key()) {
                set.insert(v.to_string());
            }
        }
    }
    Ok(set.into_iter().collect())
}

fn term_q(field: Field, v: &str) -> Box<dyn Query> {
    Box::new(TermQuery::new(
        Term::from_field_text(field, v),
        IndexRecordOption::Basic,
    ))
}

fn schema() -> (Schema, Fields) {
    let mut b = Schema::builder();
    let text = |tok: &str, stored: bool| {
        let o = TextOptions::default().set_indexing_options(
            TextFieldIndexing::default()
                .set_tokenizer(tok)
                .set_index_option(IndexRecordOption::WithFreqsAndPositions),
        );
        if stored {
            o.set_stored()
        } else {
            o
        }
    };
    let f = Fields {
        id: b.add_text_field("id", STRING | STORED),
        kind: b.add_text_field("kind", STRING | STORED),
        anchor: b.add_text_field("anchor", STORED),
        title: b.add_text_field("title", STORED),
        heading: b.add_text_field("heading", text("vi", true)),
        heading_kd: b.add_text_field("heading_kd", text("vi_kd", false)),
        body: b.add_text_field("body", text("vi", true)),
        body_kd: b.add_text_field("body_kd", text("vi_kd", false)),
        vb: b.add_text_field("vb", text("vi", false)),
        vb_kd: b.add_text_field("vb_kd", text("vi_kd", false)),
        loai: b.add_text_field("loai", STRING),
        nam: b.add_text_field("nam", STRING),
        lv: b.add_text_field("lv", STRING),
        tt: b.add_text_field("tt", STRING),
    };
    (b.build(), f)
}

fn register_tokenizers(index: &Index) {
    let vi = TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(40))
        .filter(LowerCaser)
        .build();
    let kd = TextAnalyzer::builder(SimpleTokenizer::default())
        .filter(RemoveLongFilter::limit(40))
        .filter(LowerCaser)
        .filter(AsciiFoldingFilter)
        .build();
    index.tokenizers().register("vi", vi);
    index.tokenizers().register("vi_kd", kd);
}

pub fn anchor_of(so: &str) -> String {
    format!("dieu-{so}")
}

fn fingerprint(data_root: &Path) -> Result<String> {
    let mut cat = fs::read(data_root.join("data/catalog.json"))
        .context("thiếu data/catalog.json (chạy luat build)")?;
    // Gói goi/ đổi (tải bản mới) thì cũng dựng lại chỉ mục.
    if let Ok(g) = fs::read(
        data_root
            .join(crate::build::GOI_DIR)
            .join("data/catalog.json"),
    ) {
        cat.extend_from_slice(&g);
    }
    Ok(format!(
        "{SCHEMA_VERSION}:{}",
        crate::store::sha256_hex(&cat)
    ))
}

/// Xóa nội dung bên trong `dir` nhưng giữ nguyên chính thư mục đó.
/// Dưới systemd (ProtectSystem=strict, ReadWritePaths=<dir>) tiến trình chỉ ghi được bên trong
/// `dir`, không xóa được chính nó. File fingerprint xóa trước tiên: bị ngắt giữa chừng thì lần
/// chạy sau vẫn thấy thiếu fingerprint và dựng lại.
fn clear_dir(dir: &Path, fp_path: &Path) -> Result<()> {
    match fs::remove_file(fp_path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(e).with_context(|| format!("xóa {}", fp_path.display()));
        }
    }
    for entry in fs::read_dir(dir).with_context(|| format!("đọc {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        // file_type() không đi theo symlink: symlink tới thư mục chỉ gỡ link, không xóa đích.
        let r = if entry.file_type()?.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        r.with_context(|| format!("xóa {}", path.display()))?;
    }
    Ok(())
}

impl Search {
    /// Mở chỉ mục ở `index_dir`; dựng lại nếu dữ liệu hoặc schema đổi.
    pub fn open_or_build(data_root: &Path, index_dir: &Path, ids: &[String]) -> Result<Self> {
        let fp = fingerprint(data_root)?;
        let fp_path = index_dir.join("fingerprint");
        let fresh = fs::read_to_string(&fp_path)
            .map(|s| s == fp)
            .unwrap_or(false);
        let (schema, f) = schema();
        let index = if fresh {
            Index::open_in_dir(index_dir)?
        } else {
            if index_dir.exists() {
                clear_dir(index_dir, &fp_path)?;
            } else {
                fs::create_dir_all(index_dir)
                    .with_context(|| format!("tạo {}", index_dir.display()))?;
            }
            let index = Index::create_in_dir(index_dir, schema)?;
            register_tokenizers(&index);
            Self::fill(&index, f, data_root, ids)?;
            fs::write(&fp_path, &fp)?;
            index
        };
        register_tokenizers(&index);
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()?;
        let searcher = reader.searcher();
        let loai_vals = term_values(&searcher, f.loai)?;
        let mut nam_vals = term_values(&searcher, f.nam)?;
        nam_vals.reverse();
        let lv_vals = term_values(&searcher, f.lv)?;
        Ok(Search {
            index,
            reader,
            f,
            loai_vals,
            nam_vals,
            lv_vals,
        })
    }

    fn fill(index: &Index, f: Fields, data_root: &Path, ids: &[String]) -> Result<()> {
        // Một luồng, 50 MB, đọc từng văn bản một: chậm hơn chút nhưng giữ RAM thấp trên máy nhà.
        let mut w = index.writer_with_num_threads(1, 50_000_000)?;
        for id in ids {
            let d = load_doc(data_root, id)?;
            let d = &d;
            let title = if d.so_ky_hieu.is_empty() {
                format!("{}: {}", d.loai, d.trich_yeu)
            } else {
                format!("{} {}: {}", d.loai, d.so_ky_hieu, d.trich_yeu)
            };
            let vb = format!("{} {} {} {}", d.loai, d.so_ky_hieu, d.trich_yeu, d.co_quan);
            let nam = d
                .ngay_ban_hanh
                .map(|x| x.format("%Y").to_string())
                .unwrap_or_default();
            let intro: String = d
                .cau_truc
                .iter()
                .find(|n| n.kind != Kind::Dieu)
                .map(|n| {
                    n.noi_dung
                        .iter()
                        .take(6)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default();
            let extra = |x: &mut TantivyDocument| {
                if d.linh_vuc.is_empty() {
                    x.add_text(f.lv, "-");
                }
                for l in &d.linh_vuc {
                    x.add_text(f.lv, l);
                }
                x.add_text(
                    f.tt,
                    if d.tinh_trang.is_empty() {
                        "-"
                    } else {
                        d.tinh_trang.as_str()
                    },
                );
            };
            let mut vdoc = doc!(
                f.id => d.id.clone(), f.kind => "vb", f.anchor => "", f.title => title.clone(),
                f.heading => title.clone(), f.heading_kd => title.clone(),
                f.body => intro.clone(), f.body_kd => intro,
                f.vb => vb.clone(), f.vb_kd => vb.clone(),
                f.loai => d.loai.clone(), f.nam => nam.clone(),
            );
            extra(&mut vdoc);
            w.add_document(vdoc)?;
            for n in d.cau_truc.iter().filter(|n| n.kind == Kind::Dieu) {
                let body = n.noi_dung.join("\n");
                let heading = n.heading();
                let mut ddoc = doc!(
                    f.id => d.id.clone(), f.kind => "dieu", f.anchor => anchor_of(&n.so), f.title => title.clone(),
                    f.heading => heading.clone(), f.heading_kd => heading,
                    f.body => body.clone(), f.body_kd => body,
                    f.vb => vb.clone(), f.vb_kd => vb.clone(),
                    f.loai => d.loai.clone(), f.nam => nam.clone(),
                );
                extra(&mut ddoc);
                w.add_document(ddoc)?;
            }
        }
        w.commit()?;
        w.wait_merging_threads()?;
        Ok(())
    }

    pub fn search(
        &self,
        q: &str,
        loai: Option<&str>,
        nam: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<Results> {
        let fl = Filt {
            loai: loai.unwrap_or(""),
            nam: nam.unwrap_or(""),
            ..Filt::default()
        };
        self.search_ex(q, fl, offset, limit, false)
    }

    /// `luat_truoc`: cộng điểm cho Luật, Bộ luật, Hiến pháp, Văn bản hợp nhất để chúng lên đầu
    /// trong các kết quả khớp ngang nhau (không loại kết quả nào, không đổi tổng số).
    pub fn search_ex(
        &self,
        q: &str,
        fl: Filt,
        offset: usize,
        limit: usize,
        luat_truoc: bool,
    ) -> Result<Results> {
        let f = self.f;
        let q: String = q.nfc().collect();
        let mut qp = QueryParser::for_index(
            &self.index,
            vec![f.heading, f.body, f.vb, f.heading_kd, f.body_kd, f.vb_kd],
        );
        qp.set_conjunction_by_default();
        qp.set_field_boost(f.heading, 3.0);
        qp.set_field_boost(f.vb, 1.5);
        qp.set_field_boost(f.heading_kd, 1.5);
        qp.set_field_boost(f.body_kd, 0.5);
        qp.set_field_boost(f.vb_kd, 0.7);
        let (main, _errors) = qp.parse_query_lenient(&q);
        let mut clauses: Vec<(Occur, Box<dyn Query>)> = vec![(Occur::Must, main.box_clone())];
        for (field, v) in [
            (f.loai, fl.loai),
            (f.nam, fl.nam),
            (f.lv, fl.lv),
            (f.tt, fl.tt),
        ] {
            if !v.is_empty() {
                clauses.push((Occur::Must, term_q(field, v)));
            }
        }
        if luat_truoc {
            for l in LOAI_LUAT {
                clauses.push((
                    Occur::Should,
                    Box::new(ConstScoreQuery::new(term_q(f.loai, l), 12.0)),
                ));
            }
        }
        let query = BooleanQuery::new(clauses);
        let searcher = self.reader.searcher();
        let (top, total) = searcher.search(
            &query,
            &(
                TopDocs::with_limit(limit.max(1))
                    .and_offset(offset)
                    .order_by_score(),
                Count,
            ),
        )?;
        let mut snip_body = SnippetGenerator::create(&searcher, &*main, f.body)?;
        snip_body.set_max_num_chars(240);
        let mut hits = Vec::new();
        for (_score, addr) in top {
            let d: TantivyDocument = searcher.doc(addr)?;
            let s = |fl: Field| {
                d.get_first(fl)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            let mut snippet_html = snip_body.snippet_from_doc(&d).to_html();
            if snippet_html.trim().is_empty() {
                // Gõ không dấu: bộ tô sáng không khớp được trường có dấu, lấy đoạn đầu.
                let body = s(f.body);
                let cut: String = body.chars().take(240).collect();
                snippet_html = super::html::esc(&cut);
                if body.chars().count() > 240 {
                    snippet_html.push('…');
                }
            }
            hits.push(Hit {
                id: s(f.id),
                kind: s(f.kind),
                anchor: s(f.anchor),
                title: s(f.title),
                heading: s(f.heading),
                snippet_html,
            });
        }
        // Cột lọc: mỗi nhóm đếm theo từng giá trị với các bộ lọc của nhóm khác.
        let all = [
            (f.loai, fl.loai),
            (f.nam, fl.nam),
            (f.lv, fl.lv),
            (f.tt, fl.tt),
        ];
        let count = |field: Field, v: &str| -> Result<usize> {
            let mut c: Vec<(Occur, Box<dyn Query>)> = vec![
                (Occur::Must, main.box_clone()),
                (Occur::Must, term_q(field, v)),
            ];
            for (of, ov) in all.iter().filter(|(of, ov)| *of != field && !ov.is_empty()) {
                c.push((Occur::Must, term_q(*of, ov)));
            }
            Ok(searcher.search(&BooleanQuery::new(c), &Count)?)
        };
        let tally = |field: Field, vals: &[String]| -> Result<Vec<(String, usize)>> {
            let mut out = Vec::new();
            for v in vals {
                let n = count(field, v)?;
                if n > 0 {
                    out.push((v.clone(), n));
                }
            }
            Ok(out)
        };
        let mut loai_n = tally(f.loai, &self.loai_vals)?;
        loai_n.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let nam_n = tally(f.nam, &self.nam_vals)?;
        let mut lv_n = tally(f.lv, &self.lv_vals)?;
        lv_n.sort_by(|a, b| (a.0 == "-").cmp(&(b.0 == "-")).then(b.1.cmp(&a.1)));
        let tt_vals: Vec<String> = TINH_TRANG.iter().map(|x| x.to_string()).collect();
        let tt_n = tally(f.tt, &tt_vals)?;
        Ok(Results {
            total,
            hits,
            loai: loai_n,
            nam: nam_n,
            lv: lv_n,
            tt: tt_n,
        })
    }
}

pub fn load_doc(data_root: &Path, id: &str) -> Result<VanBan> {
    let mut p = data_root.join("data/van-ban").join(format!("{id}.json"));
    if !p.exists() {
        p = data_root
            .join(crate::build::GOI_DIR)
            .join("data/van-ban")
            .join(format!("{id}.json"));
    }
    let bytes = fs::read(&p).with_context(|| format!("đọc {}", p.display()))?;
    Ok(serde_json::from_slice(&bytes)?)
}

pub fn default_index_dir(data_root: &Path) -> PathBuf {
    data_root.join(".index")
}
