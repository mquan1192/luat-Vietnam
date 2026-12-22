"""Đo máy tìm QLaw ở cấp văn bản và cấp điều (Đợt 1, 21/12/2026).
Dùng: python3 -I do-v3.py <địa chỉ luat-web> <file nhãn điều> <bộ câu .tsv>...  [--ra kq.tsv]
- Cấp văn bản: chấm như do-bo-cau-hoi-v2.py (nhóm kết quả có số hiệu đúng).
- Cấp điều: danh sách điều = các điều trong nhóm kết quả, theo thứ tự trên trang. Trúng = nhóm có số hiệu đúng
  và tên điều (gập dấu) bắt đầu bằng một tên trong file nhãn; tên nhãn từ 5 âm tiết trở lên thì không bắt
  buộc số hiệu (văn bản mới cùng nội dung, vd. nghị định thay thế, vẫn tính là đúng). "Thẻ": thẻ Điều khớp
  nhất đúng điều.
"""
import sys,re,html,urllib.parse,urllib.request,unicodedata,time,os,statistics
def gap(s):
    s=unicodedata.normalize('NFD',html.unescape(s).lower()).replace('đ','d')
    return ' '.join(''.join(c for c in s if unicodedata.category(c)!='Mn').replace(',',' ').split())
args=sys.argv[1:]; ra=None
if '--ra' in args: i=args.index('--ra'); ra=args[i+1]; del args[i:i+2]
base,nhan_f,bo=args[0],args[1],args[2:]
nhan={}; nhom={}; theo_nhom={}
for l in open(nhan_f,encoding='utf-8'):
    if l.startswith('#') or not l.strip(): continue
    c=l.rstrip('\n').split('\t'); q,g=c[1],c[2]; nhan[q]=[gap(t) for t in g.rstrip(' *').split(';')]
    if len(c)>3: nhom[q]=c[3]
dong=[]; tg=[]
for f in bo:
    ten=os.path.basename(f); n=0; v=[0,0,0,0.0]; d=[0,0,0,0,0.0]; kc=0; kd=[0,0]
    for line in open(f,encoding='utf-8'):
        if line.startswith('#') or '\t' not in line: continue
        p=line.rstrip('\n').split('\t'); q,exp=p[-2],set(p[-1].split('|'))
        if exp=={'-'}:  # câu không có đáp án: chỉ đếm thẻ "Điều khớp nhất" hiện ra (báo nhầm)
            s=urllib.request.urlopen(base+'/tim?q='+urllib.parse.quote(q)).read().decode()
            sai=int('class="ddau"' in s); kd[0]+=1; kd[1]+=sai
            dong.append(f"{ten}\t{q}\t-\t-\t{'the-nham' if sai else 'khong-the'}"); continue
        n+=1
        t=time.perf_counter(); s=urllib.request.urlopen(base+'/tim?q='+urllib.parse.quote(q)).read().decode(); tg.append(time.perf_counter()-t)
        grps=re.split(r'<details class="grp"',s)[1:]
        rv=None; dieu=[]
        for i,g in enumerate(grps):
            so=set()
            for x in re.findall(r'class="num"[^>]*>([^<]*\d/[^<]*)<',g): so.update(t for t in html.unescape(x).split(' ') if '/' in t)
            dung=bool(so&exp)
            if rv is None and dung: rv=i+1
            for h in re.findall(r'<li class="hit">.*?<h3><a [^>]*>(.*?)</a></h3>',g,re.S):
                dieu.append((dung,gap(re.sub('<[^>]+>','',h))))
        g_=nhan.get(q,[])
        khop=lambda ok,h: any(h.startswith(x) and (ok or len(x.split())>=5) for x in g_)
        rd=next((k+1 for k,(ok,h) in enumerate(dieu) if khop(ok,h)),None)
        m=re.search(r'<section class="ddau".*?<h2><a [^>]*>Điều [^.]*\.\s*(.*?)</a></h2><p class="ddau-vb num"[^>]*>([^<]*)',s,re.S)
        the=None
        if m:
            vb=set(t for t in html.unescape(m.group(2)).split(' ') if '/' in t)
            vb={x.rstrip(':') for x in vb}
            the=khop(bool(vb&exp),gap(m.group(1)))
            kc+=1
        v[0]+=rv==1; v[1]+=bool(rv and rv<=3); v[2]+=bool(rv and rv<=10); v[3]+=1/rv if rv else 0
        d[0]+=rd==1; d[1]+=bool(rd and rd<=3); d[2]+=bool(rd and rd<=10); d[3]+=bool(the); d[4]+=1/rd if rd else 0
        if q in nhom:
            t_=theo_nhom.setdefault(nhom[q],[0,0,0]); t_[0]+=1; t_[1]+=bool(rd and rd<=3); t_[2]+=bool(the)
        dong.append(f"{ten}\t{q}\t{rv or '-'}\t{rd or '-'}\t{'' if the is None else int(the)}")
    print(f"{ten:34} n={n:2} | VB top1/3/10 {v[0]:2}/{v[1]:2}/{v[2]:2} MRR {v[3]/n:.2f} | ĐIỀU top1/3/10 {d[0]:2}/{d[1]:2}/{d[2]:2} MRR {d[4]/n:.2f} | thẻ đúng {d[3]}/{kc}"+(f" | không đáp án: thẻ hiện nhầm {kd[1]}/{kd[0]}" if kd[0] else ''))
for k,t_ in sorted(theo_nhom.items()): print(f"   nhóm {k:12} n={t_[0]:2} điều top3 {t_[1]:2} thẻ đúng {t_[2]:2}")
tg.sort(); print(f"thời gian một lượt tìm: p50 {statistics.median(tg)*1000:.0f} ms, p95 {tg[int(len(tg)*.95)-1]*1000:.0f} ms ({len(tg)} lượt)")
if ra: open(ra,'w',encoding='utf-8').write('bộ\tcâu\thạng VB\thạng điều\tthẻ đúng\n'+'\n'.join(dong)+'\n')
