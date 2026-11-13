import re,glob
for f in sorted(glob.glob('**/*.telos',recursive=True)):
    if f.endswith('/.telos') or f=='.telos': continue
    src=open(f).read()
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
    if unused: print(f, unused)
