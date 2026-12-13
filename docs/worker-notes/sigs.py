import re, pathlib

def sigs():
    out = {}
    for f in sorted(pathlib.Path('src').glob('*.rs')):
        t = f.read_text()
        if f.stem == 'float':
            tr = t.split("pub trait Float:", 1)[1].split("\n}", 1)[0]
            for m in re.finditer(r"^    fn (\w+)(<[^>]*>)?\(([^;]*?)\)( -> [^;]+)?;", tr, re.M):
                out[m.group(1)] = ('Float', 'fn %s%s(%s)%s' % (m.group(1), m.group(2) or '', ' '.join(m.group(3).split()), m.group(4) or ''))
            continue
        for m in re.finditer(r"^pub fn (\w+)(<[^(]*>)?\(([^{]*?)\)( -> [^{]+?)? \{", t, re.M | re.S):
            out[m.group(1)] = (f.stem, 'pub fn %s%s(%s)%s' % (m.group(1), m.group(2) or '', ' '.join(m.group(3).split()), ' '.join((m.group(4) or '').split())))
    return out

if __name__ == '__main__':
    for k, (m, s) in sigs().items():
        print(m, s[:240])
