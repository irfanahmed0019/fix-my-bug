#!/usr/bin/env python3
"""Five-toolchain FMB comparison. Python 3.10+, Linux, no dependencies."""
import argparse, csv, io, json, os, platform, shutil, statistics, subprocess, sys, tempfile, time, zipfile
from pathlib import Path

LANGS = ("C","Python","Rust","Java","C++")
EXT = dict(zip(LANGS, (".c",".py",".rs",".java",".cpp")))
DIRECT = {"C":"gcc","Python":"CPython","Rust":"rustc","Java":"javac+JAR","C++":"g++"}
def source(lang,n):
    body=f"int state=0; for(int r=0;r<3;r++){{for(int i=0;i<{n};i++){{state=(state+(i%97)*3+r)%1000003;}}}}"
    if lang=="C": return '#include <stdio.h>\nint main(void){'+body+'printf("%d\\n",state);return 0;}\n'
    if lang=="C++": return '#include <cstdio>\nint main(){'+body+'std::printf("%d\\n",state);return 0;}\n'
    if lang=="Java": return 'public class Stress {public static void main(String[] args){'+body+'System.out.println(state);}}\n'
    if lang=="Rust": return f'fn main(){{let mut state=0i32;for r in 0..3{{for i in 0..{n}{{state=(state+(i%97)*3+r)%1000003;}}}}println!("{{}}",state);}}\n'
    return f'state=0\nfor r in range(3):\n    for i in range({n}):\n        state=(state+(i%97)*3+r)%1000003\nprint(state)\n'
