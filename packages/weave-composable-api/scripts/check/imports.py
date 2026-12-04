import re
from pathlib import Path

package_root = Path(__file__).resolve().parents[2]
universe_root = package_root.parents[1] / 'packages' / 'universe' / 'src'
files = sorted(package_root.rglob('*.telos'))

# gather universe exports per module path
def modfile(mod):
    p=mod.split('.')[1:]
    cands=[universe_root.joinpath(*p).with_suffix('.telos'), universe_root.joinpath(*p,'.telos')]
    return [c for c in cands if c.exists()]

missing=set()
for f in files:
    src=f.read_text()
    # join parenthesized imports
    for m in re.finditer(r'^from\s+(universe[\w.]*)\s+import\s+(\([^)]*\)|[^\n]+)',src,re.M):
        mod=m.group(1); names=[n.strip() for n in re.sub(r'[()\n]',' ',m.group(2)).split(',') if n.strip()]
        mf=modfile(mod)
        if not mf: missing.add((mod,'<module>',f.relative_to(package_root).as_posix())); continue
        text=''.join(x.read_text() for x in mf)
        for n in names:
            n=n.split(' as ')[0].strip()
            if not re.search(r'\b(class|data|trait|enum|alias|type|protocol|export)\b[^\n]*\b'+re.escape(n)+r'\b',text) and not re.search(r'export[^\n]*\b'+re.escape(n)+r'\b',text):
                missing.add((mod,n,f.relative_to(package_root).as_posix()))
for x in sorted(missing): print(*x)
