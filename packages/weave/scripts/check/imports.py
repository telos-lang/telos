import re,os,sys,glob
root='packages/weave'; uni='packages/universe/src'
files=[f for f in glob.glob(root+'/**/*.telos',recursive=True)]
# gather universe exports per module path
def modfile(mod):
    p=mod.split('.')[1:]
    cands=[os.path.join(uni,*p)+'.telos', os.path.join(uni,*p,'.telos')]
    return [c for c in cands if os.path.exists(c)]
missing=set()
for f in files:
    src=open(f).read()
    # join parenthesized imports
    for m in re.finditer(r'^from\s+(universe[\w.]*)\s+import\s+(\([^)]*\)|[^\n]+)',src,re.M):
        mod=m.group(1); names=[n.strip() for n in re.sub(r'[()\n]',' ',m.group(2)).split(',') if n.strip()]
        mf=modfile(mod)
        if not mf: missing.add((mod,'<module>',f)); continue
        text=''.join(open(x).read() for x in mf)
        for n in names:
            n=n.split(' as ')[0].strip()
            if not re.search(r'\b(class|data|trait|enum|alias|type|protocol|export)\b[^\n]*\b'+re.escape(n)+r'\b',text) and not re.search(r'export[^\n]*\b'+re.escape(n)+r'\b',text):
                missing.add((mod,n,f.replace(root+'/','')))
for x in sorted(missing): print(*x)
