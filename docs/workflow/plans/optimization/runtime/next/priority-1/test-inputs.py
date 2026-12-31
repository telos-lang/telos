"""Stage the external include_str! fixtures of the test target in the frozen tree."""
from pathlib import Path
import hashlib, os, re, shutil, sys
root=Path(os.environ['CARGO_TARGET_DIR']).resolve().parent/'source'
out=Path(__file__).resolve().parent/'test-includes.txt'
def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
if sys.argv[1]=='stage':
    with out.open('x') as log:
        for source in sorted(Path('telos-core/tests').rglob('*.rs')):
            for name in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',source.read_text()):
                local=(source.parent/name).resolve()
                if not local.is_file():
                    continue
                path=local.relative_to(Path.cwd())
                dest=root/path
                if not dest.exists():
                    dest.parent.mkdir(parents=True,exist_ok=True)
                    shutil.copy2(local,dest)
                    print(sha(dest),path,file=log)
else:
    for line in out.read_text().splitlines():
        expected,path=line.split(' ',1)
        assert (root/path).resolve().is_relative_to(root) and sha(root/path)==expected
        (root/path).unlink()
