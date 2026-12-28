import random, subprocess as sp, time, tempfile, json, shutil, sys, statistics
from pathlib import Path
def generate(ext, seed=42):
    rng=random.Random(seed)
    py=ext=='py'
    end='' if py else ';'
    head={'py':[], 'rs':[], 'java':['public class Race {'],'cpp':['#include <stdio.h>'],'c':['#include <stdio.h>']}[ext]
    main={'py':['v = 17'],'rs':['fn main() {','let mut v: i32 = 17;'],'java':['public static void main(String[] args) {','int v = 17;']}.get(ext,['int main(void) {','int v = 17;'])
    tail={'py':['print(v)'],'rs':['println!("{}", v);','}'],'java':['System.out.println(v);','}','}']}.get(ext,['printf("%d\\n", v);','return 0;','}'])
    v=17
    for i in range(100):
        head.append({'py':f'def step{i}(v):','rs':f'fn step{i}(mut v: i32) -> i32 {{','java':f'static int step{i}(int v) {{'}.get(ext,f'int step{i}(int v) {{'))
        for j in range(195+(i<94)):
            a,b=rng.randint(2,99),rng.randint(1,9999)
            head.append(f'    v = (v * {a} + {b}) % 100003'+end)
            v=(v*a+b)%100003
        head.extend(['    return v'+end,'' if py else '}'])
        main.append(f'v = step{i}(v)'+end)
    lines=head+main+tail
    assert 19990<len(lines)<=20000
    return '\n'*(20000-len(lines))+'\n'.join(lines)+'\n',str(v)
def run(cmd,expected=None):
    start=time.perf_counter_ns()
    p=sp.run(cmd,capture_output=True,timeout=180)
    ms=(time.perf_counter_ns()-start)/1e6
    if p.returncode or (expected!=None and p.stdout.decode()!=expected+'\n'):
        raise RuntimeError((cmd,p.stderr[:500],p.stdout[:100],expected))
    return ms
def trial(ext,fmb,seed):
    src,expected=generate(ext,seed)
    with tempfile.TemporaryDirectory() as d:
        file=Path(d)/('Race.'+ext)
        file.write_text(src)
        out=d+'/app'
        javac=['javac'] if shutil.which('javac') else ['java','-m','jdk.compiler/com.sun.tools.javac.Main']
        if fmb: build=[sys.argv[1],'--native',file,'-o',out]
        elif ext=='java': build=javac+['-proc:none','-d',d,file]
        elif ext=='py': build=['python3','-m','py_compile',file]
        else: build=[dict(c='gcc',cpp='g++',rs='rustc')[ext],file,'-o',out]
        execute=[out]
        if not fmb and ext=='java': execute=['java','-cp',d,'Race']
        b=run(build)
        if not fmb and ext=='py': execute=['python3',next(Path(d).glob('__pycache__/*.pyc'))]
        r=run(execute,expected)
        total=run(['python3',file],expected) if not fmb and ext=='py' else b+r
        return [b,r,total,expected]
if __name__=='__main__':
    for ext in ('py','c','cpp','java','rs'):
        if not Path('Race.'+ext).exists(): Path('Race.'+ext).write_text(generate(ext)[0])
        for f in ([False] if sys.argv[1]=='direct' else [True] if '--only' in sys.argv else [False,True]):
            samples=[trial(ext,f,42+i) for i in range(3)]
            print(ext,'FMB' if f else 'direct',*[round(statistics.median(x),3) for x in list(zip(*samples))[:3]],json.dumps(samples),flush=True)
