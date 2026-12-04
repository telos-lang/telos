import re
from pathlib import Path

package_root = Path(__file__).resolve().parents[2]
for f in sorted(package_root.rglob('*.telos')):
    if f.name=='.telos': continue
    src=f.read_text()
    imports=[]
    body=src
    for m in re.finditer(r'^from\s+\S+\s+import\s+(\([^)]*\)|[^\n]+)\n',src,re.M):
        names=[n.strip().split(' as ')[-1].strip() for n in re.sub(r'[()\n]',' ',m.group(1)).split(',') if n.strip()]
        imports+=names
        body=body.replace(m.group(0),'')
    for m in re.finditer(r'^import\s+\S+\s+as\s+(\w+)',src,re.M):
        imports.append(m.group(1)); body=body.replace(m.group(0),'')
    # strip comments
    code='\n'.join(l.split('//')[0] for l in body.split('\n'))
    unused=[n for n in imports if not re.search(r'\b'+re.escape(n)+r'\b',code)]
    if unused: print(f.relative_to(package_root).as_posix(), unused)
