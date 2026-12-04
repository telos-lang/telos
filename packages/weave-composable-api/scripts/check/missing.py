import re
from pathlib import Path

package_root = Path(__file__).resolve().parents[2]
prelude=set('List Map Set Option Result Int String Error Symbol Bool Float Any Dynamic Unit Number System Never Self Some None Ok Arm Site Protocol ArgumentError TypeError Ordering Range Array Tuple Record Object Function Char Bytes'.split())
for f in sorted(package_root.rglob('*.telos')):
    if f.name=='.telos': continue
    src=f.read_text()
    imported=set()
    for m in re.finditer(r'^from\s+\S+\s+import\s+(\([^)]*\)|[^\n]+)',src,re.M):
        imported|={n.strip().split(' as ')[-1].strip() for n in re.sub(r'[()\n]',' ',m.group(1)).split(',') if n.strip()}
    for m in re.finditer(r'^import\s+\S+\s+as\s+(\w+)',src,re.M): imported.add(m.group(1))
    declared=set(re.findall(r'\b(?:class|data|trait|protocol|type|enum)\s+([A-Z]\w*)',src))
    generics=set(re.findall(r'[<,]\s*\**([A-Z]\w*)\s*(?=[>,:])',src))
    code='\n'.join(re.sub(r'"(?:[^"\\]|\\.)*"','""',l.split('//')[0]) for l in src.split('\n') if not l.strip().startswith('from ') and not l.strip().startswith('import '))
    used=set(re.findall(r'(?<![.:\w#])([A-Z]\w*)',code))
    # variant names after ::
    miss=sorted(u for u in used-imported-declared-prelude-generics if len(u)>1)
    if miss: print(f.relative_to(package_root).as_posix(), miss)
