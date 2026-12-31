from pathlib import Path
import gzip,sys,hashlib,os,shutil,json
root=Path(__file__).parent
folder=root/'target/release/deps'
def digest(f):
    with (gzip.open(f,'rb') if f.suffix=='.gz' else open(f,'rb')) as fh:
        return hashlib.file_digest(fh,'sha256').hexdigest()
if sys.argv[1]=='pack':
    for f in sorted(folder.glob('lib*.r*')):
        if f.suffix not in ('.rlib','.rmeta') or f.stat().st_size<5_000_000 or f.stat().st_nlink>1: continue
        packed=root/(f.name+'.gz')
        h=digest(f)
        with open(f,'rb') as src,gzip.open(packed,'wb',compresslevel=1) as dest: shutil.copyfileobj(src,dest)
        assert digest(packed)==h
        shutil.copystat(f,packed)
        print(f.name,h,f.stat().st_size,packed.stat().st_size,f.stat().st_mtime_ns,flush=True)
        f.unlink()
else:
    for packed in sorted(root.glob('lib*.gz')):
        f=folder/packed.stem
        assert not f.exists()
        with gzip.open(packed,'rb') as src,open(f,'wb') as dest: shutil.copyfileobj(src,dest)
        assert digest(f)==digest(packed)
        shutil.copystat(packed,f)
        print('Restored',f.name,digest(f),f.stat().st_mtime_ns,flush=True)
        packed.unlink()
