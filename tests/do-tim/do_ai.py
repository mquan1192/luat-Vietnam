"""Đo khối AI chọn: điều đúng trong 3 điều chọn, điểm cao nhất, thời gian. Mỗi server một lượt, chạy song song.
Dùng: python3 -I do_ai.py <web>[,<web 2>] <nhãn điều> <bộ câu.tsv>... [--ra kq.tsv] [--dich ngon-ngu.tsv en|ja|vi]
--dich: chỉ hỏi các câu có trong file dịch, hỏi bằng thứ tiếng đã chọn, chấm theo nhãn của câu tiếng Việt."""
import sys,re,html,urllib.error,urllib.parse,urllib.request,unicodedata,time,os
from concurrent.futures import ThreadPoolExecutor
def gap(s):
    s=unicodedata.normalize('NFD',html.unescape(s).lower()).replace('đ','d')
    return ' '.join(''.join(c for c in s if unicodedata.category(c)!='Mn').replace(',',' ').split())
a=sys.argv[1:]; ra=None
if '--ra' in a: i=a.index('--ra'); ra=a[i+1]; del a[i:i+2]
dich=None
if '--dich' in a:
    i=a.index('--dich'); cot={'vi':0,'en':1,'ja':2}[a[i+2]]
    dich={c[0]:c[cot] for c in (l.rstrip('\n').split('\t') for l in open(a[i+1],encoding='utf-8') if not l.startswith('#') and '\t' in l)}; del a[i:i+3]
nhan={}
for l in open(a[1],encoding='utf-8'):
    if l.startswith('#') or not l.strip(): continue
    c=l.rstrip('\n').split('\t'); nhan[c[1]]=[gap(t) for t in c[2].rstrip(' *').split(';')]
cau=[]
for f in a[2:]:
    for l in open(f,encoding='utf-8'):
        if l.startswith('#') or '\t' not in l: continue
        p=l.rstrip('\n').split('\t'); cau.append((os.path.basename(f),p[-2],set(p[-1].split('|'))))
if dich is not None: cau=[c for c in cau if c[1] in dich]
from queue import Queue
web=Queue()
for b in a[0].split(','): web.put(b)
def mot(x):
    b=web.get()
    try: return mot_(b,x)
    finally: web.put(b)
def hoi(u):
    # 202 = chưa xong, 503 = hàng chờ đầy: hỏi lại như trình duyệt.
    while True:
        try:
            with urllib.request.urlopen(u) as r:
                if r.status!=202: return r.read().decode()
                cho=int(r.headers.get('Retry-After') or 0)
        except urllib.error.HTTPError as e:
            if e.code!=503: raise
            cho=int(e.headers.get('Retry-After') or 5)
        time.sleep(cho)
def mot_(b,x):
    f,q,exp=x; t=time.perf_counter()
    s=hoi(b+'/tim/ai?q='+urllib.parse.quote(dich[q] if dich else q)); t=time.perf_counter()-t
    m=re.search(r'data-diem="([^"]*)"',s); hang=None
    for k,li in enumerate(re.findall(r'<li>(.*?)</li>',s,re.S)):
        h=re.sub('<[^>]+>','',re.search(r'<h3>(.*?)</h3>',li,re.S).group(1)); h=gap(re.sub(r'^Điều [^.]*\.\s*','',h))
        v=html.unescape(re.sub('<[^>]+>',' ',re.search(r'aichon-vb num"[^>]*>(.*?)</p>',li,re.S).group(1)))
        ok=bool({w.rstrip(':') for w in v.split()}&exp)
        if hang is None and any(h.startswith(y) and (ok or len(y.split())>=5) for y in nhan.get(q,[])): hang=k+1
    return f,q,exp=={'-'},hang,float(m.group(1)) if m else None,t
with ThreadPoolExecutor(web.qsize()) as ex: kq=list(ex.map(mot,cau))
for f in dict.fromkeys(k[0] for k in kq):
    v=[k for k in kq if k[0]==f and not k[2]]
    print(f"{f:34} n={len(v)} top1 {sum(k[3]==1 for k in v)} top3 {sum(bool(k[3]) for k in v)}")
v=[k for k in kq if not k[2]]; print('TỔNG',len(v),'top1',sum(k[3]==1 for k in v),'top3',sum(bool(k[3]) for k in v))
pt=lambda x:' '.join(f'{y:.1f}' for y in ([sorted(x)[int(len(x)*p)] for p in (0,.05,.1,.25,.5,.75)] if x else []))
print('điểm (min,5,10,25,50,75%): đúng',pt([k[4] for k in v if k[3] and k[4] is not None]),'| trượt',pt([k[4] for k in v if not k[3] and k[4] is not None]),'| không đáp án',[k[4] for k in kq if k[2]])
tg=sorted(k[5] for k in kq); print(f"thời gian p50 {tg[len(tg)//2]*1000:.0f} p95 {tg[int(len(tg)*.95)-1]*1000:.0f} ms")
if ra: open(ra,'w',encoding='utf-8').write('\n'.join('\t'.join(map(str,k)) for k in kq)+'\n')