def expected(n):
    return str(sum(3*(97*96//2*(n//97)+(n%97)*(n%97-1)//2)*3+n*3 for _ in [0])%1000003).encode()+b'\n'
def command(cmd, timeout=60):
    p=subprocess.run([str(a) for a in cmd],stdout=subprocess.PIPE,stderr=subprocess.PIPE,stdin=subprocess.DEVNULL,timeout=timeout)
    if p.returncode!=0: raise RuntimeError(f"exit {p.returncode}: {p.stderr.decode(errors='replace')[-700:]}")
    return p.stdout
def available(lang):
    if lang=="C": return bool(shutil.which("gcc"))
    if lang=="C++": return bool(shutil.which("g++"))
    if lang=="Rust": return bool(shutil.which("rustc"))
    if lang=="Java": return bool(shutil.which("java"))
    return True
def javac_cmd():
    return ["javac"] if shutil.which("javac") else ["java","-m","jdk.compiler/com.sun.tools.javac.Main"]
def trial(engine,lang,src,kind):
    with tempfile.TemporaryDirectory(prefix="fmb-matrix-") as d:
        d=Path(d); prod=d/("program"+{"Python":".pyc","Java":".jar"}.get(lang,""))
        env_build=time.perf_counter_ns()
        if kind=="FMB":
            command([engine,"--build",src,"-o",prod])
        elif lang=="C":
            command(["gcc","-O0",src,"-o",prod])
        elif lang=="C++":
            command(["g++","-std=c++17","-Wall","-Wextra","-Wpedantic","-fdiagnostics-color=never",src,"-o",prod])
        elif lang=="Rust":
            command(["rustc","--edition=2021","--crate-name","Stress","--error-format=json",src,"-o",prod])
        elif lang=="Python":
            command([sys.executable,"-c","import py_compile,sys;py_compile.compile(sys.argv[1],sys.argv[2],doraise=True)",src,prod])
        elif lang=="Java":
            # Both sides create a runnable JAR, including the same manifest.
            cls=d/"classes";cls.mkdir()
            command(javac_cmd()+["-encoding","UTF-8","-proc:none","-d",cls,"-Xlint:unchecked",src])
            with zipfile.ZipFile(prod,"w",zipfile.ZIP_DEFLATED) as jar:
                jar.writestr("META-INF/MANIFEST.MF","Manifest-Version: 1.0\r\nMain-Class: Stress\r\n\r\n")
                for p in sorted(cls.rglob("*.class")): jar.write(p,p.relative_to(cls).as_posix())
        build=(time.perf_counter_ns()-env_build)/1e6
        run=[sys.executable,prod] if lang=="Python" else ["java","-jar",prod] if lang=="Java" else [prod]
        start=time.perf_counter_ns(); out=command(run,timeout=30); execute=(time.perf_counter_ns()-start)/1e6
    return build,execute,build+execute,out
def version(cmd):
    try:
        p=subprocess.run(cmd,capture_output=True,text=True,timeout=10);return (p.stdout or p.stderr).splitlines()[0]
    except (OSError,subprocess.TimeoutExpired,IndexError):return "unavailable"
def med(samples):
    return tuple(statistics.median(x[i] for x in samples) for i in range(3))
def main():
    p=argparse.ArgumentParser();p.add_argument("--engine",type=Path,required=True);p.add_argument("--repeat",type=int,default=5);p.add_argument("--lang",choices=LANGS,nargs="+",default=LANGS);p.add_argument("--out",type=Path,default=Path("matrix-results"));a=p.parse_args()
    if not 1<=a.repeat<=100:p.error("repeat must be 1–100")
    a.out.mkdir(parents=True,exist_ok=True);engine=a.engine.resolve(); records=[];summaries=[]
    print("FMB v0.8.0 | Direct toolchain vs FMB | build, run, total ms")
    print("Host",platform.freedesktop_os_release().get("PRETTY_NAME"),platform.machine())
    print("GCC:",version(["gcc","--version"]),"\nG++:",version(["g++","--version"]),"\nPython:",sys.version.split()[0],"\nRust:",version(["rustc","--version"]),"\nJava:",version(["java","-version"]))
    print("Five pairs after one warmup per tool; alternating order; expected output checked against independent arithmetic formula.")
    for label,n in [("baseline",1000),("stress",900000)]:
        for lang in a.lang:
            if not available(lang):
                print(f"{label:8} {lang:7} SKIP - {DIRECT[lang]} not installed",flush=True)
                summaries.append({"workload":label,"language":lang,"status":"unavailable"});continue
            with tempfile.TemporaryDirectory(prefix="fmb-source-") as folder:
                src=Path(folder)/("Stress"+EXT[lang]); src.write_text(source(lang,n))
                want=expected(n); samples={"FMB":[],"Direct":[]}
                try:
                    for i in range(a.repeat+1):
                        for tool in (("FMB","Direct") if i%2==0 else ("Direct","FMB")):
                            b,e,t,out=trial(engine,lang,src,tool)
                            if out!=want: raise RuntimeError(f"Expected {want!r}, got {out!r} from {tool}")
                            if i:
                                samples[tool].append((b,e,t))
                                records.append([label,lang,n,i,tool,b,e,t,out.decode().strip()])
                    m={tool:med(s) for tool,s in samples.items()}
                    row={"workload":label,"language":lang,"direct":DIRECT[lang],"iterations":n*3,"expected":want.decode().strip(),"fmb_ms":m["FMB"],"direct_ms":m["Direct"],"status":"pass"}
                    summaries.append(row)
                    print(f"{label:8} {lang:7} PASS {want.decode().strip():>8} | FMB {m['FMB'][0]:8.2f}/{m['FMB'][1]:8.2f}/{m['FMB'][2]:8.2f} | Direct {m['Direct'][0]:8.2f}/{m['Direct'][1]:8.2f}/{m['Direct'][2]:8.2f}",flush=True)
                except (RuntimeError,subprocess.TimeoutExpired,OSError) as e:
                    print(f"{label:8} {lang:7} FAIL - {e}",flush=True);summaries.append({"workload":label,"language":lang,"status":"fail","error":str(e)})
    with (a.out/"raw.csv").open("w",newline="") as f:
        writer=csv.writer(f);writer.writerow(["workload","language","inner_iterations","trial","tool","build_ms","execution_ms","total_ms","stdout"]);writer.writerows(records)
    (a.out/"summary.json").write_text(json.dumps(summaries,indent=2))
    print("PASSED",sum(r["status"]=="pass" for r in summaries),"of",len(summaries),"matrix rows; unavailable rows are NOT passes.",flush=True)
    return int(any(x["status"]=="fail" for x in summaries))
if __name__=="__main__":raise SystemExit(main())
