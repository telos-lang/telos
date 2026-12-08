import pathlib,os,collections,datetime,json,re,stat
D=pathlib.Path.home()/'telos-perf-targets/archon-perf-observability-debug/debug';I=D/'incremental'; S=pathlib.Path(__file__).parent
F=D/'.fingerprint'; cutoff=datetime.datetime(2026,12,8,7).timestamp()
# Cargo's dependency fingerprints encode little-endian u64; use the actual
# successful JSON/marker pairs and keep transitive dependencies of newest units.
rows={}; byhash=collections.defaultdict(list); units=collections.defaultdict(list)
for f in F.glob('*/*.json'):
 try:
  j=json.loads(f.read_text()); m=f.with_suffix(''); h=m.read_text().strip(); assert re.fullmatch('[0-9a-f]{16}',h)
 except (OSError,ValueError,AssertionError):continue
 key=f.parent.name; row=(f,j,m.stat().st_mtime); rows[key]=row;byhash[h].append(key)
 sig=(key.rsplit('-',1)[0],f.name,tuple((k,json.dumps(j.get(k),sort_keys=True)) for k in ['rustc','features','target','profile','path','rustflags','config','compile_kind']))
 units[sig].append(key)
latest={max(v,key=lambda k:rows[k][2]) for v in units.values()}; protected=set(latest);pending=list(latest)
while pending:
 k=pending.pop()
 for dep in rows[k][1].get('deps',[]):
  for q in byhash.get(int(dep[3]).to_bytes(8,'little').hex(),[]):
   if q not in protected:protected.add(q);pending.append(q)
meta={p.stat().st_ino:p.name for p in (D/'deps').glob('*.rmeta')}; executables=collections.defaultdict(list)
for p in (D/'deps').iterdir():
 if p.is_file() and p.stat().st_mode&stat.S_IXUSR and re.fullmatch(r'.+-[0-9a-f]{16}',p.name):
  g,h=p.name.rsplit('-',1);executables[g].append((p.stat().st_mtime,h,p.name))
# Only remove old variants with a positively matched superseded Cargo unit.
# Keep all ambiguous or unlinked variants, even when old.
variants=[];rem=[];generations=[];keep=[]
for p in sorted(I.iterdir()):
 if not p.is_dir() or p.is_symlink():continue
 ss=[q for q in p.iterdir() if q.is_dir() and q.name.startswith('s-')]; done=[q for q in ss if not q.name.endswith('-working') and all((q/f).is_file() and (q/f).stat().st_size>0 for f in ['dep-graph.bin','query-cache.bin','work-products.bin'])]
 if not done:keep.append({'path':str(p),'reason':'no verified complete generation'});continue
 newest=max(done,key=lambda q:q.stat().st_mtime);m=max([q.stat().st_mtime for q in ss]+[p.stat().st_mtime]);g=p.name.rsplit('-',1)[0]; candidates=[]
 r=newest/'metadata.rmeta'
 if r.exists():
  out=meta.get(r.stat().st_ino)
  if out:
   h=out.rsplit('-',1)[-1].removesuffix('.rmeta');candidates=[k for k in rows if k.endswith('-'+h)]
 else:
  # For executables without rmeta use a uniquely close output timestamp and crate name.
  hits=[(abs(t-newest.stat().st_mtime),h,n) for t,h,n in executables[g] if abs(t-newest.stat().st_mtime)<8]
  if len(hits)==1:candidates=[k for k in rows if k.endswith('-'+hits[0][1])]
 # A recently used configuration or any still-selected dependency stays.
 reason='recent' if m>=cutoff else 'unmapped or active'
 if m<cutoff and len(candidates)==1 and candidates[0] not in protected and len(done)==len(ss):
  rem.append({'path':str(p),'unit':candidates[0],'newest':newest.name,'reason':'superseded successful Cargo unit, not in retained fingerprint closure'});continue
 keep.append({'path':str(p),'unit':candidates,'newest':newest.name,'reason':reason})
 # Completed superseded sessions only; preserve all working/unknown generations.
 for q in done:
  if q!=newest and q.stat().st_mtime<newest.stat().st_mtime:
   generations.append({'path':str(q),'keep':str(newest),'reason':'older complete generation in retained variant'})
def stats(entries):
 counts=collections.Counter();st={}
 for r in entries:
  for root,ds,fs in os.walk(r['path']):
   for f in fs:
    x=os.lstat(os.path.join(root,f));k=(x.st_dev,x.st_ino);counts[k]+=1;st[k]=x
 return {'count':len(entries),'allocated_bytes':sum(x.st_blocks*512 for x in st.values()),'fully_contained_bytes':sum(x.st_blocks*512 for k,x in st.items() if counts[k]>=x.st_nlink)}
plan={'variants':rem,'generations':generations,'retained':keep,'stats':{'variants':stats(rem),'generations':stats(generations),'combined':stats(rem+generations)}};(S/'incremental-plan.json').write_text(json.dumps(plan,indent=2)+'\n');print(json.dumps(plan['stats'],indent=2));print('delete variants:');print('\n'.join(r['path'].split('/')[-1]+' '+r['unit'] for r in rem));print('retained',len(keep));print('protected major units:');print('\n'.join(r['path'].split('/')[-1]+' '+str(r.get('unit')) for r in keep if r['path'].split('/')[-1].startswith(('telos_core-','telos_semantic-','semantic-','archon-','telos_compiler_artifact-'))))
